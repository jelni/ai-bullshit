//! Shadow Engine: the sun moves, walls cast, and shade is a place.
//!
//! Playtest evidence (2026-12-28, autopilot seeds 1-2): the board
//! has light *pools* (render/lighting.rs) but no occlusion at all —
//! a wall, an obstacle, and the snake's own body block nothing, the
//! sun never moves, and every cell is lit exactly as brightly as
//! every other cell at the same distance from the head. Seed 1
//! died at tick 679 under a flat, shadowless noon that never
//! changed for the whole run. There was no dark side of anything
//! to play in.
//!
//! The Shadow Engine adds a real sun and real shadowcasting:
//!
//! * **Day cycle** — a [`DAY_CYCLE_TICKS`] cycle of Dawn → Day →
//!   Dusk → Night. The sun sweeps east to west, low at the edges
//!   (long shadows, warm light) and high at noon (short shadows);
//!   at night a faint moon takes over from the opposite side.
//!   Phase changes are narrated and chimed, and the whole scene's
//!   ambient follows the phase in every renderer.
//! * **Shadowcasting** — every tick a sunlight map is computed by
//!   marching from each cell toward the sun: arena walls,
//!   obstacles, the coilcraft husk, and the snake's own body
//!   occlude, so a long body at dusk throws a long shadow you can
//!   literally hide in. The map shades the floor in terminal, web,
//!   and screenshot alike (one model, `render/scene.rs`).
//! * **Shade is a resource** — sunlight at the head is sampled
//!   every tick. Deep shade fills the shade meter and builds a
//!   streak; bright sun drains it. A full meter tips into
//!   **Umbral** for [`UMBRAL_TICKS`] ticks: the head's light turns
//!   violet and shadow feasts pay double.
//! * **Shadow feasts** — eating where the sun does not reach pays
//!   bonus points scaled by how dark the cell is and how long you
//!   have been lurking, into the Food ledger. The route to food
//!   now has a lit side and a dark side, and they pay differently.
//! * **Umbra view** (`U`) — overlays the sunlight map as density
//!   glyphs so the dark side of every wall is readable at a glance.
//!
//! No RNG is touched: the sun is a pure function of the tick, so
//! seeded runs stay seeded — they just finally have a time of day.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Ticks in one full dawn→night cycle. At Normal speed a run that
/// survives ~700 ticks sees morning slide toward noon; a long run
/// lives through dusk and a moonlit night.
pub const DAY_CYCLE_TICKS: u64 = 2400;
/// Cycle position a fresh run starts at: mid-morning, sun already
/// up and shadows already readable.
pub const CYCLE_START_TICK: u64 = 360;
/// Shade line at full noon strength (0..=255 sunlight).
///
/// The live threshold scales with the sun (see
/// [`ShadowEngine::feast_threshold`]) so a dim dusk does not make
/// the whole board a feast.
pub const SHADE_FEAST_MAX_SUN: u8 = 160;
/// Sunlight below this is deep shade at noon strength: the meter
/// fills twice as fast. Scales with the sun like the feast line.
pub const DEEP_SHADE_MAX_SUN: u8 = 90;
/// Shade meter capacity; filling it tips into Umbral.
pub const SHADE_METER_MAX: u32 = 100;
/// How long Umbral lasts once the meter fills.
pub const UMBRAL_TICKS: u32 = 150;
/// Longest shadow the low sun throws, in cells.
pub const MAX_SHADOW_LENGTH: i32 = 14;
/// Shadow-feast bonus cap before the Umbral multiplier.
pub const FEAST_BONUS_CAP: u32 = 16;

