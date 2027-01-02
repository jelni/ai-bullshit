//! Accessibility Engine: vision modes, glyph coding, narration, assist speed.
//!
//! Playtest evidence (2026-12-26) showed the board's critical colors are
//! a color-vision trap. Classic is a green snake chasing red food — the
//! textbook red/green confusion pair. Retro, Matrix, and Hacker are
//! all-green: under deuteranopia simulation the Retro snake head and
//! food sit 33 RGB units apart (nearly the same pale smudge), Matrix 51.
//! Neon's food and border gradient share the exact same magenta
//! (distance 0) even with standard vision. Poison food and obstacles
//! share the glyph `X`, distinguished only by color. Settings offered
//! Difficulty/Theme/Wrap/Skin and nothing else; reduced motion existed
//! only as an undocumented `J` key and an env var. A player who cannot
//! separate red from green could not reliably find the food, tell poison
//! from a wall, or slow the game down.
//!
//! This engine fixes that vertically, for every mode and theme at once:
//!
//! - [`VisionMode`] remaps the render palette's critical roles (snake,
//!   food, obstacle, border) to hues that stay far apart under simulated
//!   deuteranopia/protanopia/tritanopia (Machado et al. matrices), a
//!   luminance ladder for monochrome, and a max-contrast set. The
//!   guarantee is measurable: [`VisionMode::critical_min_distance`]
//!   reports the worst simulated pairwise distance, and tests pin it
//!   above 90 for every mode and theme (before: as low as 0).
//! - Glyph coding gives poison its own shape (`☠`) instead of sharing
//!   the obstacle `X`, so shape — not just color — carries meaning.
//! - [`Announcer`] narrates run events (level-ups, contracts, arena
//!   shifts, ghost splits, deaths, hot combos) into a capped log the
//!   HUD can ticker and a screen-reader-style consumer can drain.
//! - Assist speed scales the tick rate (0.5x-1.25x) without touching
//!   difficulty, score, or seeded gameplay.
//!
//! Settings persist in `Statistics` (serde-defaulted, so old
//! `stats.json` files load unchanged), are editable on the Settings
//! screen, and can be forced from the environment (`SNAKE_VISION`,
//! `SNAKE_NARRATION`, `SNAKE_ASSIST_SPEED`) or `--vision`.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::render::{Rgb, ThemePalette};

/// How the board's colors are adapted for the player's vision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisionMode {
    /// Theme palettes exactly as authored.
    #[default]
    Standard,
    /// Green-blind: snake goes blue, food orange (Okabe-Ito safe pair).
    Deuteranopia,
    /// Red-blind: same safe role set as deuteranopia.
    Protanopia,
    /// Blue-blind: snake teal, food red, obstacle violet.
    Tritanopia,
    /// No hue at all: critical roles separated by luminance alone.
    Monochrome,
    /// Black floor, white border, saturated primary role colors.
    HighContrast,
}

