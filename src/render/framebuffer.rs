//! Framebuffer Engine: the terminal stops repainting the world
//! thirty times a second.
//!
//! Playtest evidence (2026-12-27, release build, 40x20 board,
//! `ui::draw` captured to a byte buffer): a mid-run playing frame
//! is 13-17 KB of ANSI with 785-1010 escape sequences, and every
//! single frame begins with a full-screen clear (`ESC[2J`). The
//! main loop draws on every tick plus sub-tick animation frames
//! at ~30 fps, so the terminal receives roughly half a megabyte
//! per second to show a snake moving one cell — and visibly
//! flickers doing it, because the board is erased and repainted
//! wholesale each time. Worse, frames that changed *nothing*
//! (paused, game over) are still redrawn in full: 7.8 KB and
//! 10.7 KB respectively for a byte-identical picture. Over SSH
//! or a slow serial console that flood is input lag.
//!
//! The fix is the architecture every serious terminal UI has:
//! a cell framebuffer with diff presentation. Renderers keep
//! drawing exactly as before (482 cursor moves in `ui.rs` do not
//! need to change), but their output is captured, parsed into a
//! grid of styled cells, and only the cells that actually
//! changed since the previous frame are emitted to the real
//! terminal. An unchanged frame emits zero bytes. A snake
//! stepping one cell repaints the handful of cells it touched,
//! not the floor, the borders, the HUD, and the chat log.
//!
//! Side benefits that fall out of having a grid at all:
//! - Output is clipped to the terminal instead of wrapping:
//!   over-long menu and game-over summary lines used to wrap
//!   onto the next row and corrupt everything below them.
//! - Wide glyphs (the emoji skins and HUD markers) are tracked
//!   as lead + continuation cells, so replacing one with a
//!   narrow glyph repaints both columns.
//! - Anything the parser does not understand falls back to
//!   emitting the raw frame verbatim and invalidating the
//!   previous grid — correctness first, savings second. The
//!   fallback is counted, so a renderer that starts emitting
//!   exotic sequences shows up in the stats instead of silently
//!   corrupting the screen.
//! - `L` toggles the legacy full-repaint renderer live, and
//!   `--legacy-render` starts in it, for terminals that prefer
//!   it and for A/B judging the difference.
//!
//! Presentation only: no gameplay, score, trajectory, or RNG
//! stream is touched. The same seed produces the same run; it
//! just reaches the screen as a trickle instead of a flood.

use std::io::{self, Write};

/// The SGR style of one cell: foreground and background color
/// parameters (kept in wire form, e.g. `38;2;255;170;60` or
/// `31`) plus any attribute parameters (`1` bold, `3` italic…).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    fg: Option<String>,
    bg: Option<String>,
    attrs: Vec<String>,
}

impl Style {
    /// True when the cell carries no styling at all.
    #[must_use]
    pub const fn is_default(&self) -> bool {
        self.fg.is_none() && self.bg.is_none() && self.attrs.is_empty()
    }

    /// The SGR parameter list that reproduces this style from a
    /// reset state, e.g. `1;38;2;255;170;60;48;5;17`.
    #[must_use]
    pub fn sgr_params(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for attr in &self.attrs {
            parts.push(attr);
        }
        if let Some(fg) = &self.fg {
            parts.push(fg);
        }
        if let Some(bg) = &self.bg {
            parts.push(bg);
        }
        parts.join(";")
    }

    /// True when both styles would look the same within
    /// `tolerance` per truecolor channel. The border and floor
    /// gradients drift by ±1 per tick as they pulse; repainting
    /// a cell for a one-step color drift is exactly the flood
    /// this engine exists to stop. Attributes and non-truecolor
    /// colors must match exactly.
    #[must_use]
    pub fn similar(&self, other: &Self, tolerance: u8) -> bool {
        self.attrs == other.attrs
            && color_similar(self.fg.as_deref(), other.fg.as_deref(), tolerance)
            && color_similar(self.bg.as_deref(), other.bg.as_deref(), tolerance)
    }

