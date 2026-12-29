//! Aurora Engine: the night finally has a sky.
//!
//! Playtest evidence (2026-12-29, headless
//! autopilot runs, seeds 1-2): seed 1 ended at
//! tick 167 (score 623) and seed 2 at tick 525
//! (score 2115), and neither run ever saw the
//! night do anything. The Shadow Engine cycles
//! Dawn -> Day -> Dusk -> Night over 2,400
//! ticks, but night was only a dimmer palette
//! and a moon: the sky itself never changed,
//! never paid, and never asked the snake to be
//! anywhere. Fireflies lit the grass, crickets
//! sang, the owl hunted — and overhead there
//! was nothing. "aurora" appeared in zero
//! source files.
//!
//! The Aurora Engine gives the night a curtain:
//!
//! * **A geomagnetic forecast from tick zero.**
//!   A deterministic Kp index (0..=9) rides a
//!   slow solar-wind wave seeded by the run,
//!   with substorm spikes when the wind gusts.
//!   The HUD always shows Kp and whether the
//!   coming night can dance, so even a short
//!   daytime run is playing toward a sky.
//! * **Visibility is earned by the weather.**
//!   Night is necessary, dusk only stirs;
//!   winter nights run strong and summer
//!   nights barely glow; clear and frost
//!   fronts open the sky while rain, storm,
//!   fog, and snowfall veil it. Flame is light
//!   pollution and blanks its own cell, high
//!   ground reads the curtain a step brighter,
//!   and still water reflects it a step
//!   brighter still — the pond doubles the sky.
//! * **Curtains, rays, and colour.** One to
//!   four arcs undulate across the board, their
//!   lower edges green, bodies teal, upper
//!   fringes violet, and substorm peaks rose.
//!   Ray striations drift through the arcs, so
//!   the bright cells move even when the snake
//!   does not. Intensity is 0..=9 per cell.
//! * **The verbs are charge, witness, cross.**
//!   Standing under bright curtain charges
//!   starlight; a full charge discharges for
//!   points and stamina. Quiet, unsprinted
//!   ticks under a bright arc are witnessed
//!   and pay. Crossing a whole arc — in one
//!   dark side, out the other — pays by span
//!   and peak. Touching a rose corona cell
//!   (intensity 9) pays once per display.
//! * **The meadow reacts.** A substorm hushes
//!   the night: fireflies and crickets fall
//!   quiet under the flare (the hush is timed
//!   and narrated), and charge gathers twice
//!   as fast while the sky is loud.
//!
//! Deterministic arithmetic over the other
//! engines' fields: the same seed always dances
//! the same sky, in terminal, web, screenshot,
//! and replay. No RNG stream is consumed.

use serde::{Deserialize, Serialize};

use super::{Front, Game, GameState, ScoreSource, Season, SunPhase};
use crate::audio::AudioEvent;
use crate::snake::Point;

/// Brightest curtain a cell can carry.
pub const AURORA_INTENSITY_MAX: u8 = 9;
/// Head intensity that starts charging starlight.
pub const AURORA_CHARGE_MIN: u8 = 4;
/// Head intensity that counts as witnessing.
pub const AURORA_WITNESS_MIN: u8 = 5;
/// Quiet ticks one witnessing takes.
pub const AURORA_WITNESS_TICKS: u32 = 45;
/// Points one witnessing pays.
pub const AURORA_WITNESS_POINTS: u32 = 8;
/// Ticks until witnessing can be kept again.
pub const AURORA_WITNESS_COOLDOWN: u32 = 300;
/// Starlight a full charge holds.
pub const AURORA_CHARGE_MAX: u32 = 100;
/// Points a discharge pays.
pub const AURORA_DISCHARGE_POINTS: u32 = 15;
/// Stamina a discharge restores.
pub const AURORA_DISCHARGE_STAMINA: f32 = 12.0;
/// Bright cells a clean arc crossing must span.
pub const AURORA_CROSSING_MIN: u32 = 6;
/// Points touching a corona cell pays.
pub const AURORA_CORONA_POINTS: u32 = 6;
/// Lit cells that count as the curtain arriving.
pub const AURORA_FIRST_LIGHT_CELLS: u32 = 24;
/// Kp at or above which the night substorms.
pub const AURORA_SUBSTORM_KP: u8 = 7;
/// Ticks the meadow stays hushed after a substorm.
pub const AURORA_HUSH_TICKS: u32 = 120;
/// Solar-wind wave period, in ticks.
pub const AURORA_KP_PERIOD: u64 = 1_800;
/// Substorm spike window within its own cycle.
pub const AURORA_SUBSTORM_PERIOD: u64 = 1_500;
pub const AURORA_SUBSTORM_WINDOW: u64 = 110;