impl VisionMode {
    pub const ALL: [Self; 6] = [
        Self::Standard,
        Self::Deuteranopia,
        Self::Protanopia,
        Self::Tritanopia,
        Self::Monochrome,
        Self::HighContrast,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Deuteranopia => "Deuteranopia",
            Self::Protanopia => "Protanopia",
            Self::Tritanopia => "Tritanopia",
            Self::Monochrome => "Monochrome",
            Self::HighContrast => "High Contrast",
        }
    }

    /// Short HUD tag; empty for standard vision so the status line only
    /// grows when an adaptation is actually active.
    #[must_use]
    pub const fn hud_label(self) -> Option<&'static str> {
        match self {
            Self::Standard => None,
            Self::Deuteranopia => Some("Vision: Deuteranopia"),
            Self::Protanopia => Some("Vision: Protanopia"),
            Self::Tritanopia => Some("Vision: Tritanopia"),
            Self::Monochrome => Some("Vision: Monochrome"),
            Self::HighContrast => Some("Vision: High Contrast"),
        }
    }

    #[must_use]
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    #[must_use]
    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// Parse an env/CLI value (`deuteranopia`, `protan`, `mono`,
    /// `high-contrast`, ...). Unknown values return `None` so a typo
    /// never silently changes the board.
    #[must_use]
    pub fn from_env_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "standard" | "normal" | "off" | "none" => Some(Self::Standard),
            "deuteranopia" | "deutan" | "green-blind" => Some(Self::Deuteranopia),
            "protanopia" | "protan" | "red-blind" => Some(Self::Protanopia),
            "tritanopia" | "tritan" | "blue-blind" => Some(Self::Tritanopia),
            "monochrome" | "mono" | "greyscale" | "grayscale" => Some(Self::Monochrome),
            "high-contrast" | "highcontrast" | "contrast" => Some(Self::HighContrast),
            _ => None,
        }
    }

    /// Simulate how `color` appears under this vision mode (Machado et
    /// al. 2009 matrices at severity 1.0). This is the measuring stick
    /// for the adaptation guarantee, not a rendering step: rendering
    /// uses [`Self::adapt_palette`] / [`Self::adapt_rgb`].
    #[must_use]
    pub fn simulate(self, color: Rgb) -> Rgb {
        let matrix: [[f32; 3]; 3] = match self {
            Self::Standard | Self::HighContrast => return color,
            Self::Monochrome => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "Luminance of a u8 color stays within 0..=255"
                )]
                let grey = (color.luminance() * 255.0).round() as u8;
                return Rgb::new(grey, grey, grey);
            },
            Self::Deuteranopia => [
                [0.367, 0.861, -0.228],
                [0.280, 0.673, 0.047],
                [-0.012, 0.043, 0.969],
            ],
            Self::Protanopia => [
                [0.152, 1.053, -0.205],
                [0.115, 0.786, 0.099],
                [-0.004, -0.048, 1.052],
            ],
            Self::Tritanopia => [
                [1.256, -0.077, -0.179],
                [-0.078, 0.931, 0.148],
                [0.004, 0.691, 0.304],
            ],
        };
        let (red, green, blue) = (f32::from(color.r), f32::from(color.g), f32::from(color.b));
        let channel = |row: [f32; 3]| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Simulated channel is clamped to 0..=255"
            )]
            let value = row[2]
                .mul_add(blue, row[1].mul_add(green, row[0] * red))
                .clamp(0.0, 255.0)
                .round() as u8;
            value
        };
        Rgb::new(channel(matrix[0]), channel(matrix[1]), channel(matrix[2]))
    }

    /// Remap a theme palette's critical roles to this mode's safe set.
    /// The floor keeps a darkened, desaturated hint of the theme so
    /// boards still feel distinct; snake/food/obstacle/border become
    /// colors that survive simulation far apart.
    #[must_use]
    pub fn adapt_palette(self, palette: ThemePalette) -> ThemePalette {
        if self == Self::Standard {
            return palette;
        }
        // (snake_head, snake_tail, food, obstacle, border_a, border_b, accent)
        let (head, tail, food, obstacle, border_a, border_b, accent) = match self {
            Self::Standard => unreachable!("standard returns above"),
            Self::Deuteranopia | Self::Protanopia => (
                Rgb::new(60, 160, 255),
                Rgb::new(0, 90, 180),
                Rgb::new(255, 140, 0),
                Rgb::new(200, 60, 160),
                Rgb::new(180, 170, 60),
                Rgb::new(250, 240, 120),
                Rgb::new(255, 255, 255),
            ),
            Self::Tritanopia => (
                Rgb::new(0, 200, 160),
                Rgb::new(0, 120, 100),
                Rgb::new(255, 70, 70),
                Rgb::new(120, 90, 255),
                Rgb::new(200, 140, 30),
                Rgb::new(255, 200, 60),
                Rgb::new(255, 120, 220),
            ),
            Self::Monochrome => (
                Rgb::new(250, 250, 250),
                Rgb::new(160, 160, 160),
                Rgb::new(185, 185, 185),
                Rgb::new(110, 110, 110),
                Rgb::new(30, 30, 30),
                Rgb::new(55, 55, 55),
                Rgb::new(220, 220, 220),
            ),
            Self::HighContrast => (
                Rgb::new(255, 255, 0),
                Rgb::new(180, 180, 0),
                Rgb::new(0, 255, 255),
                Rgb::new(255, 0, 255),
                Rgb::new(200, 200, 200),
                Rgb::new(255, 255, 255),
                Rgb::new(0, 255, 0),
            ),
        };
        let (floor_deep, floor_light) = match self {
            Self::Monochrome => (Rgb::new(0, 0, 0), Rgb::new(22, 22, 22)),
            Self::HighContrast => (Rgb::new(0, 0, 0), Rgb::new(28, 28, 28)),
            _ => (
                desaturate(palette.floor_deep).scale(0.8),
                desaturate(palette.floor_light).scale(0.8),
            ),
        };
        ThemePalette {
            floor_deep,
            floor_light,
            border_a,
            border_b,
            snake_head: head,
            snake_tail: tail,
            food,
            obstacle,
            accent,
        }
    }

    /// Adapt an arbitrary (legacy named / particle / HUD) color. The
    /// dominant channel decides the remap, preserving brightness:
    /// green-dominant becomes blue-cyan for red/green modes (the
    /// confusion pair is pulled apart), blue-dominant becomes teal
    /// for tritanopia, monochrome collapses to luminance.
    #[must_use]
    pub fn adapt_rgb(self, color: Rgb) -> Rgb {
        match self {
            Self::Standard | Self::HighContrast => color,
            Self::Monochrome => self.simulate(color),
            Self::Deuteranopia | Self::Protanopia => {
                if color.g > color.r && color.g > color.b {
                    // Green-dominant: move the energy into blue.
                    Rgb::new(color.r, color.b.max(color.g / 3), color.g)
                } else if color.r > color.g && color.r > color.b {
                    // Red-dominant: push toward orange, away from green.
                    Rgb::new(color.r, color.g.max(color.r / 2), color.b)
                } else {
                    color
                }
            },
            Self::Tritanopia => {
                if color.b > color.r && color.b > color.g {
                    // Blue-dominant: move the energy into green (teal).
                    Rgb::new(color.r, color.b, color.g.max(color.b / 3))
                } else if color.r > color.b && color.g > color.b {
                    // Yellow-ish (red+green, no blue): push toward pink.
                    Rgb::new(color.r, color.g / 2, color.g)
                } else {
                    color
                }
            },
        }
    }

    /// Worst simulated pairwise distance among the critical roles
    /// (snake head, food, obstacle, border). This is the number the
    /// adaptation guarantee is stated in: authored palettes score as
    /// low as 0 (Neon food == border) and 33 (Retro under
    /// deuteranopia); adapted (non-standard) palettes stay above 90.
    #[must_use]
    pub fn critical_min_distance(self, palette: &ThemePalette) -> f32 {
        let roles = [
            self.simulate(palette.snake_head),
            self.simulate(palette.food),
            self.simulate(palette.obstacle),
            self.simulate(palette.border_b),
        ];
        let mut worst = f32::MAX;
        for (i, a) in roles.iter().enumerate() {
            for b in &roles[i + 1..] {
                worst = worst.min(rgb_distance(*a, *b));
            }
        }
        worst
    }
}

