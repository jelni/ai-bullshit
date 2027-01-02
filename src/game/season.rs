//! Season Engine: the year turns over the board, and weather is
//! a resource you can spend.
//!
//! Playtest evidence (2026-12-27, headless autopilot, release,
//! 20000 ticks x 3 seeds): `SinglePlayer` seed 1 ended at 470
//! ticks, seed 2 at 303, seed 3 at 1031 — and the environment
//! barely moved in any of them. Seed 3's biome never shifted in
//! 1031 ticks (`shifts=0`, still Meadow, "Frostfall in 1 food");
//! seeds 1 and 2 sat in Frostfall from their first shift to
//! game over. Biomes advance only when you eat, so a starving
//! run's world is frozen, and the `Weather` enum every mode
//! carries is set once at mode start and never changes in
//! normal play: no front ever arrives, nothing is ever forecast,
//! and the board has no temporal rhythm of its own. Every other
//! system added this week lives on the floor (forage, remnant,
//! territory, prey); nothing lives in the sky.
//!
//! The Season Engine gives the run a year:
//!
//! * **Four seasons turn on a clock**, not on your appetite:
//!   Spring, Summer, Autumn, Winter, 720 ticks each, starting
//!   season rolled from the run seed. Each turn is announced
//!   and pays a seasonal gift (a forage burst, stamina, harvest
//!   coins, Reflex charge), so time itself is now a resource
//!   the run routes around.
//! * **Weather fronts roll through each season** — Bloom, Rain,
//!   and Storm in spring; Heatwave, Gale, and Fog in summer;
//!   Leaf-Fall, Gale, and Rain in autumn; Snowfall, Frost, and
//!   Fog in winter, with Clear spells between. Every front is
//!   **forecast**: the next front is rolled when the current one
//!   arrives, and the HUD counts it down, so "Storm in 60t" is a
//!   routing decision, not a surprise.
//! * **Fronts bend the ecology you already play.** Rain and
//!   Bloom hurry forage sprouting and refresh prey; a Heatwave
//!   drains sprint stamina unless you ride your own turf
//!   (territory is shade); a Gale pays stamina downwind and
//!   taxes it upwind; Fog and Storm sharpen Reflex; Snowfall
//!   and Frost freeze your ink in place and slow prey. The
//!   systems stop being parallel minigames and start sharing
//!   weather.
//! * **Exposure is weather you bank.** Standing in a front
//!   fills the Exposure meter; `J` **attunes** — spending 50
//!   exposure to turn the current sky into a verb: Rain washes
//!   mines away, Storm calls lightning that shatters obstacles,
//!   Gale becomes a tailwind, Fog clears into Reflex, Snowfall
//!   deep-freezes prey and ink, Heatwave flares off your turf,
//!   Leaf-Fall pays a harvest. In a Clear spell the season
//!   itself answers instead, so banked exposure never rots.
//!
//! Precipitation renders in terminal, web, and screenshot
//! (pollen, rain streaks, leaves, snow, fog), density scaled by
//! front intensity, from a deterministic cell hash so seeded
//! runs and replays stay seeded. Fronts, seasons, and wind come
//! from a private splitmix stream seeded by the run seed (never
//! `Game::rng`). The opening front is a 200-tick Clear settling
//! spell, so staged movement tests keep their exact scores, and
//! academy lessons are gated out.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::{Game, GameMode, GameState, Sky, Weather};
use crate::audio::AudioEvent;
use crate::snake::{Direction, Point};

/// Ticks in one season. A short `SinglePlayer` run (300-1000t)
/// sees one or two turns; a long run lives through years.
pub const SEASON_LENGTH_TICKS: u32 = 720;
/// Opening Clear spell, so a run starts readable and staged
/// tests keep exact scores.
pub const SEASON_SETTLING_TICKS: u32 = 200;
/// Shortest / longest rolled front.
pub const FRONT_MIN_TICKS: u32 = 240;
/// See [`FRONT_MIN_TICKS`].
pub const FRONT_MAX_TICKS: u32 = 420;
/// Exposure an attunement spends.
pub const ATTUNE_COST: f32 = 50.0;
/// Exposure cap.
pub const EXPOSURE_MAX: f32 = 100.0;
/// Ticks between attunements.
pub const ATTUNE_COOLDOWN_TICKS: u32 = 140;
/// HUD shows the forecast inside this window.
pub const FORECAST_WINDOW_TICKS: u32 = 180;
/// Forecast warning fires once at this distance.
pub const FORECAST_WARN_TICKS: u32 = 60;

/// The four seasons, in turning order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Spring => "Spring",
            Self::Summer => "Summer",
            Self::Autumn => "Autumn",
            Self::Winter => "Winter",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Spring => '\u{2740}',
            Self::Summer => '\u{2600}',
            Self::Autumn => '\u{1f342}',
            Self::Winter => '\u{2744}',
        }
    }

    /// Season tint (r, g, b) for renderers.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Spring => (140, 235, 160),
            Self::Summer => (255, 214, 110),
            Self::Autumn => (240, 150, 80),
            Self::Winter => (170, 210, 255),
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Spring => Self::Summer,
            Self::Summer => Self::Autumn,
            Self::Autumn => Self::Winter,
            Self::Winter => Self::Spring,
        }
    }

    /// 0..=3, for audio pitch.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Spring => 0,
            Self::Summer => 1,
            Self::Autumn => 2,
            Self::Winter => 3,
        }
    }

    /// What the season's turn gifts the run, in words.
    #[must_use]
    pub const fn gift_line(self) -> &'static str {
        match self {
            Self::Spring => "forage bursts into sprout",
            Self::Summer => "long light refuels stamina",
            Self::Autumn => "the harvest pays coins",
            Self::Winter => "cold sharpens reflexes",
        }
    }
}