/// The sky's reading of itself right now.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AuroraState {
    /// Daytime: the curtain is not there.
    #[default]
    Dormant,
    /// Night, but weather or season veils it.
    Veiled,
    /// Dusk, or a weak night: a faint stirring.
    Stirring,
    /// A proper dancing curtain.
    Dancing,
    /// Kp storm: the sky flares rose.
    Substorm,
}

impl AuroraState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dormant => "dormant",
            Self::Veiled => "veiled",
            Self::Stirring => "stirring",
            Self::Dancing => "dancing",
            Self::Substorm => "substorm",
        }
    }
}

/// Curtain colour at a cell, low edge to fringe.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum AuroraHue {
    #[default]
    Green,
    Teal,
    Violet,
    Rose,
}

impl AuroraHue {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Violet => "violet",
            Self::Rose => "rose",
        }
    }

    /// Base colour of the hue at full strength.
    #[must_use]
    pub const fn rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Green => (90, 235, 140),
            Self::Teal => (70, 220, 205),
            Self::Violet => (165, 120, 245),
            Self::Rose => (245, 130, 175),
        }
    }
}

/// The landscape fields one aurora tick reads.
/// All slices are row-major board cells; short
/// slices read as their neutral value.
#[derive(Clone, Copy, Debug, Default)]
pub struct AuroraFields<'a> {
    /// Sunlight per cell, 0..=255.
    pub sun: &'a [u8],
    /// Flame per cell from the Fire Engine.
    pub flame: &'a [u8],
    /// Terrain level per cell.
    pub level: &'a [u8],
    /// Water depth per cell (0 = dry land).
    pub depth: &'a [u8],
}

impl AuroraFields<'_> {
    fn at(&self, idx: usize) -> (u8, u8, u8, u8) {
        (
            self.sun.get(idx).copied().unwrap_or(64),
            self.flame.get(idx).copied().unwrap_or(0),
            self.level.get(idx).copied().unwrap_or(5),
            self.depth.get(idx).copied().unwrap_or(0),
        )
    }
}

/// Geomagnetic Kp index (0..=9) for a seed at a
/// tick: a slow triangle solar-wind wave plus a
/// deterministic substorm spike window. Pure, so
/// the forecast, tests, and staged playtests all
/// read the same sky.
#[must_use]
pub fn aurora_kp(seed: u64, tick: u64) -> u8 {
    let phase = tick.wrapping_add(seed.wrapping_mul(2_654_435_761) >> 16)
        % AURORA_KP_PERIOD;
    let half = AURORA_KP_PERIOD / 2;
    let tri = if phase < half {
        phase
    } else {
        AURORA_KP_PERIOD - phase
    };
    // Triangle 0..=half -> wave 1..=7.
    let wave = 1 + tri * 6 / half.max(1);
    let spike_phase = tick
        .wrapping_add(seed.wrapping_mul(40_503) >> 8)
        % AURORA_SUBSTORM_PERIOD;
    let spike = if spike_phase < AURORA_SUBSTORM_WINDOW {
        3
    } else {
        0
    };
    u8::try_from((wave + spike).min(9)).unwrap_or(9)
}

/// How visible the curtain can be (0..=9) given
/// phase, season, front, and Kp. Night is
/// necessary, dusk only stirs, winter helps,
/// summer hinders, and wet fronts veil.
#[must_use]
pub fn aurora_visibility(
    phase: SunPhase,
    season: Season,
    front: Front,
    intensity: u8,
    kp: u8,
) -> u8 {
    let base: i32 = match phase {
        SunPhase::Day => return 0,
        SunPhase::Dawn => 1,
        SunPhase::Dusk => 3,
        SunPhase::Night => 9,
    };
    let season_delta = match season {
        Season::Winter => 2,
        Season::Autumn => 1,
        Season::Spring => 0,
        Season::Summer => -3,
    };
    let front_delta = match front {
        Front::Clear | Front::Frost | Front::Bloom => 0,
        Front::LeafFall | Front::Heatwave => -1,
        Front::Gale => -2,
        Front::Snowfall => -4,
        Front::Fog => -5,
        Front::Rain => -6,
        Front::Storm => -7,
    };
    let wet = matches!(
        front,
        Front::Rain | Front::Storm | Front::Fog | Front::Snowfall
    );
    let front_cost = front_delta
        - if wet {
            i32::from(intensity.saturating_sub(1))
        } else {
            0
        };
    // Kp gates the ceiling: a quiet magnetosphere
    // never dances however dark the night.
    let kp_ceiling = 2 + i32::from(kp);
    u8::try_from(
        (base + season_delta + front_cost)
            .min(kp_ceiling)
            .clamp(0, 9),
    )
    .unwrap_or(0)
}

