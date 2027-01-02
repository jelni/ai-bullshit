//! Conductor Engine: the music finally hears the whole game.
//!
//! Playtest evidence (2026-12-28, autopilot `SinglePlayer` seeds
//! 1–3, 1,563 ticks): the adaptive music derived its one
//! `intensity` number from snake length, combo, and lives — and
//! nothing else. Mean intensity while Danger Sense read **Doomed**
//! was 0.284, *lower* than while it read Calm (0.306), because
//! dying shortens the snake and the music relaxed. The hats layer
//! (intensity > 0.62) never played once in three runs (peak
//! 0.473): early runs were stuck on pad+bass(+arp), while the
//! subsystems that actually make a run dramatic — danger,
//! momentum tiers, the shadow sun, season fronts, a live hunt,
//! Umbral, a boss — were inaudible. There was also no musical
//! *form*: the same four-chord loop at one energy, forever, with
//! no build, no drop, and no release after a near-death.
//!
//! The Conductor listens to all of it, every tick:
//!
//! * **Signals → target.** Length, combo, danger severity/score,
//!   momentum tier and exhaustion, sprinting, Umbral and sun
//!   phase, weather front, live hunt chase, boss presence, arena
//!   phase, last life, and the Calm dial each contribute to a
//!   target intensity, a harmonic **tension**, and a timbral
//!   **brightness**. The largest contributor is named as the
//!   **cause**, so the HUD can say *why* the music changed.
//! * **Attack/release smoothing.** Intensity chases rises fast
//!   (danger is heard within a few ticks) and falls slowly (the
//!   band does not vanish the tick you escape); tension attacks
//!   faster still and releases slower, so harmony stays tight
//!   until you are genuinely clear.
//! * **Sections, not bands.** A state machine with hysteresis and
//!   minimum dwell conducts Drift → Groove → Build → Climax,
//!   diverts to Dread when danger dominates, drops to Release
//!   after a climax or near-death resolves, and settles into
//!   Nocturne at night or in deep shade. Sections are arrangement
//!   decisions in the sequencer (lead motif, kick, tritone pad,
//!   stripped drop — see `audio/music.rs`), so the form of the
//!   music tracks the form of the run.
//! * **The Calm dial conducts too.** Calm caps the arrangement,
//!   Minimal holds it to a Drift/Nocturne whisper; Full lets the
//!   band play. One governor, every sense.
//!
//! No RNG and no score: the conductor only listens. Seeded runs
//! stay seeded — they just finally *sound* like what happened.

use serde::{Deserialize, Serialize};

use super::{CalmMode, Front, Game, GameState, MomentumTier, SunPhase};
use crate::audio::{Arrangement, AudioEvent, MusicSection};

/// Minimum ticks in a section before a non-urgent change
/// (only Dread entry ignores it: danger does not wait).
pub const SECTION_MIN_DWELL_TICKS: u32 = 45;
/// How long Release holds after a climax/near-death resolves
/// before the band rebuilds.
pub const RELEASE_TICKS: u32 = 110;
/// Intensity attack per tick toward a higher target.
pub const ATTACK_PER_TICK: f32 = 0.09;
/// Intensity release per tick toward a lower target.
pub const RELEASE_PER_TICK: f32 = 0.016;
/// Danger severity (0..=4) at which Dread can take the podium.
pub const DREAD_MIN_SEVERITY: u8 = 3;
/// Smoothed intensity at which Climax can take the podium.
pub const CLIMAX_MIN_INTENSITY: f32 = 0.72;
/// Intensity samples kept for the HUD sparkline.
pub const HISTORY_CAP: usize = 48;

/// Which signal is driving the arrangement right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConductorCause {
    #[default]
    Length,
    Combo,
    Danger,
    Momentum,
    Shadow,
    Season,
    Hunt,
    Boss,
    LastLife,
    CalmDial,
}

impl ConductorCause {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Combo => "combo",
            Self::Danger => "danger",
            Self::Momentum => "momentum",
            Self::Shadow => "shadow",
            Self::Season => "weather",
            Self::Hunt => "the hunt",
            Self::Boss => "the boss",
            Self::LastLife => "last life",
            Self::CalmDial => "calm dial",
        }
    }

    /// Stable code for the audio event detail.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Length => 0,
            Self::Combo => 1,
            Self::Danger => 2,
            Self::Momentum => 3,
            Self::Shadow => 4,
            Self::Season => 5,
            Self::Hunt => 6,
            Self::Boss => 7,
            Self::LastLife => 8,
            Self::CalmDial => 9,
        }
    }
}