    /// Foreground as a CSS color, for canvas frontends painting
    /// a parsed terminal frame. `None` means the default color.
    #[must_use]
    pub fn fg_css(&self) -> Option<String> {
        self.fg.as_deref().and_then(sgr_color_css)
    }

    /// Background as a CSS color. `None` means transparent.
    #[must_use]
    pub fn bg_css(&self) -> Option<String> {
        self.bg.as_deref().and_then(sgr_color_css)
    }

    /// Whether the bold attribute is set.
    #[must_use]
    pub fn is_bold(&self) -> bool {
        self.attrs.iter().any(|a| a == "1")
    }

    fn reset(&mut self) {
        self.fg = None;
        self.bg = None;
        self.attrs.clear();
    }

    fn set_attr(&mut self, param: &str) {
        if !self.attrs.iter().any(|a| a == param) {
            self.attrs.push(param.to_string());
        }
    }

    fn clear_attr(&mut self, param: &str) {
        self.attrs.retain(|a| a != param);
    }

    /// Apply one SGR parameter list (`ESC[...m` contents).
    fn apply_sgr(&mut self, params: &[u32]) {
        let mut i = 0;
        while i < params.len() {
            let code = params[i];
            match code {
                0 => self.reset(),
                1..=9 => self.set_attr(&code.to_string()),
                21 | 22 => {
                    self.clear_attr("1");
                    self.clear_attr("2");
                },
                23 => self.clear_attr("3"),
                24 => self.clear_attr("4"),
                25 => {
                    self.clear_attr("5");
                    self.clear_attr("6");
                },
                27 => self.clear_attr("7"),
                28 => self.clear_attr("8"),
                29 => self.clear_attr("9"),
                30..=37 | 90..=97 => self.fg = Some(code.to_string()),
                39 => self.fg = None,
                40..=47 | 100..=107 => self.bg = Some(code.to_string()),
                49 => self.bg = None,
                38 | 48 => {
                    // Extended color: `38;5;n` or `38;2;r;g;b`.
                    let (consumed, value) = extended_color(code, &params[i + 1..]);
                    if let Some(value) = value {
                        if code == 38 {
                            self.fg = Some(value);
                        } else {
                            self.bg = Some(value);
                        }
                    }
                    i += consumed;
                },
                other => self.set_attr(&other.to_string()),
            }
            i += 1;
        }
    }
}

/// Convert one wire-form SGR color (`31`, `96`, `38;5;196`,
/// `38;2;255;170;60`, background forms likewise) to CSS.
fn sgr_color_css(wire: &str) -> Option<String> {
    const PALETTE: [&str; 16] = [
        "#000000", "#AA0000", "#00AA00", "#AA5500", "#0000AA", "#AA00AA", "#00AAAA",
        "#AAAAAA", "#555555", "#FF5555", "#55FF55", "#FFFF55", "#5555FF", "#FF55FF",
        "#55FFFF", "#FFFFFF",
    ];
    let parts: Vec<u32> = wire.split(';').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [code @ 30..=37] => Some(PALETTE[(code - 30) as usize].to_string()),
        [code @ 40..=47] => Some(PALETTE[(code - 40) as usize].to_string()),
        [code @ 90..=97] => Some(PALETTE[(code - 90 + 8) as usize].to_string()),
        [code @ 100..=107] => Some(PALETTE[(code - 100 + 8) as usize].to_string()),
        [38 | 48, 5, n] => {
            let n = *n;
            if n < 16 {
                Some(PALETTE[n as usize].to_string())
            } else if n < 232 {
                let n = n - 16;
                let component = |v: u32| if v == 0 { 0 } else { v * 40 + 55 };
                Some(format!(
                    "#{:02X}{:02X}{:02X}",
                    component(n / 36),
                    component((n / 6) % 6),
                    component(n % 6)
                ))
            } else {
                let grey = (n - 232) * 10 + 8;
                Some(format!("#{grey:02X}{grey:02X}{grey:02X}"))
            }
        },
        [38 | 48, 2, r, g, b] => Some(format!("#{r:02X}{g:02X}{b:02X}")),
        _ => None,
    }
}