/// A weather front rolling over the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Front {
    Clear,
    Bloom,
    Rain,
    Storm,
    Heatwave,
    Gale,
    Fog,
    LeafFall,
    Snowfall,
    Frost,
}

impl Front {
    pub const ALL: [Self; 10] = [
        Self::Clear,
        Self::Bloom,
        Self::Rain,
        Self::Storm,
        Self::Heatwave,
        Self::Gale,
        Self::Fog,
        Self::LeafFall,
        Self::Snowfall,
        Self::Frost,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Bloom => "Bloom",
            Self::Rain => "Rain",
            Self::Storm => "Storm",
            Self::Heatwave => "Heatwave",
            Self::Gale => "Gale",
            Self::Fog => "Fog",
            Self::LeafFall => "Leaf-Fall",
            Self::Snowfall => "Snowfall",
            Self::Frost => "Frost",
        }
    }

    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Clear => '\u{2600}',
            Self::Bloom => '\u{1f338}',
            Self::Rain => '\u{1f327}',
            Self::Storm => '\u{26c8}',
            Self::Heatwave => '\u{1f525}',
            Self::Gale => '\u{1f32c}',
            Self::Fog => '\u{1f32b}',
            Self::LeafFall => '\u{1f341}',
            Self::Snowfall => '\u{1f328}',
            Self::Frost => '\u{1f9ca}',
        }
    }

    /// Front color (r, g, b) for renderers and lights.
    #[must_use]
    pub const fn color(self) -> (u8, u8, u8) {
        match self {
            Self::Clear => (255, 230, 160),
            Self::Bloom => (255, 170, 210),
            Self::Rain => (120, 170, 255),
            Self::Storm => (190, 160, 255),
            Self::Heatwave => (255, 140, 70),
            Self::Gale => (190, 235, 220),
            Self::Fog => (200, 205, 215),
            Self::LeafFall => (245, 170, 90),
            Self::Snowfall => (235, 242, 255),
            Self::Frost => (160, 225, 255),
        }
    }

    /// Precipitation glyph drawn on empty cells; `None` for
    /// Clear (the sky itself is the visual).
    #[must_use]
    pub const fn precip_glyph(self) -> Option<char> {
        match self {
            Self::Clear => None,
            Self::Bloom => Some('\u{273f}'),
            Self::Rain => Some('\u{2571}'),
            Self::Storm => Some('\u{2572}'),
            Self::Heatwave => Some('~'),
            Self::Gale => Some('\u{2192}'),
            Self::Fog => Some('\u{2591}'),
            Self::LeafFall => Some('\u{2766}'),
            Self::Snowfall => Some('\u{2744}'),
            Self::Frost => Some('\u{2736}'),
        }
    }

    /// What attuning to this front does, in words (HUD/help).
    #[must_use]
    pub const fn attune_line(self) -> &'static str {
        match self {
            Self::Clear => "the season itself answers",
            Self::Bloom => "bloom burst: forage + stamina",
            Self::Rain => "wash mines away, refuel",
            Self::Storm => "call lightning on obstacles",
            Self::Heatwave => "sunflare off your turf",
            Self::Gale => "tailwind: stamina + reflex",
            Self::Fog => "clarity: reflex + points",
            Self::LeafFall => "harvest: coins + points",
            Self::Snowfall | Self::Frost => "deep freeze prey and ink",
        }
    }

    /// Ambient ecology line, for narration when a front arrives.
    #[must_use]
    pub const fn ambient_line(self) -> &'static str {
        match self {
            Self::Clear => "the sky clears",
            Self::Bloom => {
                "the meadow grows thick, forage sprouts hurry"
            }
            Self::Rain => {
                "forage sprouts hurry, waters rise, and rain washes your trail from the boss"
            }
            Self::Storm => "reflexes sharpen under thunder",
            Self::Heatwave => {
                "stamina drains off your turf; flora wilts, seeps dry"
            }
            Self::Gale => "downwind pays stamina, upwind taxes it",
            Self::Fog => "fog blinds eyes but scent pools: prey and boss see less, the boss smells farther",
            Self::LeafFall => {
                "leaves cover and preserve your ink; flora thins"
            }
            Self::Snowfall | Self::Frost => {
                "ink and water freeze, prey slow, and snow keeps your tracks for the boss"
            }
        }
    }

    /// 0..=3, for audio pitch.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Clear | Self::Bloom | Self::LeafFall => 0,
            Self::Rain | Self::Gale | Self::Fog => 1,
            Self::Heatwave | Self::Snowfall => 2,
            Self::Storm | Self::Frost => 3,
        }
    }

    /// This front as eyes and noses feel it
    /// (`FrontSenses`): the hunt and the boss read this, so
    /// weather bends the chase itself and not only the
    /// paint. Fog blinds eyes but scent pools in it; rain
    /// and storm wash the trail and mask a slip-out; a
    /// gale scatters scent; snow and frost keep tracks, so
    /// hiding takes longer and the boss nose reaches
    /// farther. Intensity (1..=3) scales the sight, prey,
    /// and exposed-mask deltas; the nose and shake deltas
    /// are the front's character at any strength.
    #[must_use]
    pub const fn senses(self, intensity: u8) -> FrontSenses {
        let i = if intensity == 0 {
            1
        } else if intensity > 3 {
            3
        } else {
            intensity
        } as i16;
        // (sight, prey, boss nose, shake, exposed mask)
        let (sight, prey, nose, shake, exposed) = match self {
            Self::Clear | Self::Bloom => (0, 0, 2, 0, 0),
            Self::Rain => (-2, -1, 1, -1, 15),
            Self::Storm => (-3, -2, 1, -2, 25),
            Self::Heatwave => (-1, -1, 1, 0, 5),
            Self::Gale => (-1, 0, 1, -1, 10),
            Self::Fog => (-4, -2, 3, -1, 10),
            Self::LeafFall => (-1, 0, 2, 0, 0),
            Self::Snowfall => (-2, -1, 3, 2, -10),
            Self::Frost => (0, 0, 3, 1, -5),
        };
        FrontSenses {
            sight_delta: sight * i,
            prey_delta: prey * i,
            boss_nose: nose,
            shake_delta: shake,
            exposed_delta: exposed * i as i32,
        }
    }

    /// This front as the land feels it (`Sky`): the flora,
    /// water, and digger-soil systems read this, so a Rain
    /// front actually raises the waterline and blooms the
    /// meadow, a Heatwave wilts and dries, and Snowfall
    /// freezes the surface. Intensity (1..=3) scales the
    /// growth/wither rates and turns rain into a downpour
    /// or heat scorching. Fronts run 240..=420 ticks, so a long
    /// front crosses the 240-tick flood/bloom/wilt lines
    /// near its end and a short one only bends growth —
    /// the forecast is a routing decision for the land too.
    #[must_use]
    pub const fn sky(self, intensity: u8) -> Sky {
        let i = if intensity == 0 {
            1
        } else if intensity > 3 {
            3
        } else {
            intensity
        } as u64;
        match self {
            Self::Clear => Sky::new(0, 0, false, 34, 2),
            // Pollen and damp earth: growth without flooding.
            Self::Bloom => Sky::new(1, 0, false, 70 + 20 * i, 0),
            Self::Rain => Sky::new(
                if i >= 2 { 3 } else { 2 },
                0,
                false,
                90 + 30 * i,
                0,
            ),
            Self::Storm => Sky::new(3, 0, false, 140 + 10 * i, 6),
            Self::Heatwave => Sky::new(
                0,
                if i >= 3 { 3 } else { 2 },
                false,
                10 - 2 * i,
                30 + 15 * i,
            ),
            Self::Gale => Sky::new(0, 0, false, 20, 20),
            Self::Fog => Sky::new(1, 0, false, 45, 0),
            // Autumn dieback: the meadow thins, ink keeps.
            Self::LeafFall => Sky::new(0, 0, false, 25, 15),
            Self::Snowfall => Sky::new(1, 0, true, 0, 3),
            Self::Frost => Sky::new(1, 0, true, 2, 10),
        }
    }

    /// Weighted front table for a season (Clear spells included).
    #[must_use]
    pub const fn table(season: Season) -> &'static [(Self, u32)] {
        match season {
            Season::Spring => &[
                (Self::Clear, 3),
                (Self::Bloom, 3),
                (Self::Rain, 3),
                (Self::Storm, 1),
            ],
            Season::Summer => &[
                (Self::Clear, 3),
                (Self::Heatwave, 3),
                (Self::Gale, 2),
                (Self::Fog, 1),
                (Self::Storm, 1),
            ],
            Season::Autumn => &[
                (Self::Clear, 3),
                (Self::LeafFall, 3),
                (Self::Gale, 2),
                (Self::Rain, 2),
            ],
            Season::Winter => &[
                (Self::Clear, 2),
                (Self::Snowfall, 3),
                (Self::Frost, 2),
                (Self::Fog, 2),
                (Self::Gale, 1),
            ],
        }
    }
}