/// One tick of everything the conductor listens to. Pure data, so
/// tests and the playtest harness can stage a run's drama without
/// staging the whole game.
#[derive(Clone, Copy, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "flat signal snapshot, one bool per subsystem"
)]
pub struct ConductorSignals {
    pub snake_len: usize,
    pub combo: u32,
    pub lives: u32,
    /// Danger Sense severity 0..=4 and its raw 0..=1 score.
    pub danger_severity: u8,
    pub danger_score: f32,
    pub momentum_tier: MomentumTier,
    pub sprinting: bool,
    pub exhausted: bool,
    pub umbral: bool,
    pub sun_phase: SunPhase,
    /// Head sunlight 0..=255 (deep shade darkens the band).
    pub head_sun: u8,
    pub front: Front,
    pub hunt_chase: bool,
    pub boss_present: bool,
    /// Boss hunt state (see `boss_scent.rs`): 0 no boss,
    /// 1 tracking, 2 losing the trail (head hidden), 3
    /// searching cover, 4 searching close or head exposed.
    /// The band hears the hunt, not just the boss.
    pub boss_hunt: u8,
    /// Tempo tier 0..=4 (see `tempo.rs`): the band tightens
    /// as the game itself quickens.
    pub tempo_tier: u8,
    pub arena_phase: u32,
    pub calm_mode: CalmMode,
}

impl Default for ConductorSignals {
    fn default() -> Self {
        Self {
            snake_len: 3,
            combo: 0,
            lives: 3,
            danger_severity: 0,
            danger_score: 0.0,
            momentum_tier: MomentumTier::Cruise,
            sprinting: false,
            exhausted: false,
            umbral: false,
            sun_phase: SunPhase::Day,
            head_sun: 200,
            front: Front::Clear,
            hunt_chase: false,
            boss_present: false,
            boss_hunt: 0,
            tempo_tier: 0,
            arena_phase: 0,
            calm_mode: CalmMode::Balanced,
        }
    }
}

/// What the signals ask for, before smoothing and section form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConductorTarget {
    pub intensity: f32,
    pub tension: f32,
    pub brightness: f32,
    pub cause: ConductorCause,
}

/// Weather's contribution: hard fronts push energy and tension,
/// soft fronts mostly color the brightness.
const fn front_terms(front: Front) -> (f32, f32, f32) {
    // (intensity, tension, brightness delta)
    match front {
        Front::Clear => (0.0, 0.0, 0.05),
        Front::Bloom => (0.02, 0.0, 0.12),
        Front::Rain => (0.04, 0.05, -0.08),
        Front::Storm => (0.12, 0.18, -0.05),
        Front::Heatwave => (0.08, 0.1, 0.15),
        Front::Gale => (0.09, 0.08, 0.05),
        Front::Fog => (0.02, 0.12, -0.18),
        Front::LeafFall => (0.03, 0.0, 0.02),
        Front::Snowfall => (0.02, 0.04, -0.1),
        Front::Frost => (0.07, 0.14, -0.05),
    }
}