/// Starlight gathered in one tick under a head
/// intensity; substorms double the gather.
#[must_use]
pub const fn aurora_charge_rate(
    head_intensity: u8,
    substorm: bool,
) -> u32 {
    if head_intensity < AURORA_CHARGE_MIN {
        return 0;
    }
    let base = match head_intensity {
        4 | 5 => 1,
        6 | 7 => 2,
        _ => 3,
    };
    if substorm { base * 2 } else { base }
}

/// Points for crossing a whole arc: span, plus
/// the brightest curtain trusted, capped so one
/// long dance cannot outpay a level.
#[must_use]
pub const fn aurora_crossing_points(
    cells: u32,
    peak_intensity: u8,
) -> u32 {
    let points = cells / 2 + peak_intensity as u32;
    if points > 40 { 40 } else { points }
}

/// Sine table, -8..=8, one full turn in 32 steps.
/// Integer undulation keeps the curtain identical
/// in every renderer and replay.
const SINE32: [i32; 32] = [
    0, 2, 3, 5, 6, 7, 7, 8, 8, 8, 7, 7, 6, 5, 3, 2, 0, -2, -3, -5, -6,
    -7, -7, -8, -8, -8, -7, -7, -6, -5, -3, -2,
];

/// Something the aurora engine wants announced or
/// applied to a neighbouring subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuroraEvent {
    /// The curtain arrived over the board.
    FirstLight { cells: u32, kp: u8 },
    /// Kp stormed; the sky flares and hushes.
    Substorm { kp: u8 },
    /// Quiet witnessing under a bright arc paid.
    Witness { points: u32, total: u32 },
    /// A whole arc crossed, dark to dark.
    Crossing {
        points: u32,
        cells: u32,
        total: u32,
    },
    /// A full starlight charge discharged.
    Discharge { points: u32, total: u32 },
    /// A rose corona cell touched.
    Corona { points: u32 },
    /// Weather veiled a dancing curtain.
    Veiled { peak: u32 },
    /// Dawn took the curtain back.
    Faded { peak: u32 },
}

/// The sky's memory of one run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "view plus display latches, like neighbouring engines"
)]
#[serde(default)]
pub struct AuroraEngine {
    /// Curtain marks visible (`?` toggles).
    /// Survives reset.
    pub view: bool,
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    /// Curtain intensity 0..=9 per cell.
    pub intensity: Vec<u8>,
    /// Curtain hue per cell (meaningful where
    /// intensity > 0).
    pub hue: Vec<AuroraHue>,
    /// Whether the fields are sized for this board.
    pub generated: bool,
    /// Head cell as of the last tick.
    pub head: Point,
    /// The sky's state as of the last tick.
    pub state: AuroraState,
    /// Geomagnetic Kp as of the last tick.
    pub kp: u8,
    /// Visibility ceiling as of the last tick.
    pub visibility: u8,
    /// Lit / bright / corona / reflected cells as
    /// of the last tick.
    pub lit_cells: u32,
    pub bright_cells: u32,
    pub corona_cells: u32,
    pub reflected_cells: u32,
    /// Mean intensity over lit cells, in tenths.
    pub mean_tenths: u32,
    /// Curtain over the head as of the last tick.
    pub head_intensity: u8,
    pub head_hue: AuroraHue,
    /// Starlight charge 0..=`AURORA_CHARGE_MAX`.
    pub charge: u32,
    /// Quiet ticks kept under a bright arc.
    pub witness_ticks: u32,
    /// Bright cells spanned by the current arc
    /// crossing, and its peak.
    pub crossing_cells: u32,
    pub crossing_peak: u8,
    /// Ticks the meadow stays hushed.
    pub hush_ticks: u32,
    // Run ledger.
    pub ticks: u64,
    pub displays: u32,
    pub substorms: u32,
    pub veils: u32,
    pub fades: u32,
    pub witnesses: u32,
    pub witness_points: u32,
    pub crossings: u32,
    pub crossing_points: u32,
    pub discharges: u32,
    pub discharge_points: u32,
    pub coronas: u32,
    pub corona_points: u32,
    pub peak_lit_cells: u32,
    pub peak_kp: u8,
    pub lit_ticks: u64,
    pub toggles: u32,
    prev_head: Option<Point>,
    lit_latched: bool,
    substorm_latched: bool,
    corona_latched: bool,
    witness_cooldown: u32,
}