/// How a front bends the hunt's senses (see
/// `Front::senses`). Deltas apply on top of the sun-bent
/// radii: `sight_delta` to the boss sight radius,
/// `prey_delta` to each prey's sense radius (floored at
/// its flee radius), `boss_nose` replaces the clear-air
/// smell-through-cover radius, `shake_delta` shifts the
/// hidden streak that breaks boss tracking, and
/// `exposed_delta` shifts how long a searching boss stays
/// fooled by an exposed head beyond its sight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontSenses {
    pub sight_delta: i16,
    pub prey_delta: i16,
    pub boss_nose: u16,
    pub shake_delta: i32,
    pub exposed_delta: i32,
}

impl FrontSenses {
    /// Clear air: every delta zero, the baseline nose.
    pub const CLEAR: Self = Self {
        sight_delta: 0,
        prey_delta: 0,
        boss_nose: 2,
        shake_delta: 0,
        exposed_delta: 0,
    };
}

/// Things the game layer must make visible/audible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeasonEvent {
    /// A new front arrived over the board.
    FrontArrived { front: Front, intensity: u8 },
    /// The season turned; the gift is the game's to pay.
    SeasonTurned { season: Season },
    /// The forecast front is [`FORECAST_WARN_TICKS`] out.
    ForecastWarning { front: Front },
    /// Exposure crossed the attune cost: the verb is ready.
    AttuneReady,
}