/// Pure signal scoring: the whole game, weighed.
///
/// Every term is capped so no single subsystem can pin the band
/// at full — the
/// old formula saturated on length alone in long runs and never
/// reached the top layers in short ones; this one tops out only
/// when several things are true at once.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "lengths, combos, and phases are small"
)]
pub fn score_signals(signals: &ConductorSignals) -> ConductorTarget {
    let length_term = (signals.snake_len as f32 / 90.0).min(0.3);
    let combo_term = (signals.combo.min(24) as f32 / 24.0) * 0.16;
    // Danger is the loudest voice in the room, and it is heard
    // even when the snake is short — especially then.
    let danger_term = signals
        .danger_score
        .clamp(0.0, 1.0)
        .mul_add(0.12, f32::from(signals.danger_severity.min(4)) / 4.0 * 0.3);
    let momentum_term = match signals.momentum_tier {
        MomentumTier::Cruise => {
            if signals.sprinting {
                0.05
            } else {
                0.0
            }
        }
        MomentumTier::Surge => 0.1,
        MomentumTier::Overdrive => 0.16,
    };
    let shadow_term = if signals.umbral { 0.12 } else { 0.0 };
    let (front_intensity, front_tension, front_brightness) =
        front_terms(signals.front);
    let hunt_term = if signals.hunt_chase { 0.09 } else { 0.0 };
    // The hunt's shape, not just its presence: a boss that
    // has lost you and is sweeping your cover tightens the
    // band more than one still homing from across the board,
    // and searching close (or you exposed) tightest of all.
    let boss_term = match signals.boss_hunt.min(4) {
        4 => 0.26,
        3 => 0.2,
        2 => 0.16,
        1 => 0.1,
        _ if signals.boss_present => 0.14,
        _ => 0.0,
    };
    let last_life_term = if signals.lives <= 1 { 0.08 } else { 0.0 };
    let arena_term = (signals.arena_phase.min(10) as f32 / 10.0) * 0.05;
    // Tempo: the game's own quickening pushes the band, capped
    // so it colours the arrangement instead of pinning it.
    let tempo_term = f32::from(signals.tempo_tier.min(4)) * 0.03;

    let mut intensity = 0.14
        + length_term
        + combo_term
        + danger_term
        + momentum_term
        + shadow_term
        + front_intensity
        + hunt_term
        + boss_term
        + last_life_term
        + arena_term
        + tempo_term;
    if signals.exhausted {
        intensity -= 0.1;
    }

    // Tension is harmonic, not energetic: danger, hard weather,
    // a boss, and the last life tighten the harmony; Umbral adds
    // a violet edge. A long safe snake is loud but consonant.
    let tension = (signals
        .danger_score
        .clamp(0.0, 1.0)
        .mul_add(0.25, f32::from(signals.danger_severity.min(4)) / 4.0 * 0.55)
        + front_tension
        + match signals.boss_hunt.min(4) {
            4 => 0.32,
            3 => 0.24,
            2 => 0.18,
            1 => 0.12,
            _ if signals.boss_present => 0.15,
            _ => 0.0,
        }
        + if signals.lives <= 1 { 0.1 } else { 0.0 }
        + if signals.umbral { 0.08 } else { 0.0 })
    .clamp(0.0, 1.0);

    // Brightness follows the sun and the weather: noon sparkles,
    // night and fog darken the timbre even when energy is high.
    let sun_brightness = match signals.sun_phase {
        SunPhase::Dawn => 0.45,
        SunPhase::Day => 0.75,
        SunPhase::Dusk => 0.5,
        SunPhase::Night => 0.22,
    };
    let shade_dim = if signals.head_sun < 70 { -0.12 } else { 0.0 };
    let brightness = (combo_term.mul_add(
        0.5,
        sun_brightness + front_brightness + shade_dim,
    )
        + if signals.umbral { 0.1 } else { 0.0 })
    .clamp(0.05, 1.0);

    // The Calm dial conducts: it caps what the band may do,
    // however dramatic the board gets.
    let cap = match signals.calm_mode {
        CalmMode::Full | CalmMode::Balanced => 1.0,
        CalmMode::Calm => 0.55,
        CalmMode::Minimal => 0.28,
    };
    let capped = intensity.min(cap);
    let cause = if cap < 1.0 && capped < intensity - 0.05 {
        ConductorCause::CalmDial
    } else {
        [
            (length_term, ConductorCause::Length),
            (combo_term, ConductorCause::Combo),
            (danger_term, ConductorCause::Danger),
            (momentum_term, ConductorCause::Momentum),
            (shadow_term, ConductorCause::Shadow),
            (front_intensity, ConductorCause::Season),
            (hunt_term, ConductorCause::Hunt),
            (boss_term, ConductorCause::Boss),
            (last_life_term, ConductorCause::LastLife),
        ]
        .into_iter()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(ConductorCause::Length, |(_, cause)| cause)
    };

    ConductorTarget {
        intensity: capped.clamp(0.04, 1.0),
        tension,
        brightness,
        cause,
    }
}

/// Events one conductor tick can raise for audio/narration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConductorEvent {
    SectionChanged {
        from: MusicSection,
        to: MusicSection,
        cause: ConductorCause,
    },
}