/// True when two wire-form colors match, or are both truecolor
/// within `tolerance` on every channel.
fn color_similar(a: Option<&str>, b: Option<&str>, tolerance: u8) -> bool {
    if a == b {
        return true;
    }
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    let parse = |s: &str| -> Option<(u8, u8, u8)> {
        let mut parts = s.split(';');
        let _code = parts.next()?;
        if parts.next()? != "2" {
            return None;
        }
        Some((
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
        ))
    };
    match (parse(a), parse(b)) {
        (Some((r1, g1, b1)), Some((r2, g2, b2))) => {
            r1.abs_diff(r2) <= tolerance
                && g1.abs_diff(g2) <= tolerance
                && b1.abs_diff(b2) <= tolerance
        },
        _ => false,
    }
}

/// Parse the tail of an extended-color SGR (`5;n` / `2;r;g;b`).
/// Returns how many extra parameters were consumed and the
/// canonical wire form, if well-formed.
fn extended_color(code: u32, rest: &[u32]) -> (usize, Option<String>) {
    match rest {
        [5, n, ..] => (2, Some(format!("{code};5;{n}"))),
        [2, r, g, b, ..] => (4, Some(format!("{code};2;{r};{g};{b}"))),
        // Some emitters insert a colorspace id: `38;2::<r>:<g>:<b>`
        // arrives here colon-split by the caller, never semicolon
        // form, so anything else is malformed and dropped.
        _ => (rest.len(), None),
    }
}

/// One terminal cell: a glyph (possibly with combining marks or
/// a variation selector appended), its style, and whether it is
/// the trailing half of a wide glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// The glyph text. Continuation cells hold an empty string.
    pub text: String,
    /// Foreground/background/attributes.
    pub style: Style,
    /// True for the second column of a wide (2-column) glyph.
    pub wide_continuation: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            text: " ".to_string(),
            style: Style::default(),
            wide_continuation: false,
        }
    }
}

impl Cell {
    fn blank(style: Style) -> Self {
        Self {
            text: " ".to_string(),
            style,
            wide_continuation: false,
        }
    }

    /// True when the cells show the same glyph in a style that
    /// is identical or within `tolerance` per truecolor channel
    /// (see [`Style::similar`]).
    #[must_use]
    pub fn visually_equal(&self, other: &Self, tolerance: u8) -> bool {
        self.text == other.text
            && self.wide_continuation == other.wide_continuation
            && self.style.similar(&other.style, tolerance)
    }

    /// True for an unstyled space — the untouched terminal.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        !self.wide_continuation && self.text == " " && self.style.is_default()
    }
}