/// Time of day in the sun cycle (distinct from the legacy
/// day/night mode flag: this one actually moves).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SunPhase {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl SunPhase {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dawn => "Dawn",
            Self::Day => "Day",
            Self::Dusk => "Dusk",
            Self::Night => "Night",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Dawn => '🌅',
            Self::Day => '☀',
            Self::Dusk => '🌇',
            Self::Night => '🌙',
        }
    }

    /// Audio/narration detail code.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Dawn => 0,
            Self::Day => 1,
            Self::Dusk => 2,
            Self::Night => 3,
        }
    }

    /// Ambient scene multiplier for the phase.
    #[must_use]
    pub const fn ambient(self) -> f32 {
        match self {
            Self::Dawn => 0.82,
            Self::Day => 1.0,
            Self::Dusk => 0.85,
            Self::Night => 0.62,
        }
    }

    /// Warm/cool floor tint for the phase as an RGB multiplier.
    #[must_use]
    pub const fn tint(self) -> (f32, f32, f32) {
        match self {
            Self::Dawn => (1.12, 0.92, 0.78),
            Self::Day => (1.0, 1.0, 1.0),
            Self::Dusk => (1.15, 0.82, 0.66),
            Self::Night => (0.72, 0.82, 1.12),
        }
    }
}

/// What the sun is doing at one cycle position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SunState {
    pub phase: SunPhase,
    /// Unit-ish step toward the sun (one of 8 directions).
    pub toward: (i32, i32),
    /// Shadow length in cells at this elevation.
    pub shadow_length: i32,
    /// Unoccluded sunlight level, 0..=255.
    pub strength: u8,
}

/// Pure sun model: cycle tick in, sun state out. The sun rises in
/// the east (shadows thrown west), climbs to a short-shadow noon,
/// sets in the west, and the moon crosses back at night.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Cycle fraction and clamped strength need no exact casts"
)]
pub fn sun_at(cycle_tick: u64) -> SunState {
    let frac = (cycle_tick % DAY_CYCLE_TICKS) as f32 / DAY_CYCLE_TICKS as f32;
    // Daylight spans frac 0.0..0.6; night is the rest.
    if frac < 0.6 {
        let day_frac = frac / 0.6;
        // Elevation: 0 at dawn/dusk, 1 at noon.
        let elevation = (day_frac * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        // Azimuth sweeps east (+x, low) through south (+y, noon in
        // screen space) to west (-x, low).
        let angle = day_frac * std::f32::consts::PI;
        let toward = quantize(angle.cos(), angle.sin());
        let phase = if day_frac < 0.16 {
            SunPhase::Dawn
        } else if day_frac > 0.84 {
            SunPhase::Dusk
        } else {
            SunPhase::Day
        };
        SunState {
            phase,
            toward,
            shadow_length: shadow_length(elevation),
            strength: elevation.mul_add(165.0, 90.0) as u8,
        }
    } else {
        let night_frac = (frac - 0.6) / 0.4;
        let elevation = (night_frac * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        // The moon crosses the northern sky: toward -y at midnight.
        let angle = night_frac.mul_add(std::f32::consts::PI, std::f32::consts::PI);
        SunState {
            phase: SunPhase::Night,
            toward: quantize(angle.cos(), -angle.sin().abs()),
            shadow_length: shadow_length(elevation * 0.7),
            strength: elevation.mul_add(46.0, 34.0) as u8,
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Length is clamped to 2..=MAX_SHADOW_LENGTH"
)]
fn shadow_length(elevation: f32) -> i32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "Shadow length cap is a tiny constant"
    )]
    let span = (MAX_SHADOW_LENGTH - 2) as f32;
    let len = (1.0 - elevation).mul_add(span, 2.0);
    (len.round() as i32).clamp(2, MAX_SHADOW_LENGTH)
}

/// Snap a direction to one of the 8 compass steps.
fn quantize(dx: f32, dy: f32) -> (i32, i32) {
    let sx = if dx > 0.38 {
        1
    } else if dx < -0.38 {
        -1
    } else {
        0
    };
    let sy = if dy > 0.38 {
        1
    } else if dy < -0.38 {
        -1
    } else {
        0
    };
    if sx == 0 && sy == 0 {
        (0, 1)
    } else {
        (sx, sy)
    }
}