/// The conductor: smoothed energy, section form, and the ledger
/// of what the run sounded like.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ConductorEngine {
    pub section: MusicSection,
    /// Ticks in the current section.
    pub section_ticks: u32,
    /// Smoothed values the sequencer is currently playing.
    pub intensity: f32,
    pub tension: f32,
    pub brightness: f32,
    /// Last scored target (pre-smoothing), for HUD/playtests.
    pub target_intensity: f32,
    pub cause: ConductorCause,
    /// Release countdown after a climax/near-death resolves.
    pub release_ticks_left: u32,
    /// Whether the current Release was earned by real drama
    /// (vs. a quiet start), for the summary.
    pub releases: u32,
    pub transitions: u32,
    pub climax_entries: u32,
    pub dread_entries: u32,
    /// Ticks spent in each section, indexed by section level.
    pub section_ticks_total: [u64; 7],
    pub peak_intensity_milli: u32,
    pub peak_tension_milli: u32,
    /// Intensity sparkline samples (milli), oldest first.
    pub history: Vec<u16>,
    #[serde(skip)]
    sample_cooldown: u32,
    /// Peak danger severity seen since the last Release, so a
    /// near-death that resolves earns the drop.
    #[serde(skip)]
    danger_peak_since_release: u8,
}

impl Default for ConductorEngine {
    fn default() -> Self {
        Self {
            section: MusicSection::Drift,
            section_ticks: 0,
            intensity: 0.16,
            tension: 0.0,
            brightness: 0.6,
            target_intensity: 0.16,
            cause: ConductorCause::Length,
            release_ticks_left: 0,
            releases: 0,
            transitions: 0,
            climax_entries: 0,
            dread_entries: 0,
            section_ticks_total: [0; 7],
            peak_intensity_milli: 0,
            peak_tension_milli: 0,
            history: Vec::new(),
            sample_cooldown: 0,
            danger_peak_since_release: 0,
        }
    }
}

impl ConductorEngine {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The arrangement the frontends should be playing right now.
    /// Swing breathes with the section: Groove swings most,
    /// Dread barely at all (fear does not swing).
    #[must_use]
    pub const fn arrangement(&self) -> Arrangement {
        let swing = match self.section {
            MusicSection::Drift => 0.14,
            MusicSection::Groove => 0.3,
            MusicSection::Build => 0.22,
            MusicSection::Climax => 0.12,
            MusicSection::Dread => 0.04,
            MusicSection::Release => 0.18,
            MusicSection::Nocturne => 0.2,
        };
        Arrangement::new(
            self.section,
            self.intensity,
            self.tension,
            self.brightness,
            swing,
        )
    }

    #[must_use]
    pub fn peak_intensity(&self) -> f32 {
        #[expect(clippy::cast_precision_loss, reason = "milli values are tiny")]
        {
            self.peak_intensity_milli as f32 / 1000.0
        }
    }

    /// Sections visited at least once this run.
    #[must_use]
    pub fn sections_visited(&self) -> u32 {
        u32::try_from(
            self.section_ticks_total
                .iter()
                .filter(|&&ticks| ticks > 0)
                .count(),
        )
        .unwrap_or(0)
    }