/// Display width of a character in terminal columns: 2 for the
/// emoji/wide ranges this game draws, 0 for combining marks,
/// variation selectors, and joiners, 1 for everything else.
#[must_use]
pub const fn char_width(c: char) -> usize {
    let cp = c as u32;
    match cp {
        // Combining marks, variation selectors, ZWJ/ZWNJ.
        0x0300..=0x036F | 0xFE00..=0xFE0F | 0x200C..=0x200D | 0x20D0..=0x20FF => 0,
        // Emoji and wide pictographs (🐍 💎 🪵 🎰 …), CJK, fullwidth.
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

/// A grid of styled cells: one captured terminal frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameBuffer {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

impl FrameBuffer {
    /// An all-blank frame of the given size.
    #[must_use]
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); usize::from(width) * usize::from(height)],
        }
    }

    #[must_use]
    pub const fn width(&self) -> u16 {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// The cell at (`x`, `y`), if inside the frame.
    #[must_use]
    pub fn cell(&self, x: u16, y: u16) -> Option<&Cell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.cells
            .get(usize::from(y) * usize::from(self.width) + usize::from(x))
    }

    /// How many cells carry anything but an unstyled space.
    #[must_use]
    pub fn non_blank_cells(&self) -> usize {
        self.cells.iter().filter(|c| !c.is_blank()).count()
    }

    /// How many cells differ from `prev` (same dimensions
    /// assumed; a size change counts every cell as changed).
    #[must_use]
    pub fn changed_cells(&self, prev: &Self) -> usize {
        if self.width != prev.width || self.height != prev.height {
            return self.cells.len();
        }
        self.cells
            .iter()
            .zip(&prev.cells)
            .filter(|(a, b)| a != b)
            .count()
    }

    /// The frame as plain text lines (trailing blanks trimmed,
    /// wide continuations skipped) — for screenshots, tests, and
    /// judging what a frame actually says.
    #[must_use]
    pub fn text_lines(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(usize::from(self.height));
        for y in 0..self.height {
            let mut line = String::new();
            for x in 0..self.width {
                if let Some(cell) = self.cell(x, y)
                    && !cell.wide_continuation
                {
                    line.push_str(&cell.text);
                }
            }
            lines.push(line.trim_end().to_string());
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        lines
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= i32::from(self.width) || y >= i32::from(self.height) {
            return None;
        }
        #[expect(
            clippy::cast_sign_loss,
            reason = "bounds checked non-negative above"
        )]
        Some(y as usize * usize::from(self.width) + x as usize)
    }

    /// Blank the cell at (`x`, `y`) plus the other half if it is
    /// part of a wide glyph, so no orphan halves survive.
    fn clear_cell(&mut self, x: i32, y: i32, style: &Style) {
        let Some(idx) = self.index(x, y) else {
            return;
        };
        if self.cells[idx].wide_continuation {
            if let Some(lead) = self.index(x - 1, y) {
                self.cells[lead] = Cell::blank(style.clone());
            }
        } else if let Some(next) = self.index(x + 1, y)
            && self.cells[next].wide_continuation
        {
            self.cells[next] = Cell::blank(style.clone());
        }
        self.cells[idx] = Cell::blank(style.clone());
    }

    /// Write one glyph at (`x`, `y`) with the given display
    /// width, maintaining wide-glyph lead/continuation pairs.
    fn put(&mut self, x: i32, y: i32, text: &str, style: &Style, width: usize) {
        if width == 2 && x + 1 >= i32::from(self.width) {
            // A wide glyph straddling the right edge is clipped
            // to a blank rather than wrapping onto the next row.
            self.clear_cell(x, y, style);
            return;
        }
        self.clear_cell(x, y, style);
        if width == 2 {
            self.clear_cell(x + 1, y, style);
        }
        if let Some(idx) = self.index(x, y) {
            self.cells[idx] = Cell {
                text: text.to_string(),
                style: style.clone(),
                wide_continuation: false,
            };
        }
        if width == 2
            && let Some(idx) = self.index(x + 1, y)
        {
            self.cells[idx] = Cell {
                text: String::new(),
                style: style.clone(),
                wide_continuation: true,
            };
        }
    }

    fn clear_range(&mut self, from: usize, to: usize, style: &Style) {
        for idx in from..to.min(self.cells.len()) {
            self.cells[idx] = Cell::blank(style.clone());
        }
        // Repair wide glyphs cut by the range edges.
        let width = usize::from(self.width);
        if width > 0 {
            for idx in [from, to.saturating_sub(1)] {
                if idx < self.cells.len() && self.cells[idx].wide_continuation && idx % width == 0
                {
                    self.cells[idx] = Cell::blank(style.clone());
                }
            }
        }
    }

    /// Parse a raw ANSI frame (as produced by `ui::draw`) into a
    /// cell grid of the given terminal size, clipping anything
    /// outside it. Returns `None` on any sequence the parser
    /// does not model — the caller must then emit the raw frame
    /// verbatim (see [`Presenter`]).
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "One pass over the ANSI grammar; splitting would scatter cursor/style state"
    )]
    pub fn parse(raw: &[u8], width: u16, height: u16) -> Option<Self> {
        let text = std::str::from_utf8(raw).ok()?;
        let mut frame = Self::new(width, height);
        let mut cursor = (0_i32, 0_i32);
        let mut saved = (0_i32, 0_i32);
        let mut style = Style::default();
        let mut last_put: Option<(i32, i32)> = None;
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match c {
                '\x1b' => {
                    if chars.next()? != '[' {
                        return None;
                    }
                    let mut params = String::new();
                    let final_byte = loop {
                        let p = chars.next()?;
                        if ('\x40'..='\x7e').contains(&p) {
                            break p;
                        }
                        params.push(p);
                    };
                    if params.starts_with('?') {
                        // Private modes (cursor hide/show etc.)
                        // do not change cells; ignore them.
                        continue;
                    }
                    let nums: Vec<u32> = if params.is_empty() {
                        Vec::new()
                    } else {
                        params
                            .split(';')
                            .map(|part| {
                                if part.is_empty() {
                                    Some(0)
                                } else {
                                    part.parse().ok()
                                }
                            })
                            .collect::<Option<Vec<u32>>>()?
                    };
                    let arg = |i: usize, default: u32| -> i32 {
                        let value = nums.get(i).copied().unwrap_or(default);
                        i32::try_from(value).unwrap_or(i32::MAX)
                    };
                    let step = |i: usize| arg(i, 1).max(1);
                    match final_byte {
                        'H' | 'f' => {
                            cursor = (arg(1, 1).saturating_sub(1), arg(0, 1).saturating_sub(1));
                        },
                        'A' => cursor.1 -= step(0),
                        'B' => cursor.1 += step(0),
                        'C' => cursor.0 += step(0),
                        'D' => cursor.0 -= step(0),
                        'E' => {
                            cursor.1 += step(0);
                            cursor.0 = 0;
                        },
                        'F' => {
                            cursor.1 -= step(0);
                            cursor.0 = 0;
                        },
                        'G' | '`' => cursor.0 = arg(0, 1).saturating_sub(1),
                        'd' => cursor.1 = arg(0, 1).saturating_sub(1),
                        's' => saved = cursor,
                        'u' => cursor = saved,
                        'J' => {
                            let total = frame.cells.len();
                            let at = frame
                                .index(cursor.0, cursor.1)
                                .unwrap_or(total);
                            match nums.first().copied().unwrap_or(0) {
                                0 => frame.clear_range(at, total, &style),
                                1 => frame.clear_range(0, at + 1, &style),
                                2 | 3 => frame.clear_range(0, total, &style),
                                _ => return None,
                            }
                        },
                        'K' => {
                            let row = usize::try_from(cursor.1.max(0)).unwrap_or(0);
                            let w = usize::from(frame.width);
                            let start = row.saturating_mul(w);
                            let at = frame.index(cursor.0, cursor.1).unwrap_or(start + w);
                            match nums.first().copied().unwrap_or(0) {
                                0 => frame.clear_range(at, start + w, &style),
                                1 => frame.clear_range(start, at + 1, &style),
                                2 => frame.clear_range(start, start + w, &style),
                                _ => return None,
                            }
                        },
                        'm' => {
                            if nums.is_empty() {
                                style.reset();
                            } else {
                                style.apply_sgr(&nums);
                            }
                        },
                        _ => return None,
                    }
                    last_put = None;
                },
                '\r' => cursor.0 = 0,
                '\n' => cursor.1 += 1,
                '\t' => cursor.0 = (cursor.0 / 8 + 1) * 8,
                '\x08' => cursor.0 -= 1,
                '\x07' => {},
                c if c.is_control() => return None,
                c => {
                    let width = char_width(c);
                    if width == 0 {
                        // Combining mark / variation selector:
                        // attach to the glyph it follows.
                        if let Some((lx, ly)) = last_put
                            && let Some(idx) = frame.index(lx, ly)
                        {
                            frame.cells[idx].text.push(c);
                        }
                    } else {
                        let mut glyph = String::new();
                        glyph.push(c);
                        frame.put(cursor.0, cursor.1, &glyph, &style, width);
                        last_put = Some(cursor);
                        cursor.0 += i32::try_from(width).unwrap_or(1);
                    }
                },
            }
        }
        Some(frame)
    }
}