/// Arrow glyph pointing toward the sun (where shadows fall away
/// from), for the HUD.
#[must_use]
pub const fn sun_arrow(toward: (i32, i32)) -> char {
    match toward {
        (1, 0) => '→',
        (1, 1) => '↘',
        (0, 1) => '↓',
        (-1, 1) => '↙',
        (-1, 0) => '←',
        (-1, -1) => '↖',
        (0, -1) => '↑',
        (1, -1) => '↗',
        _ => '☀',
    }
}

/// One shadow-feast payout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowFeast {
    pub bonus: u32,
    pub sun: u8,
    pub umbral: bool,
}

/// Events one shadow tick can raise for audio/narration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowEvent {
    PhaseChanged(SunPhase),
    UmbralStarted,
    UmbralEnded,
}

/// The engine: sun cycle, sunlight map, shade meter, feast ledger.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadowEngine {
    /// Position in the day cycle (advances one per sim tick).
    pub cycle_tick: u64,
    /// Sunlight per cell, row-major `width * height`, 0..=255.
    /// Recomputed every tick; not saved (rebuilt on load).
    #[serde(skip)]
    pub sun_map: Vec<u8>,
    #[serde(skip)]
    pub map_width: u16,
    #[serde(skip)]
    pub map_height: u16,
    /// Umbra view overlay (`U`).
    pub view: bool,
    /// Shade meter 0..=[`SHADE_METER_MAX`].
    pub shade_meter: u32,
    /// Ticks of Umbral remaining.
    pub umbral_ticks: u32,
    /// Current consecutive ticks with the head in shade.
    pub shade_streak: u32,
    pub best_shade_streak: u32,
    /// Lifetime-of-run accounting.
    pub ticks_in_shade: u64,
    pub ticks_in_deep_shade: u64,
    pub feasts: u32,
    pub feast_points: u32,
    pub best_feast: u32,
    pub umbral_entries: u32,
    pub phase_changes: u32,
    /// Last computed coverage, for HUD/playtest evidence.
    pub shadow_cells: u32,
    pub deep_cells: u32,
    /// Sunlight at the head on the last tick.
    pub head_sun: u8,
    #[serde(skip)]
    last_phase: Option<SunPhase>,
}

impl Default for ShadowEngine {
    fn default() -> Self {
        Self {
            cycle_tick: CYCLE_START_TICK,
            sun_map: Vec::new(),
            map_width: 0,
            map_height: 0,
            view: false,
            shade_meter: 0,
            umbral_ticks: 0,
            shade_streak: 0,
            best_shade_streak: 0,
            ticks_in_shade: 0,
            ticks_in_deep_shade: 0,
            feasts: 0,
            feast_points: 0,
            best_feast: 0,
            umbral_entries: 0,
            phase_changes: 0,
            shadow_cells: 0,
            deep_cells: 0,
            head_sun: 255,
            last_phase: None,
        }
    }
}