    /// One sim tick: score the signals, smooth toward them, and
    /// conduct the section form. Returns a section-change event
    /// when the band moves.
    pub fn tick(&mut self, signals: &ConductorSignals) -> Option<ConductorEvent> {
        let target = score_signals(signals);
        self.target_intensity = target.intensity;
        self.cause = target.cause;
        self.danger_peak_since_release = self
            .danger_peak_since_release
            .max(signals.danger_severity);

        // Attack fast, release slow — for intensity, and even
        // more so for tension.
        self.intensity = approach(
            self.intensity,
            target.intensity,
            ATTACK_PER_TICK,
            RELEASE_PER_TICK,
        );
        self.tension = approach(self.tension, target.tension, 0.14, 0.008);
        self.brightness = approach(self.brightness, target.brightness, 0.05, 0.05);
        self.peak_intensity_milli = self
            .peak_intensity_milli
            .max(milli(self.intensity));
        self.peak_tension_milli = self.peak_tension_milli.max(milli(self.tension));

        self.section_ticks += 1;
        self.section_ticks_total[usize::from(self.section.level())] += 1;
        if self.sample_cooldown > 0 {
            self.sample_cooldown -= 1;
        } else {
            self.sample_cooldown = 15;
            self.history.push(u16::try_from(milli(self.intensity)).unwrap_or(1000));
            if self.history.len() > HISTORY_CAP {
                self.history.remove(0);
            }
        }

        if self.section == MusicSection::Release && self.release_ticks_left > 0 {
            self.release_ticks_left -= 1;
        }
        let desired = self.desired_section(signals);
        if desired == self.section {
            return None;
        }
        // Only Dread entry ignores dwell: danger is heard at once.
        // Everything else — including leaving Dread and entering
        // Climax — waits its turn, so sections read as musical
        // form (several bars each) instead of flipping with every
        // danger-severity wobble. Playtest seed 1 churned through
        // 88 section changes in 986 ticks before this discipline.
        let urgent = desired == MusicSection::Dread;
        if !urgent && self.section_ticks < SECTION_MIN_DWELL_TICKS {
            return None;
        }
        let from = self.section;
        self.section = desired;
        self.section_ticks = 0;
        self.transitions += 1;
        match desired {
            MusicSection::Climax => self.climax_entries += 1,
            MusicSection::Dread => self.dread_entries += 1,
            MusicSection::Release => {
                self.releases += 1;
                self.release_ticks_left = RELEASE_TICKS;
                self.danger_peak_since_release = 0;
            }
            _ => {}
        }
        Some(ConductorEvent::SectionChanged {
            from,
            to: desired,
            cause: self.cause,
        })
    }

    /// Where the form wants to be, given the smoothed energy and
    /// the raw signals. Hysteresis lives in the thresholds: it
    /// takes more to enter Climax than to stay there.
    fn desired_section(&self, signals: &ConductorSignals) -> MusicSection {
        // The Calm dial's quietest setting holds a whisper.
        if signals.calm_mode == CalmMode::Minimal {
            return if signals.sun_phase == SunPhase::Night {
                MusicSection::Nocturne
            } else {
                MusicSection::Drift
            };
        }
        // Danger takes the podium immediately.
        if signals.danger_severity >= DREAD_MIN_SEVERITY
            || (self.section == MusicSection::Dread
                && signals.danger_severity >= 2
                && self.tension > 0.45)
        {
            return MusicSection::Dread;
        }
        // A climax, or a near-death, that has resolved earns the
        // drop: Release holds, then the band rebuilds.
        let resolved_drama = self.section == MusicSection::Climax
            || self.section == MusicSection::Dread
            || self.danger_peak_since_release >= DREAD_MIN_SEVERITY;
        if self.section == MusicSection::Release {
            if self.release_ticks_left > 0
                && self.intensity < CLIMAX_MIN_INTENSITY
            {
                return MusicSection::Release;
            }
        } else if resolved_drama
            && signals.danger_severity <= 1
            && self.intensity < 0.62
            && self.section_ticks >= 20
        {
            return MusicSection::Release;
        }
        if self.intensity >= CLIMAX_MIN_INTENSITY
            || (self.section == MusicSection::Climax && self.intensity >= 0.6)
        {
            return MusicSection::Climax;
        }
        // Night (or deep shade at dusk) with low energy is a
        // Nocturne — unless Umbral is burning, which is a Build.
        let dark = signals.sun_phase == SunPhase::Night
            || (signals.sun_phase == SunPhase::Dusk && signals.head_sun < 60);
        if dark && !signals.umbral && self.intensity < 0.45 {
            return MusicSection::Nocturne;
        }
        if self.intensity >= 0.5
            || signals.momentum_tier == MomentumTier::Overdrive
            || signals.umbral
        {
            return MusicSection::Build;
        }
        if self.intensity >= 0.32 || signals.sprinting || signals.hunt_chase {
            return MusicSection::Groove;
        }
        MusicSection::Drift
    }

    #[must_use]
    pub fn sparkline(&self) -> String {
        const GLYPHS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        self.history
            .iter()
            .map(|&sample| {
                let idx = (usize::from(sample) * 8 / 1001).min(7);
                GLYPHS[idx]
            })
            .collect()
    }