impl Default for AuroraEngine {
    fn default() -> Self {
        Self {
            view: true,
            seed: 0,
            width: 0,
            height: 0,
            intensity: Vec::new(),
            hue: Vec::new(),
            generated: false,
            head: Point::default(),
            state: AuroraState::Dormant,
            kp: 0,
            visibility: 0,
            lit_cells: 0,
            bright_cells: 0,
            corona_cells: 0,
            reflected_cells: 0,
            mean_tenths: 0,
            head_intensity: 0,
            head_hue: AuroraHue::Green,
            charge: 0,
            witness_ticks: 0,
            crossing_cells: 0,
            crossing_peak: 0,
            hush_ticks: 0,
            ticks: 0,
            displays: 0,
            substorms: 0,
            veils: 0,
            fades: 0,
            witnesses: 0,
            witness_points: 0,
            crossings: 0,
            crossing_points: 0,
            discharges: 0,
            discharge_points: 0,
            coronas: 0,
            corona_points: 0,
            peak_lit_cells: 0,
            peak_kp: 0,
            lit_ticks: 0,
            toggles: 0,
            prev_head: None,
            lit_latched: false,
            substorm_latched: false,
            corona_latched: false,
            witness_cooldown: 0,
        }
    }
}

impl AuroraEngine {
    /// Modes where the floor is a shared arena
    /// (same set as the other landscape engines).
    #[must_use]
    pub const fn mode_supported(mode: super::GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Fresh run: clean ledger, overlay kept,
    /// fields re-sized on the next tick.
    pub fn reset(&mut self, seed: u64, width: u16, height: u16) {
        let view = self.view;
        *self = Self::default();
        self.view = view;
        self.seed = seed;
        self.width = width;
        self.height = height;
        self.kp = aurora_kp(seed, 0);
    }

    pub const fn toggle_view(&mut self) -> bool {
        self.view = !self.view;
        self.toggles = self.toggles.saturating_add(1);
        self.view
    }

    fn cells(&self) -> usize {
        usize::from(self.width) * usize::from(self.height)
    }

    fn index(&self, point: Point) -> Option<usize> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }
        Some(
            usize::from(point.y) * usize::from(self.width)
                + usize::from(point.x),
        )
    }

    /// Size the fields if the board changed.
    pub fn ensure(&mut self, seed: u64, width: u16, height: u16) {
        if self.seed == seed
            && self.width == width
            && self.height == height
            && self.intensity.len() == self.cells()
            && !self.intensity.is_empty()
        {
            return;
        }
        let view = self.view;
        let ticks = self.ticks;
        *self = Self::default();
        self.view = view;
        self.ticks = ticks;
        self.seed = seed;
        self.width = width;
        self.height = height;
        let cells = self.cells();
        self.intensity = vec![0; cells];
        self.hue = vec![AuroraHue::Green; cells];
        self.generated = true;
        self.kp = aurora_kp(seed, ticks);
    }

    /// Whether the fields are sized yet (renderers
    /// skip the marks until the first reset/tick).
    #[must_use]
    pub const fn is_generated(&self) -> bool {
        !self.intensity.is_empty() && self.width > 0
    }

    #[must_use]
    pub fn intensity_at(&self, point: Point) -> u8 {
        self.index(point)
            .and_then(|idx| self.intensity.get(idx).copied())
            .unwrap_or(0)
    }

    #[must_use]
    pub fn hue_at(&self, point: Point) -> AuroraHue {
        self.index(point)
            .and_then(|idx| self.hue.get(idx).copied())
            .unwrap_or_default()
    }

    /// Stage curtain directly (tests, staged
    /// playtests, screenshot).
    pub fn set_curtain(
        &mut self,
        point: Point,
        intensity: u8,
        hue: AuroraHue,
    ) {
        if let Some(idx) = self.index(point) {
            if let Some(cell) = self.intensity.get_mut(idx) {
                *cell = intensity.min(AURORA_INTENSITY_MAX);
            }
            if let Some(cell) = self.hue.get_mut(idx) {
                *cell = hue;
            }
        }
    }

    /// Lit cells as a permille of the board.
    #[must_use]
    pub const fn coverage_permille(&self) -> u32 {
        let cells = self.width as u32 * self.height as u32;
        if cells == 0 {
            return 0;
        }
        self.lit_cells * 1_000 / cells
    }

    /// Whether the sky is dancing right now.
    #[must_use]
    pub const fn is_dancing(&self) -> bool {
        matches!(
            self.state,
            AuroraState::Dancing | AuroraState::Substorm
        )
    }

    /// One tick of the sky: forecast Kp, gate by
    /// phase/season/front, paint the arcs, and
    /// advance charge / witness / crossing.
    #[expect(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "one tick: forecast, curtain, verbs; board indices fit i32"
    )]
    pub fn on_tick(
        &mut self,
        head: Point,
        sprinting: bool,
        phase: SunPhase,
        season: Season,
        front: Front,
        front_intensity: u8,
        fields: AuroraFields<'_>,
    ) -> Vec<AuroraEvent> {
        let mut events = Vec::new();
        let cells = self.cells();
        if self.intensity.len() != cells {
            self.intensity = vec![0; cells];
            self.hue = vec![AuroraHue::Green; cells];
        }
        self.generated = true;
        self.ticks = self.ticks.saturating_add(1);
        self.head = head;
        self.witness_cooldown =
            self.witness_cooldown.saturating_sub(1);
        self.hush_ticks = self.hush_ticks.saturating_sub(1);
        let width = i32::from(self.width).max(1);
        let height = i32::from(self.height).max(1);

        self.kp = aurora_kp(self.seed, self.ticks);
        self.peak_kp = self.peak_kp.max(self.kp);
        self.visibility = aurora_visibility(
            phase,
            season,
            front,
            front_intensity,
            self.kp,
        );
        let substorm = self.kp >= AURORA_SUBSTORM_KP
            && self.visibility >= 5;
        if substorm && !self.substorm_latched {
            self.substorm_latched = true;
            self.substorms = self.substorms.saturating_add(1);
            self.hush_ticks = AURORA_HUSH_TICKS;
            events.push(AuroraEvent::Substorm { kp: self.kp });
        } else if !substorm {
            self.substorm_latched = false;
        }

        // Paint the arcs. Arc count grows with Kp;
        // each arc's centre row undulates with x
        // and time, rays striate along x, and the
        // hue climbs from the lower edge upward.
        let arcs = 1 + i32::from(self.kp) / 4;
        let mut lit = 0u32;
        let mut bright = 0u32;
        let mut corona = 0u32;
        let mut reflected = 0u32;
        let mut sum = 0u64;
        for idx in 0..cells {
            let x = (idx as i32) % width;
            let y = (idx as i32) / width;
            let (sun, flame, level, depth) = fields.at(idx);
            let mut best: i32 = 0;
            let mut best_hue = AuroraHue::Green;
            if self.visibility > 0 && flame == 0 {
                for arc in 0..arcs {
                    let base_row = height * (1 + arc * 3) / 10;
                    let wave_idx = usize::try_from(
                        (x * 2
                            + i32::try_from(self.ticks / 6 % 32)
                                .unwrap_or(0)
                            + arc * 9)
                            .rem_euclid(32),
                    )
                    .unwrap_or(0);
                    let centre =
                        base_row + SINE32[wave_idx] / 8;
                    let dist = y - centre;
                    // Lower edge sharp, upper fringe
                    // diffuse: falloff is asymmetric.
                    let falloff = if dist >= 0 {
                        dist * 5
                    } else {
                        -dist * 4
                    };
                    let ray = i32::from(
                        (x + i32::try_from(self.ticks / 4 % 7)
                            .unwrap_or(0)
                            + arc)
                            .rem_euclid(7)
                            < 2,
                    );
                    let value = i32::from(self.visibility)
                        - 1
                        - falloff
                        + ray;
                    if value > best {
                        best = value;
                        best_hue = if value >= 9 {
                            AuroraHue::Rose
                        } else if dist < -2 {
                            AuroraHue::Violet
                        } else if dist < 0 {
                            AuroraHue::Teal
                        } else {
                            AuroraHue::Green
                        };
                    }
                }
                // Local modifiers: bright ground
                // washes the sky out, high ground and
                // still water read it brighter.
                if sun > 170 {
                    best -= 2;
                }
                if level >= 8 && best > 0 {
                    best += 1;
                }
                if depth > 0 && best >= 3 {
                    best += 1;
                    reflected += 1;
                }
            }
            let value = u8::try_from(best.clamp(0, 9)).unwrap_or(0);
            self.intensity[idx] = value;
            self.hue[idx] = best_hue;
            if value > 0 {
                lit += 1;
                sum += u64::from(value);
                if value >= AURORA_WITNESS_MIN {
                    bright += 1;
                }
                if value >= AURORA_INTENSITY_MAX {
                    corona += 1;
                }
            }
        }
        self.lit_cells = lit;
        self.bright_cells = bright;
        self.corona_cells = corona;
        self.reflected_cells = reflected;
        self.mean_tenths = if lit == 0 {
            0
        } else {
            u32::try_from(sum * 10 / u64::from(lit)).unwrap_or(0)
        };
        self.peak_lit_cells = self.peak_lit_cells.max(lit);
        if lit > 0 {
            self.lit_ticks = self.lit_ticks.saturating_add(1);
        }
        self.head_intensity = self.intensity_at(head);
        self.head_hue = self.hue_at(head);

        self.state = if phase == SunPhase::Day {
            AuroraState::Dormant
        } else if substorm {
            AuroraState::Substorm
        } else if self.visibility >= 5 {
            AuroraState::Dancing
        } else if self.visibility >= 2 {
            AuroraState::Stirring
        } else {
            AuroraState::Veiled
        };

        // Display lifecycle latches.
        if lit >= AURORA_FIRST_LIGHT_CELLS && !self.lit_latched {
            self.lit_latched = true;
            self.displays = self.displays.saturating_add(1);
            events.push(AuroraEvent::FirstLight {
                cells: lit,
                kp: self.kp,
            });
        } else if lit == 0 && self.lit_latched {
            self.lit_latched = false;
            self.corona_latched = false;
            if phase == SunPhase::Night {
                self.veils = self.veils.saturating_add(1);
                events.push(AuroraEvent::Veiled {
                    peak: self.peak_lit_cells,
                });
            } else {
                self.fades = self.fades.saturating_add(1);
                events.push(AuroraEvent::Faded {
                    peak: self.peak_lit_cells,
                });
            }
        }

        // Charge: gather under bright curtain,
        // discharge at full, bleed slowly in the
        // dark so a half charge is worth keeping.
        let rate = aurora_charge_rate(self.head_intensity, substorm);
        if rate > 0 {
            self.charge = self.charge.saturating_add(rate);
            if self.charge >= AURORA_CHARGE_MAX {
                self.charge -= AURORA_CHARGE_MAX;
                self.discharges =
                    self.discharges.saturating_add(1);
                self.discharge_points = self
                    .discharge_points
                    .saturating_add(AURORA_DISCHARGE_POINTS);
                events.push(AuroraEvent::Discharge {
                    points: AURORA_DISCHARGE_POINTS,
                    total: self.discharges,
                });
            }
        } else if self.ticks.is_multiple_of(10) {
            self.charge = self.charge.saturating_sub(1);
        }

        // Witness: quiet, unsprinted ticks under a
        // bright arc.
        if !sprinting
            && self.head_intensity >= AURORA_WITNESS_MIN
            && self.witness_cooldown == 0
        {
            self.witness_ticks =
                self.witness_ticks.saturating_add(1);
            if self.witness_ticks >= AURORA_WITNESS_TICKS {
                self.witness_ticks = 0;
                self.witness_cooldown = AURORA_WITNESS_COOLDOWN;
                self.witnesses = self.witnesses.saturating_add(1);
                self.witness_points = self
                    .witness_points
                    .saturating_add(AURORA_WITNESS_POINTS);
                events.push(AuroraEvent::Witness {
                    points: AURORA_WITNESS_POINTS,
                    total: self.witnesses,
                });
            }
        } else if sprinting
            || self.head_intensity < AURORA_WITNESS_MIN
        {
            self.witness_ticks = 0;
        }

        // Crossing: bright streak under the head,
        // paid when the head leaves the arc after
        // spanning enough of it.
        let moved = self.prev_head != Some(head);
        if self.head_intensity >= AURORA_CHARGE_MIN {
            if moved {
                self.crossing_cells =
                    self.crossing_cells.saturating_add(1);
            }
            self.crossing_peak =
                self.crossing_peak.max(self.head_intensity);
        } else {
            if self.crossing_cells >= AURORA_CROSSING_MIN {
                let points = aurora_crossing_points(
                    self.crossing_cells,
                    self.crossing_peak,
                );
                self.crossings = self.crossings.saturating_add(1);
                self.crossing_points =
                    self.crossing_points.saturating_add(points);
                events.push(AuroraEvent::Crossing {
                    points,
                    cells: self.crossing_cells,
                    total: self.crossings,
                });
            }
            self.crossing_cells = 0;
            self.crossing_peak = 0;
        }

        // Corona: rose cell touched, once per
        // display.
        if self.head_intensity >= AURORA_INTENSITY_MAX
            && !self.corona_latched
        {
            self.corona_latched = true;
            self.coronas = self.coronas.saturating_add(1);
            self.corona_points = self
                .corona_points
                .saturating_add(AURORA_CORONA_POINTS);
            events.push(AuroraEvent::Corona {
                points: AURORA_CORONA_POINTS,
            });
        }

        self.prev_head = Some(head);
        events
    }

    /// Curtain glyph at a cell: density by
    /// intensity, a star where the corona peaks.
    #[must_use]
    pub fn glyph_at(&self, point: Point) -> Option<char> {
        match self.intensity_at(point) {
            0 => None,
            1..=2 => Some('·'),
            3..=4 => Some('ˑ'),
            5..=6 => Some('≋'),
            7..=8 => Some('≈'),
            _ => Some('✦'),
        }
    }

    /// Whether the mark must read through flora
    /// and water glyphs (bright curtain does).
    #[must_use]
    pub fn strong_at(&self, point: Point) -> bool {
        self.intensity_at(point) >= 6
    }

    /// Glyph colour at a cell: the hue scaled by
    /// intensity so faint curtain whispers.
    #[must_use]
    pub fn color_at(&self, point: Point) -> Option<(u8, u8, u8)> {
        let intensity = self.intensity_at(point);
        if intensity == 0 {
            return None;
        }
        let (r, g, b) = self.hue_at(point).rgb();
        let scale = |c: u8| -> u8 {
            let v = u32::from(c)
                * (3 + u32::from(intensity))
                / 12;
            u8::try_from(v.min(255)).unwrap_or(255)
        };
        Some((scale(r), scale(g), scale(b)))
    }

    /// Web/screenshot wash: curtain light laid
    /// over the board, opacity by intensity.
    /// Same model both renderers.
    #[must_use]
    pub fn wash_at(
        &self,
        point: Point,
    ) -> Option<((u8, u8, u8), f32)> {
        let intensity = self.intensity_at(point);
        if intensity == 0 {
            return None;
        }
        let color = self.hue_at(point).rgb();
        let alpha = f32::from(intensity).mul_add(0.035, 0.05);
        Some((color, alpha.min(0.42)))
    }

    /// Always-visible HUD segment while supported:
    /// forecast first, so daytime runs can plan.
    #[must_use]
    pub fn hud_label(&self) -> String {
        format!(
            "🌌 {} · Kp {} vis {} · lit {} ({}‰) bright {} corona {} reflected {} · head {} {} · charge {}/{} · witness {}/{} · arc {} · hush {} · displays {} substorms {} crossings {} discharges {} [?]",
            self.state.name(),
            self.kp,
            self.visibility,
            self.lit_cells,
            self.coverage_permille(),
            self.bright_cells,
            self.corona_cells,
            self.reflected_cells,
            self.head_intensity,
            self.head_hue.name(),
            self.charge,
            AURORA_CHARGE_MAX,
            self.witness_ticks,
            AURORA_WITNESS_TICKS,
            self.crossing_cells,
            self.hush_ticks,
            self.displays,
            self.substorms,
            self.crossings,
            self.discharges,
        )
    }

    /// Run rank from the ledger.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.coronas >= 1 && self.discharges >= 1 {
            "Corona Keeper"
        } else if self.crossings >= 2 {
            "Arc Walker"
        } else if self.witnesses >= 2 {
            "Night Witness"
        } else if self.displays >= 1 {
            "Sky Watcher"
        } else if self.peak_kp >= AURORA_SUBSTORM_KP {
            "Storm Forecaster"
        } else {
            "Daylight Stranger"
        }
    }

    /// End-of-run summary lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        vec![format!(
            "🌌 Aurora: {} display(s), {} substorm(s), {} veil(s), {} fade(s), {} witnessing(s) +{} pts, {} arc crossing(s) +{} pts, {} discharge(s) +{} pts, {} corona(s) +{} pts, peak {} lit cell(s) at Kp {}, {} lit tick(s) — {}",
            self.displays,
            self.substorms,
            self.veils,
            self.fades,
            self.witnesses,
            self.witness_points,
            self.crossings,
            self.crossing_points,
            self.discharges,
            self.discharge_points,
            self.coronas,
            self.corona_points,
            self.peak_lit_cells,
            self.peak_kp,
            self.lit_ticks,
            self.rank(),
        )]
    }
}