/// Running totals for the presenter: what the renderers asked
/// to send versus what the terminal actually received.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentStats {
    /// Frames presented.
    pub frames: u64,
    /// Bytes the renderers produced.
    pub raw_bytes: u64,
    /// Bytes actually written to the terminal.
    pub emitted_bytes: u64,
    /// Cells repainted across all frames.
    pub changed_cells: u64,
    /// Frames that changed nothing and emitted nothing.
    pub identical_frames: u64,
    /// Frames repainted from a blank grid (first frame, resize,
    /// invalidation, legacy toggle back on).
    pub full_redraws: u64,
    /// Frames the parser could not model, emitted verbatim.
    pub fallbacks: u64,
}

impl PresentStats {
    /// Percentage of renderer bytes saved, 0-100.
    #[must_use]
    pub const fn saved_percent(&self) -> u64 {
        if self.raw_bytes == 0 {
            return 0;
        }
        let saved = self.raw_bytes.saturating_sub(self.emitted_bytes);
        saved.saturating_mul(100) / self.raw_bytes
    }

    /// A rank for how frugal presentation has been, in the
    /// house style of the other engines' report cards.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match self.saved_percent() {
            0..=9 => "Legacy Flood",
            10..=49 => "Thrifty Painter",
            50..=79 => "Frugal Painter",
            80..=94 => "Ghost Painter",
            _ => "Silent Screen",
        }
    }

    /// One-line report-card summary.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "▦ framebuffer {} · {} frames · {}→{} bytes (−{}%) · {} cells repainted · {} identical skipped · {} full · {} fallback [L]",
            self.rank(),
            self.frames,
            self.raw_bytes,
            self.emitted_bytes,
            self.saved_percent(),
            self.changed_cells,
            self.identical_frames,
            self.full_redraws,
            self.fallbacks,
        )]
    }
}