/// Result of an attunement the game layer applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attunement {
    /// Front (or Clear, meaning the season) attuned to.
    pub front: Front,
    pub season: Season,
}

/// Why an attunement was refused, in words for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttuneRefusal {
    NotEnoughExposure,
    CoolingDown,
}

impl AttuneRefusal {
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::NotEnoughExposure => "attune needs 50 exposure: stand in weather",
            Self::CoolingDown => "attunement still settling",
        }
    }
}

/// The whole season state for one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SeasonEngine {
    pub season: Season,
    /// Ticks left in the current season.
    pub season_ticks_left: u32,
    pub front: Front,
    /// 1..=3: precipitation density and exposure rate.
    pub intensity: u8,
    /// Ticks left in the current front.
    pub front_ticks_left: u32,
    /// Forecast: the front already rolled to arrive next.
    pub next_front: Front,
    pub next_intensity: u8,
    /// Wind heading for Gale/Storm (0 up, 1 right, 2 down, 3 left).
    pub wind: u8,
    /// Banked weather, 0..=[`EXPOSURE_MAX`].
    pub exposure: f32,
    pub attune_cooldown: u32,
    /// Private splitmix stream; never `Game::rng`.
    rng_state: u64,
    pub ticks_total: u32,
    pub fronts_seen: u32,
    pub seasons_turned: u32,
    pub years: u32,
    pub attunements: u32,
    pub refused: u32,
    pub points_total: u32,
    pub coins_total: u32,
    pub exposure_peak: f32,
    /// Forecast warning already fired for the incoming front.
    warned: bool,
    /// Attune-ready chime already fired for this charge.
    ready_chimed: bool,
}

impl Default for SeasonEngine {
    fn default() -> Self {
        Self {
            season: Season::Spring,
            season_ticks_left: SEASON_LENGTH_TICKS,
            front: Front::Clear,
            intensity: 1,
            front_ticks_left: SEASON_SETTLING_TICKS,
            next_front: Front::Bloom,
            next_intensity: 1,
            wind: 1,
            exposure: 0.0,
            attune_cooldown: 0,
            rng_state: 0x5EA5_0E00_0000_0001,
            ticks_total: 0,
            fronts_seen: 0,
            seasons_turned: 0,
            years: 0,
            attunements: 0,
            refused: 0,
            points_total: 0,
            coins_total: 0,
            exposure_peak: 0.0,
            warned: false,
            ready_chimed: false,
        }
    }
}

impl SeasonEngine {
    /// Modes where the floor is a shared arena (same set as the
    /// Hunt prey and Territory ink).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// The current front as the land feels it.
    #[must_use]
    pub const fn sky(&self) -> Sky {
        self.front.sky(self.intensity)
    }

    /// Fresh run: starting season, wind, and forecast rolled
    /// from the run seed; opening front is the Clear settling
    /// spell.
    pub fn reset(&mut self, run_seed: u64) {
        *self = Self::default();
        self.rng_state =
            super::splitmix64(run_seed ^ 0x5EA5_0E5E_ED00_0001).max(1);
        let roll = self.next_rand();
        self.season = Season::ALL[usize::try_from(roll % 4).unwrap_or(0)];
        self.wind = u8::try_from((roll >> 8) % 4).unwrap_or(1);
        self.next_front = self.roll_front(self.season);
        self.next_intensity = self.roll_intensity();
    }

    const fn next_rand(&mut self) -> u64 {
        self.rng_state = super::splitmix64(self.rng_state);
        self.rng_state
    }

    fn roll_front(&mut self, season: Season) -> Front {
        let table = Front::table(season);
        let total: u32 = table.iter().map(|(_, weight)| weight).sum();
        let mut roll = u32::try_from(self.next_rand() % u64::from(total.max(1)))
            .unwrap_or(0);
        for (front, weight) in table {
            if roll < *weight {
                return *front;
            }
            roll -= weight;
        }
        Front::Clear
    }

    fn roll_intensity(&mut self) -> u8 {
        1 + u8::try_from(self.next_rand() % 3).unwrap_or(0)
    }

    fn roll_duration(&mut self) -> u32 {
        FRONT_MIN_TICKS
            + u32::try_from(
                self.next_rand()
                    % u64::from(FRONT_MAX_TICKS - FRONT_MIN_TICKS + 1),
            )
            .unwrap_or(0)
    }