/// Euclidean distance in RGB space.
#[must_use]
pub fn rgb_distance(a: Rgb, b: Rgb) -> f32 {
    let dr = f32::from(a.r) - f32::from(b.r);
    let dg = f32::from(a.g) - f32::from(b.g);
    let db = f32::from(a.b) - f32::from(b.b);
    db.mul_add(db, dg.mul_add(dg, dr * dr)).sqrt()
}

fn desaturate(color: Rgb) -> Rgb {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Luminance of a u8 color stays within 0..=255"
    )]
    let grey = (color.luminance() * 255.0).round() as u8;
    color.lerp(Rgb::new(grey, grey, grey), 0.65)
}

/// Tick-rate scaling that leaves difficulty, score, and seeds alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssistSpeed {
    /// Half speed: twice the reaction time per cell.
    Half,
    /// Three-quarter speed.
    ThreeQuarters,
    /// The authored pace.
    #[default]
    Full,
    /// Slightly faster than authored, for players who want it.
    Turbo,
}

impl AssistSpeed {
    pub const ALL: [Self; 4] = [Self::Half, Self::ThreeQuarters, Self::Full, Self::Turbo];

    #[must_use]
    pub const fn factor(self) -> f32 {
        match self {
            Self::Half => 0.5,
            Self::ThreeQuarters => 0.75,
            Self::Full => 1.0,
            Self::Turbo => 1.25,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Half => "0.5x (assist)",
            Self::ThreeQuarters => "0.75x (assist)",
            Self::Full => "1.0x",
            Self::Turbo => "1.25x",
        }
    }

    #[must_use]
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(2);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    #[must_use]
    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(2);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    #[must_use]
    pub fn from_env_str(raw: &str) -> Option<Self> {
        match raw.trim() {
            "0.5" | "half" => Some(Self::Half),
            "0.75" => Some(Self::ThreeQuarters),
            "1" | "1.0" | "full" => Some(Self::Full),
            "1.25" | "turbo" => Some(Self::Turbo),
            _ => None,
        }
    }
}

/// Persisted accessibility preferences (in `Statistics`, serde-defaulted
/// so pre-existing `stats.json` files keep loading).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessibilitySettings {
    #[serde(default)]
    pub vision: VisionMode,
    /// Distinct shapes per entity kind (poison `☠` vs obstacle `X`).
    /// On by default: shape should never be color's backup singer.
    #[serde(default = "default_true")]
    pub glyph_coding: bool,
    /// Show the announcer ticker in the HUD.
    #[serde(default)]
    pub narration: bool,
    #[serde(default)]
    pub assist_speed: AssistSpeed,
    /// Mirrors `AnimState::reduced_motion` so the preference persists
    /// and is discoverable on the Settings screen, not just the `J` key.
    #[serde(default)]
    pub reduced_motion: bool,
}

const fn default_true() -> bool {
    true
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            vision: VisionMode::Standard,
            glyph_coding: true,
            narration: false,
            assist_speed: AssistSpeed::Full,
            reduced_motion: false,
        }
    }
}