/// What one [`Presenter::present`] call did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentOutcome {
    /// Bytes written to the terminal for this frame.
    pub emitted: usize,
    /// Cells that differed from the previous frame.
    pub changed: usize,
    /// The frame was repainted from a blank grid.
    pub full_redraw: bool,
    /// The frame could not be parsed and went out verbatim.
    pub fallback: bool,
    /// The frame was identical to the previous one; nothing
    /// was written at all.
    pub identical: bool,
}

/// The diff presenter: owns the previous frame's grid and
/// emits only what changed. One per terminal session.
#[derive(Clone, Debug)]
pub struct Presenter {
    prev: Option<FrameBuffer>,
    enabled: bool,
    tolerance: u8,
    /// Running byte/cell totals for the report card.
    pub stats: PresentStats,
}

impl Default for Presenter {
    fn default() -> Self {
        Self::new()
    }
}

impl Presenter {
    /// A presenter with diffing on (the default experience).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            prev: None,
            enabled: true,
            // ±4 per channel: invisible on a gradient, and the
            // stored grid keeps the *painted* color, so drift
            // accumulates against what is on screen and repaints
            // once it would actually be noticeable.
            tolerance: 4,
            stats: PresentStats {
                frames: 0,
                raw_bytes: 0,
                emitted_bytes: 0,
                changed_cells: 0,
                identical_frames: 0,
                full_redraws: 0,
                fallbacks: 0,
            },
        }
    }

    /// Whether diff presentation is on. Off is the legacy
    /// full-repaint renderer, byte for byte.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Turn diffing on or off. Either way the next frame is a
    /// full repaint, so no stale cells survive the switch.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.prev = None;
    }

    /// Per-channel truecolor tolerance for treating a cell as
    /// unchanged (0 = exact diffing).
    #[must_use]
    pub const fn tolerance(&self) -> u8 {
        self.tolerance
    }

    /// Set the color tolerance; see [`Presenter::tolerance`].
    pub const fn set_tolerance(&mut self, tolerance: u8) {
        self.tolerance = tolerance;
    }

    /// Forget the previous frame (terminal resized, another
    /// screen drew directly, boss key came and went…). The
    /// next frame repaints from blank after a clear.
    pub fn invalidate(&mut self) {
        self.prev = None;
    }

    /// Present one raw renderer frame to the terminal at the
    /// given size, emitting only changed cells.
    ///
    /// # Errors
    /// Propagates write failures from `out`.
    pub fn present<W: Write>(
        &mut self,
        raw: &[u8],
        width: u16,
        height: u16,
        out: &mut W,
    ) -> io::Result<PresentOutcome> {
        self.stats.frames += 1;
        self.stats.raw_bytes += raw.len() as u64;
        if !self.enabled {
            out.write_all(raw)?;
            out.flush()?;
            self.stats.emitted_bytes += raw.len() as u64;
            self.stats.full_redraws += 1;
            return Ok(PresentOutcome {
                emitted: raw.len(),
                changed: 0,
                full_redraw: true,
                fallback: false,
                identical: false,
            });
        }
        let Some(mut frame) = FrameBuffer::parse(raw, width, height) else {
            // Unmodelled sequence: verbatim out, forget the
            // grid. Correctness first, savings second.
            out.write_all(raw)?;
            out.flush()?;
            self.prev = None;
            self.stats.emitted_bytes += raw.len() as u64;
            self.stats.fallbacks += 1;
            return Ok(PresentOutcome {
                emitted: raw.len(),
                changed: 0,
                full_redraw: true,
                fallback: true,
                identical: false,
            });
        };
        let full_redraw = self
            .prev
            .as_ref()
            .is_none_or(|prev| prev.width != width || prev.height != height);
        let prev = if full_redraw {
            FrameBuffer::new(width, height)
        } else {
            self.prev.take().unwrap_or_else(|| FrameBuffer::new(width, height))
        };
        if !full_redraw && self.tolerance > 0 {
            // Cells whose only change is sub-tolerance color
            // drift keep their painted color in the stored
            // grid: drift accumulates against the screen, not
            // against last frame, so a slowly pulsing gradient
            // repaints only when it would be visible.
            for (cell, painted) in frame.cells.iter_mut().zip(&prev.cells) {
                if cell.visually_equal(painted, self.tolerance) {
                    *cell = painted.clone();
                }
            }
        }
        let changed = frame.changed_cells(&prev);
        let mut emitted = Vec::new();
        if full_redraw {
            emitted.extend_from_slice(b"\x1b[2J");
            self.stats.full_redraws += 1;
        }
        if changed > 0 {
            emit_diff(&prev, &frame, &mut emitted);
        }
        let identical = changed == 0 && !full_redraw;
        if identical {
            self.stats.identical_frames += 1;
        }
        self.stats.changed_cells += changed as u64;
        self.stats.emitted_bytes += emitted.len() as u64;
        out.write_all(&emitted)?;
        out.flush()?;
        self.prev = Some(frame);
        Ok(PresentOutcome {
            emitted: emitted.len(),
            changed,
            full_redraw,
            fallback: false,
            identical,
        })
    }
}