impl Game {
    /// Grow the landscape stack and size the
    /// aurora fields if they are stale.
    pub fn ensure_aurora(&mut self) {
        self.ensure_beaver();
        self.aurora
            .ensure(self.run_seed, self.width, self.height);
    }

    /// Toggle the aurora curtain marks (`?`), with
    /// audio, narration, and chat confirmation
    /// like every view verb.
    pub fn toggle_aurora_view(&mut self) -> bool {
        self.ensure_aurora();
        let view = self.aurora.toggle_view();
        self.emit_audio(AudioEvent::Aurora {
            moment: 3,
            detail: u8::from(view),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Aurora,
            if view {
                format!(
                    "Aurora view on: the sky is {}, Kp {}, visibility {}, {} lit cells; stand under bright curtain to charge starlight, stay quiet to witness, cross whole arcs to be paid",
                    self.aurora.state.name(),
                    self.aurora.kp,
                    self.aurora.visibility,
                    self.aurora.lit_cells,
                )
            } else {
                "Aurora view off".to_string()
            },
        );
        self.chat_log.push_back((
            format!(
                "Aurora: curtain marks {} (? toggles; charge under bright arcs, witness quietly, cross whole arcs).",
                if view { "shown" } else { "hidden" }
            ),
            crate::color::Color::Cyan,
        ));
        view
    }

    /// Aurora tick (see `aurora.rs`): the sky
    /// over the final sun, flame, terrain, and
    /// water of the tick, after the beaver colony
    /// and before the Chronicle distils it.
    #[expect(
        clippy::too_many_lines,
        reason = "one tick: fields in, every event narrated"
    )]
    pub fn update_aurora(&mut self) {
        if self.state != GameState::Playing
            || !AuroraEngine::mode_supported(self.mode)
            || self.academy.is_active()
        {
            return;
        }
        self.ensure_aurora();
        let head = self.snake.head();
        let sprinting = self.is_sprinting;
        let phase = self.shadow.sun().phase;
        let season = self.season.season;
        let front = self.season.front;
        let front_intensity = self.season.intensity;
        let sun = self.shadow.sun_map.clone();
        let flame = self.fire.flame.clone();
        let level = self.terrain.levels.clone();
        let depth = self.water.depth.clone();
        let fields = AuroraFields {
            sun: &sun,
            flame: &flame,
            level: &level,
            depth: &depth,
        };
        let events = self.aurora.on_tick(
            head,
            sprinting,
            phase,
            season,
            front,
            front_intensity,
            fields,
        );
        for event in events {
            match event {
                AuroraEvent::FirstLight { cells, kp } => {
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 0,
                        detail: kp,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌌 AURORA".to_string(),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "The aurora arrived: {cells} lit cells at Kp {kp}; bright curtain charges starlight"
                        ),
                    );
                },
                AuroraEvent::Substorm { kp } => {
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 2,
                        detail: kp,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        "🌌 SUBSTORM".to_string(),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Geomagnetic substorm, Kp {kp}: the sky flares rose, fireflies and crickets hush, and starlight gathers twice as fast"
                        ),
                    );
                },
                AuroraEvent::Witness { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 1,
                        detail: 4,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌌 WITNESSED +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Witnessed the dance in quiet: +{points} points ({total} witnessing(s) this run)"
                        ),
                    );
                },
                AuroraEvent::Crossing {
                    points,
                    cells,
                    total,
                } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 0,
                        detail: u8::try_from(
                            (cells / 2).min(15),
                        )
                        .unwrap_or(15),
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌌 ARC CROSSED +{points}"),
                        crate::color::Color::Cyan,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Crossed a whole arc: {cells} bright cells, +{points} points ({total} crossing(s) this run)"
                        ),
                    );
                },
                AuroraEvent::Discharge { points, total } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.momentum.stamina =
                        (self.momentum.stamina
                            + AURORA_DISCHARGE_STAMINA)
                            .min(super::MAX_STAMINA);
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 2,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌌 DISCHARGE +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Starlight discharged: +{points} points and stamina back ({total} discharge(s) this run)"
                        ),
                    );
                },
                AuroraEvent::Corona { points } => {
                    self.score =
                        self.score.saturating_add(points);
                    self.director
                        .award(ScoreSource::Pickup, points);
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 1,
                        detail: 9,
                    });
                    self.spawn_floating_text(
                        f32::from(head.x),
                        f32::from(head.y.saturating_sub(1)),
                        format!("🌌 CORONA +{points}"),
                        crate::color::Color::Magenta,
                    );
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Touched the rose corona: +{points} points"
                        ),
                    );
                },
                AuroraEvent::Veiled { peak } => {
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 1,
                        detail: 0,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Weather veiled the aurora: {peak} lit cells at the peak"
                        ),
                    );
                },
                AuroraEvent::Faded { peak } => {
                    self.emit_audio(AudioEvent::Aurora {
                        moment: 1,
                        detail: 1,
                    });
                    self.narrate(
                        self.tick_counter,
                        crate::accessibility::AnnouncementKind::Aurora,
                        format!(
                            "Dawn took the aurora back: {peak} lit cells at the peak"
                        ),
                    );
                },
            }
        }
    }
}