impl AccessibilitySettings {
    /// Apply `SNAKE_VISION` / `SNAKE_NARRATION` / `SNAKE_ASSIST_SPEED` /
    /// `SNAKE_REDUCED_MOTION` overrides (used by the CLI entry point;
    /// kept pure here so it is testable without touching the process env).
    pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) {
        if let Some(raw) = get("SNAKE_VISION")
            && let Some(vision) = VisionMode::from_env_str(&raw)
        {
            self.vision = vision;
        }
        if get("SNAKE_NARRATION").is_some() {
            self.narration = true;
        }
        if let Some(raw) = get("SNAKE_ASSIST_SPEED")
            && let Some(speed) = AssistSpeed::from_env_str(&raw)
        {
            self.assist_speed = speed;
        }
        if get("SNAKE_REDUCED_MOTION").is_some() {
            self.reduced_motion = true;
        }
    }

    /// Poison glyph: its own skull when glyph coding is on, the legacy
    /// obstacle-sharing `X` when off.
    #[must_use]
    pub const fn poison_glyph(self) -> &'static str {
        if self.glyph_coding { "☠" } else { "X" }
    }
}

/// What kind of run event an announcement describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnouncementKind {
    Food,
    LevelUp,
    Contract,
    Arena,
    Ghost,
    Rival,
    Expedition,
    Replay,
    Seed,
    Academy,
    Biome,
    Danger,
    Momentum,
    Forage,
    Remnant,
    Coilcraft,
    DecisionDeck,
    HudFocus,
    Wayfinder,
    Reflex,
    Territory,
    Hunt,
    Season,
    Digestion,
    Calm,
    Shadow,
    Conductor,
    Serpent,
    Chronicle,
    Scent,
    Terrain,
    Water,
    Flora,
    Wind,
    Thermal,
    Echo,
    Decay,
    Fire,
    Mycelium,
    Pollinator,
    Aviary,
    Burrow,
    Dew,
    Firefly,
    Tide,
    Butterfly,
    Frog,
    Dragonfly,
    Snail,
    Hedgehog,
    Raccoon,
    Skunk,
    Opossum,
    Porcupine,
    Armadillo,
    Platypus,
    Pangolin,
    Chameleon,
    Axolotl,
    Capybara,
    Meerkat,
    Kangaroo,
    Wombat,
    Echidna,
    Koala,
    Bilby,
    Quokka,
    SugarGlider,
    Devil,
    Numbat,
    Quoll,
    Bandicoot,
    Cricket,
    Owl,
    Deer,
    Fox,
    Rabbit,
    Trophic,
    Frost,
    Beaver,
    Aurora,
    Badger,
    Bat,
    Otter,
    Wolf,
    Lynx,
    Bear,
    Squirrel,
    Mole,
    Crane,
    Weasel,
    Boar,
    Ant,
    Heron,
    Death,
    System,
    Tempo,
}

/// One narrated run event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub tick: u32,
    pub kind: AnnouncementKind,
    pub text: String,
}

/// Maximum retained announcements; older ones fall off the front.
pub const MAX_ANNOUNCEMENTS: usize = 64;

/// Capped narration log. Always recording (it is cheap) so toggling
/// narration mid-run immediately shows recent context; the HUD ticker
/// and any screen-reader-style consumer read from here.
#[derive(Clone, Debug, Default)]
pub struct Announcer {
    log: VecDeque<Announcement>,
    /// Total announcements since reset, including evicted ones.
    pub total: u64,
}

impl Announcer {
    pub fn reset(&mut self) {
        self.log.clear();
        self.total = 0;
    }

    /// Record an event. Identical text on consecutive ticks is
    /// de-duplicated so a repeated trigger cannot flood the ticker.
    pub fn push(&mut self, tick: u32, kind: AnnouncementKind, text: String) {
        if self
            .log
            .back()
            .is_some_and(|last| last.text == text && tick.saturating_sub(last.tick) <= 1)
        {
            return;
        }
        self.total += 1;
        self.log.push_back(Announcement { tick, kind, text });
        while self.log.len() > MAX_ANNOUNCEMENTS {
            self.log.pop_front();
        }
    }

    #[must_use]
    pub fn latest(&self) -> Option<&Announcement> {
        self.log.back()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.log.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.log.is_empty()
    }

    /// HUD ticker line for the most recent announcement.
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        self.latest().map(|a| format!("» {}", a.text))
    }

    /// Game-over recap: how much happened, and the last few beats.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.total == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!("Narration: {} events", self.total)];
        for announcement in self.log.iter().rev().take(3).rev() {
            lines.push(format!("» {}", announcement.text));
        }
        lines
    }
}