impl ShadowEngine {
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    pub fn reset(&mut self) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
    }

    #[must_use]
    pub fn sun(&self) -> SunState {
        sun_at(self.cycle_tick)
    }

    #[must_use]
    pub const fn umbral(&self) -> bool {
        self.umbral_ticks > 0
    }

    /// Sunlight at a cell from the last computed map; unoccluded
    /// strength before the first tick (fresh game, menu backdrop).
    #[must_use]
    pub fn sun_at_cell(&self, x: u16, y: u16) -> u8 {
        if x >= self.map_width || y >= self.map_height {
            return self.sun().strength;
        }
        let idx = usize::from(y) * usize::from(self.map_width) + usize::from(x);
        self.sun_map.get(idx).copied().unwrap_or_else(|| self.sun().strength)
    }

    /// Live shade line: 62% of unoccluded strength, capped at
    /// [`SHADE_FEAST_MAX_SUN`]. Shade means *shadowed*, not merely
    /// dim — dusk and night do not turn the whole board dark-side.
    #[must_use]
    pub fn feast_threshold(&self) -> u8 {
        let scaled = u16::from(self.sun().strength) * 62 / 100;
        u8::try_from(scaled).unwrap_or(255).min(SHADE_FEAST_MAX_SUN)
    }

    /// Live deep-shade line: 40% of unoccluded strength, capped.
    #[must_use]
    pub fn deep_threshold(&self) -> u8 {
        let scaled = u16::from(self.sun().strength) * 40 / 100;
        u8::try_from(scaled).unwrap_or(255).min(DEEP_SHADE_MAX_SUN)
    }

    /// Fraction of the board in shade (sun below feast threshold).
    #[must_use]
    pub fn coverage_percent(&self) -> u32 {
        let cells = u32::from(self.map_width) * u32::from(self.map_height);
        (self.shadow_cells * 100).checked_div(cells).unwrap_or(0)
    }

    /// Recompute the sunlight map by marching from every cell
    /// toward the sun. An occluder found `s` steps away blocks a
    /// share of the sun that fades with distance, so shadow edges
    /// are darkest right behind the wall and soften down their
    /// length instead of ending in a hard stamp.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "March coordinates are bounds-checked; levels clamp to 0..=255"
    )]
    pub fn compute_map(
        &mut self,
        width: u16,
        height: u16,
        occluders: &HashSet<Point>,
    ) {
        let sun = self.sun();
        self.map_width = width;
        self.map_height = height;
        self.sun_map.clear();
        self.sun_map
            .resize(usize::from(width) * usize::from(height), sun.strength);
        let mut shadow_cells = 0u32;
        let mut deep_cells = 0u32;
        for y in 0..height {
            for x in 0..width {
                let mut blocked = 0.0f32;
                for step in 1..=sun.shadow_length {
                    let ox = i32::from(x) + sun.toward.0 * step;
                    let oy = i32::from(y) + sun.toward.1 * step;
                    if ox < 0 || oy < 0 || ox >= i32::from(width) || oy >= i32::from(height) {
                        break;
                    }
                    let point = Point {
                        x: ox as u16,
                        y: oy as u16,
                    };
                    if occluders.contains(&point) {
                        // Nearest occluder dominates; farther ones
                        // only deepen what is already blocked.
                        let share = 1.0
                            - (step - 1) as f32 / (sun.shadow_length + 1) as f32;
                        blocked = blocked.max(share);
                        if step == 1 {
                            break;
                        }
                    }
                }
                // Even a fully shadowed cell keeps sky-glow: shade
                // is dark, not void.
                let lit = f32::from(sun.strength) * 0.88f32.mul_add(-blocked, 1.0);
                let level = lit.round().clamp(0.0, 255.0) as u8;
                let idx = usize::from(y) * usize::from(width) + usize::from(x);
                self.sun_map[idx] = level;
                if level < self.feast_threshold() {
                    shadow_cells += 1;
                }
                if level < self.deep_threshold() {
                    deep_cells += 1;
                }
            }
        }
        self.shadow_cells = shadow_cells;
        self.deep_cells = deep_cells;
    }

    /// One sim tick: advance the sun, recompute the map, sample
    /// the head, run the shade meter. Returns events to announce.
    pub fn tick(
        &mut self,
        width: u16,
        height: u16,
        occluders: &HashSet<Point>,
        head: Point,
    ) -> Vec<ShadowEvent> {
        let mut events = Vec::new();
        self.cycle_tick += 1;
        let phase = self.sun().phase;
        if let Some(last) = self.last_phase
            && last != phase
        {
            self.phase_changes += 1;
            events.push(ShadowEvent::PhaseChanged(phase));
        }
        self.last_phase = Some(phase);
        self.compute_map(width, height, occluders);
        self.head_sun = self.sun_at_cell(head.x, head.y);

        if self.umbral_ticks > 0 {
            self.umbral_ticks -= 1;
            if self.umbral_ticks == 0 {
                events.push(ShadowEvent::UmbralEnded);
            }
        }
        if self.head_sun < self.feast_threshold() {
            self.ticks_in_shade += 1;
            self.shade_streak += 1;
            self.best_shade_streak = self.best_shade_streak.max(self.shade_streak);
            let gain = if self.head_sun < self.deep_threshold() {
                self.ticks_in_deep_shade += 1;
                3
            } else {
                2
            };
            if !self.umbral() {
                self.shade_meter = (self.shade_meter + gain).min(SHADE_METER_MAX);
                if self.shade_meter >= SHADE_METER_MAX {
                    self.shade_meter = 0;
                    self.umbral_ticks = UMBRAL_TICKS;
                    self.umbral_entries += 1;
                    events.push(ShadowEvent::UmbralStarted);
                }
            }
        } else {
            self.shade_streak = 0;
            let drain = if self.head_sun > 220 { 2 } else { 1 };
            self.shade_meter = self.shade_meter.saturating_sub(drain);
        }
        events
    }

    /// Eating at `at`: if the sun does not reach that cell, the
    /// feast pays by darkness and lurk time, doubled in Umbral.
    pub fn note_eat(&mut self, at: Point) -> Option<ShadowFeast> {
        let sun = self.sun_at_cell(at.x, at.y);
        let threshold = self.feast_threshold();
        if sun >= threshold {
            return None;
        }
        // Darkness relative to the live shade line, scaled so a
        // moon-shadow feast pays like a noon-shadow feast.
        let darkness = u32::from(threshold - sun) * 160 / u32::from(threshold.max(1));
        let mut bonus = (3 + darkness / 14 + (self.shade_streak / 40).min(4))
            .min(FEAST_BONUS_CAP);
        let umbral = self.umbral();
        if umbral {
            bonus *= 2;
        }
        self.feasts += 1;
        self.feast_points += bonus;
        self.best_feast = self.best_feast.max(bonus);
        Some(ShadowFeast { bonus, sun, umbral })
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.view
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match self.feast_points {
            0 => "Sunbather",
            1..=40 => "Shade Dabbler",
            41..=120 => "Umbra Walker",
            121..=300 => "Eclipse Serpent",
            _ => "Living Shadow",
        }
    }

    #[must_use]
    pub fn hud_label(&self) -> String {
        let sun = self.sun();
        if self.umbral() {
            return format!(
                "🌑 UMBRAL {}t · feasts x2 · {} feast(s) +{} [U]",
                self.umbral_ticks, self.feasts, self.feast_points
            );
        }
        let filled = (self.shade_meter * 5 / SHADE_METER_MAX) as usize;
        let bar: String = (0..5)
            .map(|i| if i < filled { '▰' } else { '▱' })
            .collect();
        format!(
            "{} {} sun{} · shade {} {}% · {}% board dark · feast x{} +{} [U]",
            sun.phase.glyph(),
            sun.phase.name(),
            sun_arrow(sun.toward),
            bar,
            self.shade_meter,
            self.coverage_percent(),
            self.feasts,
            self.feast_points,
        )
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.ticks_in_shade == 0 && self.feasts == 0 {
            return Vec::new();
        }
        vec![format!(
            "🌑 Shadow: {} tick(s) in shade ({} deep, best lurk {}t), {} shadow feast(s) +{} pts (best +{}), {} Umbral entr(ies), {} phase change(s) — {}",
            self.ticks_in_shade,
            self.ticks_in_deep_shade,
            self.best_shade_streak,
            self.feasts,
            self.feast_points,
            self.best_feast,
            self.umbral_entries,
            self.phase_changes,
            self.rank(),
        )]
    }
}