    #[must_use]
    pub fn hud_label(&self) -> String {
        let arrangement = self.arrangement();
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped 0..=1")]
        let intensity_pct = (self.intensity.clamp(0.0, 1.0) * 100.0) as u32;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped 0..=1")]
        let tension_pct = (self.tension.clamp(0.0, 1.0) * 100.0) as u32;
        format!(
            "{} {} · {} · int {}% tens {}% · {}",
            self.section.glyph(),
            self.section.name(),
            arrangement.layers().names(),
            intensity_pct,
            tension_pct,
            self.cause.name(),
        )
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        match (self.climax_entries, self.dread_entries, self.releases) {
            (0, 0, _) => "Still Tuning",
            (_, 0, 0) => "Warm-Up Act",
            (0, _, _) => "Survived the Score",
            (1..=2, _, 0) => "One Big Chorus",
            (1..=2, _, _) => "Dynamics!",
            _ => "Maestro of the Coil",
        }
    }

    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.transitions == 0 && self.peak_intensity_milli == 0 {
            return Vec::new();
        }
        let form: Vec<String> = MusicSection::ALL
            .iter()
            .filter(|section| {
                self.section_ticks_total[usize::from(section.level())] > 0
            })
            .map(|section| {
                format!(
                    "{} {}t",
                    section.name(),
                    self.section_ticks_total[usize::from(section.level())]
                )
            })
            .collect();
        vec![format!(
            "𝄞 Conductor: {} section change(s), {} climax(es), {} dread passage(s), {} release(s), peak intensity {:.2} / tension {:.2} — form: {} — {}",
            self.transitions,
            self.climax_entries,
            self.dread_entries,
            self.releases,
            self.peak_intensity(),
            f64::from(self.peak_tension_milli) / 1000.0,
            form.join(" · "),
            self.rank(),
        )]
    }
}

fn approach(current: f32, target: f32, attack: f32, release: f32) -> f32 {
    if target > current {
        (current + attack).min(target)
    } else {
        (current - release).max(target)
    }
    .clamp(0.0, 1.0)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped 0..=1 before scaling"
)]
fn milli(value: f32) -> u32 {
    (value.clamp(0.0, 1.0) * 1000.0) as u32
}

impl Game {
    /// Gather everything the conductor listens to from the live
    /// subsystems. One place, so a new subsystem joining the band
    /// is a one-line change here.
    #[must_use]
    pub fn conductor_signals(&self) -> ConductorSignals {
        ConductorSignals {
            snake_len: self.snake.body.len(),
            combo: self.combo,
            lives: self.lives,
            danger_severity: self.danger.assessment.level.severity(),
            danger_score: self.danger.assessment.score,
            momentum_tier: self.momentum.tier,
            sprinting: self.is_sprinting && self.momentum.can_sprint(),
            exhausted: self.momentum.exhausted,
            umbral: self.shadow.umbral(),
            sun_phase: self.shadow.sun().phase,
            head_sun: self.shadow.head_sun,
            front: self.season.front,
            hunt_chase: self.hunt.chase_live(),
            boss_present: !self.bosses.is_empty(),
            boss_hunt: self.boss_hunt_level(),
            tempo_tier: self.tempo_tier().level(),
            arena_phase: self.arena.phase,
            calm_mode: self.calm_effective_mode(),
        }
    }

    /// Conductor tick (see `conductor.rs`): score the whole game,
    /// smooth, conduct the section form, announce changes. Runs
    /// after every subsystem it listens to has ticked.
    pub(crate) fn update_conductor(&mut self) {
        if self.state != GameState::Playing {
            return;
        }
        let signals = self.conductor_signals();
        let Some(ConductorEvent::SectionChanged { from, to, cause }) =
            self.conductor.tick(&signals)
        else {
            return;
        };
        self.emit_audio(AudioEvent::Conductor {
            moment: to.level(),
            detail: cause.code(),
        });
        self.narrate(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Conductor,
            format!(
                "Music: {} gives way to {} — {} is driving the arrangement ({} at {}% intensity)",
                from.name(),
                to.name(),
                cause.name(),
                self.conductor.arrangement().layers().names(),
                milli(self.conductor.intensity) / 10,
            ),
        );
    }
}