    /// Exposure gained per tick standing in the current front.
    /// Clear banks nothing (and slowly decays in [`Self::tick`]).
    #[must_use]
    pub fn exposure_rate(&self) -> f32 {
        if self.front == Front::Clear {
            0.0
        } else {
            0.10f32.mul_add(f32::from(self.intensity), 0.08)
        }
    }

    /// Wind heading as a direction (Gale/Storm).
    #[must_use]
    pub const fn wind_direction(&self) -> Direction {
        match self.wind % 4 {
            0 => Direction::Up,
            2 => Direction::Down,
            3 => Direction::Left,
            _ => Direction::Right,
        }
    }

    #[must_use]
    pub const fn wind_name(&self) -> &'static str {
        match self.wind % 4 {
            0 => "north",
            2 => "south",
            3 => "west",
            _ => "east",
        }
    }

    /// True when an attunement can be spent right now.
    #[must_use]
    pub fn attune_ready(&self) -> bool {
        self.exposure >= ATTUNE_COST && self.attune_cooldown == 0
    }

    /// One season tick: turn the year, roll fronts, bank or
    /// decay exposure. Ambient ecology effects are the game
    /// layer's (it owns forage/prey/ink/stamina).
    pub fn tick(&mut self) -> Vec<SeasonEvent> {
        let mut events = Vec::new();
        self.ticks_total = self.ticks_total.saturating_add(1);
        if self.attune_cooldown > 0 {
            self.attune_cooldown -= 1;
        }

        // Exposure: weather banks, clear sky slowly spends it.
        let rate = self.exposure_rate();
        if rate > 0.0 {
            self.exposure = (self.exposure + rate).min(EXPOSURE_MAX);
        } else {
            self.exposure = (self.exposure - 0.04).max(0.0);
        }
        self.exposure_peak = self.exposure_peak.max(self.exposure);
        if self.attune_ready() && !self.ready_chimed {
            self.ready_chimed = true;
            events.push(SeasonEvent::AttuneReady);
        }
        if self.exposure < ATTUNE_COST {
            self.ready_chimed = false;
        }

        // Forecast warning, once per incoming front.
        if !self.warned
            && self.front_ticks_left <= FORECAST_WARN_TICKS
            && self.next_front != Front::Clear
        {
            self.warned = true;
            events.push(SeasonEvent::ForecastWarning {
                front: self.next_front,
            });
        }

        // Front turnover: the forecast arrives, a new one rolls
        // against the season it will land in.
        if self.front_ticks_left > 0 {
            self.front_ticks_left -= 1;
        }
        if self.front_ticks_left == 0 {
            self.front = self.next_front;
            self.intensity = self.next_intensity;
            self.front_ticks_left = self.roll_duration();
            self.wind = u8::try_from(self.next_rand() % 4).unwrap_or(1);
            self.fronts_seen = self.fronts_seen.saturating_add(1);
            self.warned = false;
            events.push(SeasonEvent::FrontArrived {
                front: self.front,
                intensity: self.intensity,
            });
            let landing = if self.season_ticks_left <= self.front_ticks_left {
                self.season.next()
            } else {
                self.season
            };
            self.next_front = self.roll_front(landing);
            // A forecast that repeats the current front is no
            // forecast at all; reroll a few times for a change.
            for _ in 0..3 {
                if self.next_front != self.front {
                    break;
                }
                self.next_front = self.roll_front(landing);
            }
            self.next_intensity = self.roll_intensity();
        }

        // Season turnover.
        if self.season_ticks_left > 0 {
            self.season_ticks_left -= 1;
        }
        if self.season_ticks_left == 0 {
            self.season = self.season.next();
            self.season_ticks_left = SEASON_LENGTH_TICKS;
            self.seasons_turned = self.seasons_turned.saturating_add(1);
            if self.season == Season::Spring {
                self.years = self.years.saturating_add(1);
            }
            events.push(SeasonEvent::SeasonTurned {
                season: self.season,
            });
        }

        events
    }

    /// Spend exposure to attune (`J`). On success the game layer
    /// applies the front's (or season's) effect.
    ///
    /// # Errors
    /// [`AttuneRefusal`] when exposure is short or the previous
    /// attunement is still settling.
    pub fn attune(&mut self) -> Result<Attunement, AttuneRefusal> {
        if self.attune_cooldown > 0 {
            self.refused = self.refused.saturating_add(1);
            return Err(AttuneRefusal::CoolingDown);
        }
        if self.exposure < ATTUNE_COST {
            self.refused = self.refused.saturating_add(1);
            return Err(AttuneRefusal::NotEnoughExposure);
        }
        self.exposure -= ATTUNE_COST;
        self.attune_cooldown = ATTUNE_COOLDOWN_TICKS;
        self.attunements = self.attunements.saturating_add(1);
        self.ready_chimed = false;
        Ok(Attunement {
            front: self.front,
            season: self.season,
        })
    }

    /// Deterministic precipitation test for renderers: should
    /// cell (`x`, `y`) show a precip glyph at `tick`? Density
    /// scales with intensity; the hash is pure, so seeded runs,
    /// replays, and screenshots agree frame for frame.
    #[must_use]
    pub fn precip_at(&self, x: u16, y: u16, tick: u32) -> bool {
        if self.front.precip_glyph().is_none() {
            return false;
        }
        // Precipitation falls: the pattern scrolls down (and
        // sideways in a gale) as ticks pass.
        let fall = tick / 2;
        let drift = if self.front == Front::Gale {
            fall
        } else {
            0
        };
        let hash = super::splitmix64(
            (u64::from(x) << 32)
                ^ (u64::from(y.wrapping_add(u16::try_from(fall % 512).unwrap_or(0))) << 8)
                ^ u64::from(x.wrapping_add(u16::try_from(drift % 512).unwrap_or(0)))
                ^ 0x5EA5_0E11_0000_0001,
        );
        let density = u64::from(self.intensity) * 6 + 4;
        hash % 100 < density
    }

    /// Weatherkeeper rank from attunements and seasons lived.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.attunements, self.seasons_turned) {
            (0, _) => "Fair-Weather Snake",
            (1..=2, _) => "Sky Watcher",
            (3..=5, _) => "Front Runner",
            (6..=10, _) => "Weatherworker",
            _ => "The Fifth Season",
        }
    }

    /// HUD fragment, e.g.
    /// `❀ Spring · 🌧 Rain 123t · exposure ▰▰▱▱▱ [J] · next Gale 45t`.
    /// Always non-empty while supported, so the sky is readable
    /// and the verb discoverable.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let mut label = format!(
            "{} {} · {} {} {}t",
            self.season.glyph(),
            self.season.name(),
            self.front.glyph(),
            self.front.name(),
            self.front_ticks_left
        );
        if matches!(self.front, Front::Gale | Front::Storm) {
            let _ = write!(label, " {}", self.wind_name());
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "exposure is clamped to 0..=EXPOSURE_MAX"
        )]
        let filled =
            ((self.exposure / EXPOSURE_MAX * 5.0).round() as usize).min(5);
        label.push_str(" · exposure ");
        for slot in 0..5 {
            label.push(if slot < filled { '\u{25b0}' } else { '\u{25b1}' });
        }
        if self.attune_ready() {
            label.push_str(" [J attune!]");
        } else {
            label.push_str(" [J]");
        }
        if self.front_ticks_left <= FORECAST_WINDOW_TICKS {
            let _ = write!(
                label,
                " · next {} {}t",
                self.next_front.name(),
                self.front_ticks_left
            );
        }
        label
    }

    /// Game-over summary lines. Empty before the first front:
    /// a quiet sky stays quiet.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.fronts_seen == 0 && self.attunements == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Season {}: {} front(s), {} season turn(s), {} attunement(s) for {} pts and {} coins, exposure peak {:.0}",
            self.rank(),
            self.fronts_seen,
            self.seasons_turned,
            self.attunements,
            self.points_total,
            self.coins_total,
            self.exposure_peak,
        )];
        if self.years > 0 {
            lines.push(format!(
                "Season ledger: lived through {} full year(s) on this board",
                self.years
            ));
        }
        lines
    }
}