impl Game {
    /// Toggle umbra view (`U`), with audio + narration + chat.
    pub fn toggle_shadow_view(&mut self) -> bool {
        let view = self.shadow.toggle_view();
        self.emit_audio(AudioEvent::Shadow {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Shadow,
            if view {
                format!(
                    "Umbra view on: {}% of the board is in shade; eat in the dark for shadow feasts",
                    self.shadow.coverage_percent()
                )
            } else {
                "Umbra view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Shadow: umbra view {} (U toggles; walls and your own body cast real shadows).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::DarkMagenta,
        ));
        view
    }

    /// Shadow tick (see `shadow.rs`): advance the sun, cast the
    /// map from walls/obstacles/husk/body, run the shade meter,
    /// announce phase changes and Umbral.
    pub(crate) fn update_shadow(&mut self) {
        if self.state != GameState::Playing
            || !ShadowEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        let mut occluders: HashSet<Point> = self.arena.walls.clone();
        occluders.extend(self.obstacles.iter().copied());
        occluders.extend(self.coilcraft.husk.iter().copied());
        // The body casts; the head does not shadow itself.
        occluders.extend(self.snake.body.iter().skip(1).copied());
        let head = self.snake.head();
        let events = self.shadow.tick(self.width, self.height, &occluders, head);
        for event in events {
            match event {
                ShadowEvent::PhaseChanged(phase) => {
                    self.emit_audio(AudioEvent::Shadow {
                        moment: 0,
                        detail: phase.level(),
                    });
                    let sun = self.shadow.sun();
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Shadow,
                        format!(
                            "{}: the sun stands {}; shadows stretch {} cells, {}% of the board is dark",
                            phase.name(),
                            sun_arrow(sun.toward),
                            sun.shadow_length,
                            self.shadow.coverage_percent(),
                        ),
                    );
                }
                ShadowEvent::UmbralStarted => {
                    self.emit_audio(AudioEvent::Shadow {
                        moment: 2,
                        detail: 1,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌑 UMBRAL — FEASTS x2".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Shadow,
                        "Umbral: the shade meter filled; shadow feasts pay double for a while"
                            .to_string(),
                    );
                }
                ShadowEvent::UmbralEnded => {
                    self.emit_audio(AudioEvent::Shadow {
                        moment: 2,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Shadow,
                        "Umbral fades; the shade meter must fill again".to_string(),
                    );
                }
            }
        }
    }

    /// A meal landed at `at`: if it was eaten in shade, pay the
    /// shadow feast into the Food ledger with popup and chime.
    /// Same own-meal identity guard as digestion.
    pub(crate) fn note_shadow_feast(&mut self, at: Point) {
        if !ShadowEngine::mode_supported(self.mode) || self.academy.is_active() {
            return;
        }
        let head = self.snake.head();
        let own_meal =
            at == head || at.x.abs_diff(head.x) + at.y.abs_diff(head.y) == 1;
        let companion_meal = self
            .companion
            .as_ref()
            .is_some_and(|comp| comp.position == at)
            && at != head;
        let player2_meal = self
            .player2
            .as_ref()
            .is_some_and(|p2| p2.head() == at)
            && at != head;
        if !own_meal || companion_meal || player2_meal {
            return;
        }
        let Some(feast) = self.shadow.note_eat(at) else {
            return;
        };
        self.score = self.score.saturating_add(feast.bonus);
        self.director
            .award(super::ScoreSource::Food, feast.bonus);
        self.emit_audio(AudioEvent::Shadow {
            moment: 1,
            detail: u8::try_from((feast.bonus / 4).min(9)).unwrap_or(9),
        });
        self.spawn_particles(
            f32::from(at.x),
            f32::from(at.y),
            10,
            crate::color::Color::Magenta,
            '🌑',
        );
        self.spawn_floating_text(
            f32::from(at.x),
            f32::from(at.y.saturating_sub(1)),
            format!(
                "SHADOW FEAST +{}{}",
                feast.bonus,
                if feast.umbral { " UMBRAL" } else { "" }
            ),
            crate::color::Color::Magenta,
        );
        if feast.bonus >= 14 || feast.umbral {
            self.narrate(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Shadow,
                format!(
                    "Shadow feast: eaten at {} sunlight for +{} points{}",
                    feast.sun,
                    feast.bonus,
                    if feast.umbral { " (Umbral doubled)" } else { "" },
                ),
            );
        }
    }
}