/// Emit the minimal ANSI that turns `prev` into `next`:
/// cursor moves to runs of changed cells, SGR only when the
/// style actually changes, glyphs in between.
fn emit_diff(prev: &FrameBuffer, next: &FrameBuffer, out: &mut Vec<u8>) {
    let width = usize::from(next.width);
    let mut current_style: Option<Style> = None;
    for y in 0..next.height {
        let mut x = 0_u16;
        while x < next.width {
            let idx = usize::from(y) * width + usize::from(x);
            let cell = &next.cells[idx];
            if cell.wide_continuation || *cell == prev.cells[idx] {
                x += 1;
                continue;
            }
            // Start a run of changed cells.
            out.extend_from_slice(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
            while x < next.width {
                let idx = usize::from(y) * width + usize::from(x);
                let cell = &next.cells[idx];
                if cell.wide_continuation {
                    // Covered by its lead glyph, already emitted
                    // (or unchanged, in which case the run should
                    // not have reached it — break to be safe).
                    if x == 0 || next.cells[idx - 1] == prev.cells[idx - 1] {
                        break;
                    }
                    x += 1;
                    continue;
                }
                if *cell == prev.cells[idx] {
                    // Bridge tiny unchanged gaps only when
                    // rewriting them is cheaper than a cursor
                    // move — a truecolor gap cell costs ~20
                    // bytes of SGR, a move costs ~9.
                    let gap = unchanged_gap(prev, next, x, y);
                    if gap == 0 || gap > 4 || !bridging_is_cheap(next, x, y, gap, current_style.as_ref())
                    {
                        break;
                    }
                    for _ in 0..gap {
                        let gidx = usize::from(y) * width + usize::from(x);
                        let gcell = &next.cells[gidx];
                        write_cell(gcell, &mut current_style, out);
                        x += if gcell.wide_continuation { 1 } else { cell_columns(gcell) };
                    }
                    continue;
                }
                write_cell(cell, &mut current_style, out);
                x += cell_columns(cell);
            }
        }
    }
    if current_style.is_some_and(|style| !style.is_default()) {
        out.extend_from_slice(b"\x1b[0m");
    }
}

/// Columns a lead cell occupies (1 or 2).
fn cell_columns(cell: &Cell) -> u16 {
    let width = cell.text.chars().next().map_or(1, char_width);
    u16::try_from(width.max(1)).unwrap_or(1)
}

/// Length of the unchanged run starting at (`x`, `y`), capped
/// at 5 so callers can decide bridging is not worth it.
fn unchanged_gap(prev: &FrameBuffer, next: &FrameBuffer, x: u16, y: u16) -> u16 {
    let width = usize::from(next.width);
    let mut gap = 0_u16;
    while x + gap < next.width && gap <= 4 {
        let idx = usize::from(y) * width + usize::from(x + gap);
        if next.cells[idx] != prev.cells[idx] {
            break;
        }
        gap += 1;
    }
    if x + gap >= next.width {
        // Nothing changed after the gap; do not bridge to EOL.
        return 0;
    }
    gap
}

/// Estimate whether rewriting `gap` unchanged cells costs
/// fewer bytes than ending the run and moving the cursor.
fn bridging_is_cheap(
    next: &FrameBuffer,
    x: u16,
    y: u16,
    gap: u16,
    current_style: Option<&Style>,
) -> bool {
    let width = usize::from(next.width);
    let mut cost = 0usize;
    let mut style = current_style.cloned();
    for dx in 0..gap {
        let idx = usize::from(y) * width + usize::from(x + dx);
        let cell = &next.cells[idx];
        if style.as_ref() != Some(&cell.style) {
            cost += cell.style.sgr_params().len() + 4;
            style = Some(cell.style.clone());
        }
        cost += cell.text.len();
    }
    // A cursor move is ESC[<row>;<col>H — about 9 bytes here.
    cost < 9
}

/// Write one cell, emitting the minimal SGR first if the style
/// changed: a gradient run changes only the foreground per
/// cell, so it pays one `38;2;r;g;b` per cell, never a reset
/// plus full restyle.
fn write_cell(cell: &Cell, current_style: &mut Option<Style>, out: &mut Vec<u8>) {
    if current_style.as_ref() != Some(&cell.style) {
        match current_style {
            Some(current) if current.attrs == cell.style.attrs => {
                let mut parts: Vec<&str> = Vec::new();
                if current.fg != cell.style.fg {
                    parts.push(cell.style.fg.as_deref().unwrap_or("39"));
                }
                if current.bg != cell.style.bg {
                    parts.push(cell.style.bg.as_deref().unwrap_or("49"));
                }
                if !parts.is_empty() {
                    out.extend_from_slice(format!("\x1b[{}m", parts.join(";")).as_bytes());
                }
            },
            _ => {
                out.extend_from_slice(b"\x1b[0m");
                let params = cell.style.sgr_params();
                if !params.is_empty() {
                    out.extend_from_slice(format!("\x1b[{params}m").as_bytes());
                }
            },
        }
        *current_style = Some(cell.style.clone());
    }
    out.extend_from_slice(cell.text.as_bytes());
}