impl Game {
    /// The sky the land systems (flora, water, digger soil)
    /// feel this tick. A mode that sets its own weather
    /// (Rain/Snow/wildfire modes) keeps it; in normal play
    /// the mode weather is `Clear` all run, so the season
    /// engine's rolling front is the sky — rain floods and
    /// blooms, heat wilts and dries, snowfall freezes.
    #[must_use]
    pub fn land_sky(&self) -> Sky {
        if self.weather != Weather::Clear {
            Sky::from_weather(self.weather)
        } else if SeasonEngine::mode_supported(self.mode)
            && !self.academy.is_active()
        {
            self.season.sky()
        } else {
            Sky::from_weather(Weather::Clear)
        }
    }

    /// Season tick (see `season.rs`): turn the year, arrive
    /// fronts, pay season gifts, and bend the ecology — forage,
    /// prey, ink, stamina, reflex — to the current sky. Runs
    /// after hunt so every system it touches has moved.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: events, gifts, ambient ecology"
    )]
    pub fn update_season(&mut self) {
        if self.state != GameState::Playing
            || !SeasonEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        let head = self.snake.head();
        let (hx, hy) = (f32::from(head.x), f32::from(head.y));
        for event in self.season.tick() {
            match event {
                SeasonEvent::FrontArrived { front, intensity } => {
                    self.emit_audio(AudioEvent::Season {
                        moment: 0,
                        detail: front.level(),
                    });
                    self.spawn_floating_text(
                        hx,
                        (hy - 1.0).max(0.0),
                        format!(
                            "{} {} ARRIVES",
                            front.glyph(),
                            front.name().to_uppercase()
                        ),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Season,
                        format!(
                            "{} front arrived (intensity {}): {}; {} forecast next",
                            front.name(),
                            intensity,
                            front.ambient_line(),
                            self.season.next_front.name()
                        ),
                    );
                }
                SeasonEvent::SeasonTurned { season } => {
                    self.emit_audio(AudioEvent::Season {
                        moment: 1,
                        detail: season.level(),
                    });
                    self.spawn_floating_text(
                        hx,
                        (hy - 1.0).max(0.0),
                        format!(
                            "{} {}",
                            season.glyph(),
                            season.name().to_uppercase()
                        ),
                        crate::color::Color::Yellow,
                    );
                    self.spawn_particles(
                        hx,
                        hy,
                        22,
                        crate::color::Color::Yellow,
                        season.glyph(),
                    );
                    // The season's gift.
                    match season {
                        Season::Spring => {
                            self.forage.spawn_cooldown = 0;
                        }
                        Season::Summer => {
                            if let Some(event) = self.momentum.refuel(30.0) {
                                self.handle_momentum_events(vec![event]);
                            }
                        }
                        Season::Autumn => {
                            self.stats.coins =
                                self.stats.coins.saturating_add(15);
                            self.season.coins_total =
                                self.season.coins_total.saturating_add(15);
                        }
                        Season::Winter => {
                            let full = self.reflex.fill(25.0);
                            self.reflex_note_fill(full);
                        }
                    }
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Season,
                        format!(
                            "{} begins: {}",
                            season.name(),
                            season.gift_line()
                        ),
                    );
                }
                SeasonEvent::ForecastWarning { front } => {
                    self.emit_audio(AudioEvent::Season {
                        moment: 4,
                        detail: front.level(),
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Season,
                        format!(
                            "Forecast: {} arrives in {} ticks ({})",
                            front.name(),
                            FORECAST_WARN_TICKS,
                            front.ambient_line()
                        ),
                    );
                }
                SeasonEvent::AttuneReady => {
                    self.emit_audio(AudioEvent::Season {
                        moment: 5,
                        detail: self.season.front.level(),
                    });
                    self.spawn_floating_text(
                        hx,
                        (hy - 1.0).max(0.0),
                        "ATTUNE READY [J]".to_string(),
                        crate::color::Color::Cyan,
                    );
                }
            }
        }

        // Ambient ecology: the sky bends systems already in play.
        match self.season.front {
            Front::Bloom | Front::Rain => {
                // Wet earth: forage hurries, prey refresh.
                if self.forage.spawn_cooldown > 24 {
                    self.forage.spawn_cooldown = 24;
                }
                for prey in &mut self.hunt.prey {
                    prey.stamina = (prey.stamina + 0.3).min(100.0);
                }
            }
            Front::Heatwave => {
                // Turf is shade; open board bakes stamina away.
                if self.territory.owner_at(head) != super::TURF_PLAYER {
                    self.momentum.stamina =
                        (self.momentum.stamina - 0.06).max(0.0);
                }
            }
            Front::Gale => {
                // Ride the wind or fight it — settled by the
                // Wind Engine's local vector at the head
                // (see wind.rs), which replaced this flat
                // uniform tailwind. Nothing else to settle
                // here: the air itself is the mechanic.
            }
            Front::Fog | Front::Storm => {
                // Murk and thunder sharpen the reflex drip.
                let full = self.reflex.fill(0.045);
                self.reflex_note_fill(full);
            }
            Front::Snowfall | Front::Frost => {
                // Ink freezes in place; prey wade through snow.
                for ttl in &mut self.territory.ttl {
                    if *ttl > 0 {
                        *ttl = ttl.saturating_add(1).min(1600);
                    }
                }
                if self.season.ticks_total.is_multiple_of(3) {
                    for prey in &mut self.hunt.prey {
                        prey.move_cooldown =
                            prey.move_cooldown.saturating_add(1);
                    }
                }
            }
            Front::LeafFall => {
                // Leaves cover the ink and preserve it.
                if self.season.ticks_total.is_multiple_of(2) {
                    for (owner, ttl) in self
                        .territory
                        .owners
                        .iter()
                        .zip(self.territory.ttl.iter_mut())
                    {
                        if *owner == super::TURF_PLAYER && *ttl > 0 {
                            *ttl = ttl.saturating_add(1).min(1600);
                        }
                    }
                }
            }
            Front::Clear => {}
        }

        // Storm lightning: visual strikes on a private cadence,
        // never damage — the danger is forecast, not random.
        if self.season.front == Front::Storm
            && self.season.ticks_total.is_multiple_of(45)
        {
            let strike = Point {
                x: 1 + u16::try_from(
                    super::splitmix64(
                        u64::from(self.season.ticks_total)
                            ^ u64::from(self.width),
                    ) % u64::from(self.width.saturating_sub(2).max(1)),
                )
                .unwrap_or(1),
                y: 1 + u16::try_from(
                    super::splitmix64(
                        u64::from(self.season.ticks_total) ^ 0x11CE,
                    ) % u64::from(self.height.saturating_sub(2).max(1)),
                )
                .unwrap_or(1),
            };
            self.spawn_particles(
                f32::from(strike.x),
                f32::from(strike.y),
                10,
                crate::color::Color::White,
                '\u{26a1}',
            );
        }
    }

    /// Attune to the current sky (`J`): spend banked exposure
    /// to turn weather into a verb. Refusals explain themselves
    /// on screen, in narration, and in sound, like coilcraft.
    #[expect(
        clippy::too_many_lines,
        reason = "one verb, ten skies: each effect is a small arm"
    )]
    pub fn attune_season(&mut self) -> bool {
        if !SeasonEngine::mode_supported(self.mode) || self.academy.is_active()
        {
            return false;
        }
        let head = self.snake.head();
        let (hx, hy) = (f32::from(head.x), f32::from(head.y));
        let attunement = match self.season.attune() {
            Ok(attunement) => attunement,
            Err(refusal) => {
                self.emit_audio(AudioEvent::Season {
                    moment: 3,
                    detail: 0,
                });
                self.spawn_floating_text(
                    hx,
                    (hy - 1.0).max(0.0),
                    refusal.line().to_uppercase(),
                    crate::color::Color::Red,
                );
                self.narrate(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Season,
                    refusal.line().to_string(),
                );
                return false;
            }
        };

        let mut points: u32;
        let mut coins = 0u32;
        let label = match attunement.front {
            Front::Clear => match attunement.season {
                Season::Spring => {
                    self.forage.spawn_cooldown = 0;
                    if let Some(event) = self.momentum.refuel(20.0) {
                        self.handle_momentum_events(vec![event]);
                    }
                    points = 15;
                    "SPRING ANSWERS".to_string()
                }
                Season::Summer => {
                    points = self.territory.coverage_percent().min(60);
                    "SUMMER ANSWERS".to_string()
                }
                Season::Autumn => {
                    coins = 12;
                    points = 15;
                    "AUTUMN ANSWERS".to_string()
                }
                Season::Winter => {
                    for prey in &mut self.hunt.prey {
                        prey.move_cooldown =
                            prey.move_cooldown.saturating_add(40);
                    }
                    points = 15;
                    "WINTER ANSWERS".to_string()
                }
            },
            Front::Bloom => {
                self.forage.spawn_cooldown = 0;
                if let Some(event) = self.momentum.refuel(20.0) {
                    self.handle_momentum_events(vec![event]);
                }
                points = 15;
                "BLOOM BURST".to_string()
            }
            Front::Rain => {
                let washed: Vec<Point> = self
                    .mines
                    .iter()
                    .copied()
                    .filter(|mine| {
                        mine.x.abs_diff(head.x) + mine.y.abs_diff(head.y)
                            <= 5
                    })
                    .collect();
                points = u32::try_from(washed.len()).unwrap_or(0) * 5;
                points = points.min(40);
                for mine in washed {
                    self.mines.remove(&mine);
                }
                if let Some(event) = self.momentum.refuel(25.0) {
                    self.handle_momentum_events(vec![event]);
                }
                "RAIN WASH".to_string()
            }
            Front::Storm => {
                let shattered: Vec<Point> = self
                    .obstacles
                    .iter()
                    .chain(self.mines.iter())
                    .copied()
                    .filter(|cell| {
                        cell.x.abs_diff(head.x) + cell.y.abs_diff(head.y)
                            <= 3
                    })
                    .collect();
                points = (u32::try_from(shattered.len()).unwrap_or(0) * 8)
                    .min(64);
                for cell in shattered {
                    self.obstacles.remove(&cell);
                    self.mines.remove(&cell);
                }
                "LIGHTNING CALLED".to_string()
            }
            Front::Heatwave => {
                points = self.territory.coverage_percent().min(60);
                "SUNFLARE".to_string()
            }
            Front::Gale => {
                if let Some(event) = self.momentum.refuel(45.0) {
                    self.handle_momentum_events(vec![event]);
                }
                let full = self.reflex.fill(20.0);
                self.reflex_note_fill(full);
                let (chain, _) = self.director.combo.register_eat();
                self.combo = chain;
                points = 10;
                "TAILWIND".to_string()
            }
            Front::Fog => {
                let full = self.reflex.fill(35.0);
                self.reflex_note_fill(full);
                points = 20;
                "CLARITY".to_string()
            }
            Front::LeafFall => {
                coins = 12;
                points = 15;
                "HARVEST".to_string()
            }
            Front::Snowfall | Front::Frost => {
                for prey in &mut self.hunt.prey {
                    prey.move_cooldown =
                        prey.move_cooldown.saturating_add(40);
                }
                for (owner, ttl) in self
                    .territory
                    .owners
                    .iter()
                    .zip(self.territory.ttl.iter_mut())
                {
                    if *owner == super::TURF_PLAYER && *ttl > 0 {
                        *ttl = ttl.saturating_add(200).min(1600);
                    }
                }
                points = 15;
                "DEEP FREEZE".to_string()
            }
        };

        if points > 0 {
            self.score = self.score.saturating_add(points);
            self.director.award(super::ScoreSource::Bonus, points);
            self.season.points_total =
                self.season.points_total.saturating_add(points);
        }
        if coins > 0 {
            self.stats.coins = self.stats.coins.saturating_add(coins);
            self.season.coins_total =
                self.season.coins_total.saturating_add(coins);
        }
        self.emit_audio(AudioEvent::Season {
            moment: 2,
            detail: attunement.front.level(),
        });
        self.spawn_floating_text(
            hx,
            hy,
            if points > 0 {
                format!("{label} +{points}")
            } else {
                label
            },
            crate::color::Color::Cyan,
        );
        self.spawn_particles(
            hx,
            hy,
            18,
            crate::color::Color::Cyan,
            attunement.front.glyph(),
        );
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Season,
            format!(
                "Attuned to the {}: {}",
                attunement.front.name().to_lowercase(),
                attunement.front.attune_line()
            ),
        );
        true
    }
}
