//! Calm Engine: a sensory-priority arbiter for every feedback
//! channel the game owns.
//!
//! Playtest evidence (2026-12-27, release autopilot, `SinglePlayer`
//! seed 1, 679 ticks, score 1646): fx live=188 peak=364
//! spawned=6225 (about nine particles a tick), `popup_peak`=10,
//! `audio_events`=214, `narration_total`=140 (one line every five
//! ticks), HUD `peak_raw`=597 columns with 6892 hidden
//! segment-frames. Every subsystem shipped in recent runs —
//! forage, remnant, coilcraft, deck, wayfinder, reflex,
//! territory, hunt, season, digestion — announces itself at full
//! volume all the time, and nothing governs the *total* sensory
//! budget. The signals that actually matter (death, a reflex
//! dodge, a golden card, a heart shard) drown in routine noise:
//! gulps, ghost splits, graze whooshes, ambient motes.
//!
//! The Calm Engine is the missing governor. Every feedback event
//! carries a [`CalmPriority`]; the arbiter admits, coalesces, or
//! hushes it at four central choke points — `Game::emit_audio`,
//! the juice popup layer, the particle engine's spawn path, and
//! `Game::narrate` — never at scattered call sites. Critical
//! events are never suppressed in any mode. [`CalmMode`] is the
//! player's intensity dial (`I` cycles Full → Balanced → Calm →
//! Minimal); Balanced is the default and already cuts the noise
//! materially, Full restores the legacy everything-at-once game.
//!
//! Presentation only: no gameplay, score, trajectory, or RNG
//! stream is touched, so seeded runs stay seeded — the same seed
//! produces the same ticks, score, and food, only quieter.
//! Academy lessons run unarbitrated (Full), like the other
//! engines' gating. Reduced motion stacks: it halves the
//! particle density again and tightens the popup cap, because a
//! player who asked for less motion asked for less of everything.

use serde::{Deserialize, Serialize};

use super::Game;
use crate::accessibility::AnnouncementKind;
use crate::audio::AudioEvent;

/// How much of the game's voice the player wants to hear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalmMode {
    /// Legacy behavior: nothing is suppressed, ever.
    Full,
    /// The default: routine repeats coalesce, ambient noise is
    /// thinned, critical signals keep the stage.
    #[default]
    Balanced,
    /// Quieter: wider coalescing windows, smaller budgets.
    Calm,
    /// Near-silence: only High and Critical moments speak.
    Minimal,
}

impl CalmMode {
    pub const ALL: [Self; 4] = [Self::Full, Self::Balanced, Self::Calm, Self::Minimal];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Balanced => "Balanced",
            Self::Calm => "Calm",
            Self::Minimal => "Minimal",
        }
    }

    /// Stable code for the audio event / persistence-adjacent uses.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Full => 0,
            Self::Balanced => 1,
            Self::Calm => 2,
            Self::Minimal => 3,
        }
    }

    #[must_use]
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(1);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// Ticks inside which a repeated Normal/Low audio event of the
    /// same kind coalesces into the one already heard.
    #[must_use]
    pub const fn audio_coalesce_window(self) -> u64 {
        match self {
            Self::Full => 0,
            Self::Balanced => 6,
            Self::Calm => 12,
            Self::Minimal => 20,
        }
    }

    /// Rolling intensity above which Low audio is dropped outright
    /// instead of competing with whatever is already sounding.
    #[must_use]
    pub const fn audio_low_budget(self) -> f32 {
        match self {
            Self::Full => f32::INFINITY,
            Self::Balanced => 5.0,
            Self::Calm => 3.5,
            Self::Minimal => 2.0,
        }
    }

    /// Concurrent popup budget handed to the juice layer.
    /// Full hushes nothing (like its infinite audio budget
    /// and unbounded particle cap), so its popup budget is
    /// a sanity bound no real board reaches; the dialled
    /// modes are where arbitration actually bites.
    #[must_use]
    pub const fn popup_cap(self) -> usize {
        match self {
            Self::Full => 32,
            Self::Balanced => 6,
            Self::Calm => 4,
            Self::Minimal => 3,
        }
    }

    /// Particle density multiplier handed to the particle engine.
    #[must_use]
    pub const fn particle_density(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Balanced => 0.55,
            Self::Calm => 0.35,
            Self::Minimal => 0.18,
        }
    }

    /// Soft live-particle ceiling: Low/Normal spawns past it are
    /// dropped (counted); Critical bursts always spawn.
    #[must_use]
    pub const fn particle_soft_cap(self) -> usize {
        match self {
            Self::Full => usize::MAX,
            Self::Balanced => 220,
            Self::Calm => 130,
            Self::Minimal => 60,
        }
    }

    /// Ticks inside which a repeated Low narration kind is hushed.
    #[must_use]
    pub const fn narration_low_window(self) -> u64 {
        match self {
            Self::Full => 0,
            Self::Balanced => 8,
            Self::Calm => 16,
            Self::Minimal => 28,
        }
    }

    /// Ticks inside which a repeated Normal narration kind is hushed.
    #[must_use]
    pub const fn narration_normal_window(self) -> u64 {
        match self {
            Self::Full => 0,
            Self::Balanced => 4,
            Self::Calm => 8,
            Self::Minimal => 14,
        }
    }
}

/// How much an event matters. Critical is never suppressed in any
/// mode; High is never coalesced or budget-dropped; Normal
/// coalesces on repeats; Low is the first thing hushed.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum CalmPriority {
    Low,
    #[default]
    Normal,
    High,
    Critical,
}

impl CalmPriority {
    /// Weight one offered event adds to the intensity meter.
    #[must_use]
    pub const fn intensity_weight(self) -> f32 {
        match self {
            Self::Low => 0.5,
            Self::Normal => 1.0,
            Self::High => 2.0,
            Self::Critical => 3.0,
        }
    }
}

/// One feedback channel's ledger: what was offered to the arbiter,
/// what it dropped, and what it merged into an earlier signal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalmChannelStats {
    pub offered: u64,
    pub suppressed: u64,
    pub coalesced: u64,
}

impl CalmChannelStats {
    /// Everything that did not reach the player as its own signal.
    #[must_use]
    pub const fn hushed(self) -> u64 {
        self.suppressed + self.coalesced
    }
}

/// Classify every audio event; the table is the design.
///
/// Death, victory, the reflex dodge, golden moments, and the
/// heart/legacy reclaim are Critical and untouchable; the core
/// verb (eating) and self-explaining refusals are High; routine
/// confirmations are Normal; ambient chatter (gulps, ghost
/// splits, UI ticks, biome tiles) is Low and hushes first.
#[must_use]
pub const fn audio_priority(event: AudioEvent) -> CalmPriority {
    use CalmPriority::{Critical, High, Low, Normal};
    match event {
        AudioEvent::Died
        | AudioEvent::GameOver
        | AudioEvent::Victory
        | AudioEvent::Reflex { moment: 1, .. }
        | AudioEvent::Forage { stage: 2 }
        | AudioEvent::DecisionDeck { tier: 2 }
        | AudioEvent::Remnant { kind: 0, .. }
        | AudioEvent::Remnant { legacy: true, .. } => Critical,
        AudioEvent::Eat { .. }
        | AudioEvent::BonusEat
        | AudioEvent::Hurt
        | AudioEvent::PowerUp
        | AudioEvent::OfferBanked
        | AudioEvent::LevelUp
        | AudioEvent::Explosion
        | AudioEvent::ArenaShift
        | AudioEvent::ContractComplete { .. }
        | AudioEvent::ContractFailed
        | AudioEvent::RivalSteal
        | AudioEvent::RivalDown
        | AudioEvent::ExpeditionRelic
        | AudioEvent::LessonComplete { .. }
        | AudioEvent::MomentumExhausted
        | AudioEvent::Coilcraft { success: false, .. }
        | AudioEvent::Territory { moment: 1, .. }
        | AudioEvent::Hunt { moment: 3, .. }
        | AudioEvent::BossHunt { moment: 1, .. }
        | AudioEvent::Calm { .. } => High,
        AudioEvent::DangerWarning { severity } => {
            if severity >= 4 {
                High
            } else if severity == 3 {
                Normal
            } else {
                Low
            }
        },
        AudioEvent::MomentumTier { tier } => {
            if tier >= 2 {
                High
            } else {
                Normal
            }
        },
        AudioEvent::Forage { stage } => match stage {
            3 => High,
            1 => Normal,
            _ => Low,
        },
        AudioEvent::Wayfinder { moment, .. } | AudioEvent::Reflex { moment, .. } => {
            if moment == 0 {
                Normal
            } else {
                High
            }
        },
        AudioEvent::Season { moment, .. } => {
            if moment >= 1 && moment <= 4 {
                High
            } else {
                Normal
            }
        },
        AudioEvent::Digestion { moment, detail } => {
            if moment == 0 {
                Low
            } else if moment == 2 || moment == 4 || (moment == 1 && detail >= 3) {
                High
            } else {
                Normal
            }
        },
        AudioEvent::Shadow { moment, .. } => {
            if moment == 2 {
                High
            } else if moment == 0 {
                Low
            } else {
                Normal
            }
        },
        // Section changes are form, not alarms: Climax/Dread cues
        // are Normal, the rest is ambient bookkeeping.
        AudioEvent::Conductor { moment, .. } => {
            if moment == 3 || moment == 4 {
                Normal
            } else {
                Low
            }
        },
        // Body language: the rattle (moment 7) and the Alert
        // coil are warnings; other posture changes are ambient.
        AudioEvent::Serpent { moment, .. } => {
            if moment == 7 || moment == 4 {
                Normal
            } else {
                Low
            }
        },
        // Chronicle: objective/finale moments matter; beats and
        // page turns are paper noise.
        AudioEvent::Chronicle { moment, .. } => {
            if moment == 1 || moment == 3 {
                Normal
            } else {
                Low
            }
        },
        // Scent: danger warnings and tracked arrivals matter;
        // routine sniffs are breath, not alarms.
        AudioEvent::Scent { moment, .. } => {
            if moment == 4 {
                High
            } else if moment == 5 {
                Normal
            } else {
                Low
            }
        },
        // Terrain: summits and gravity payoffs matter; rests,
        // toggles, and climb strain are weather, not alarms.
        AudioEvent::Terrain { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Water: springs, surges, and flood turns matter;
        // splashes, toggles, and ice are weather, not alarms.
        AudioEvent::Water { moment, .. } => {
            if moment <= 1 || moment == 5 {
                Normal
            } else {
                Low
            }
        },
        // Flora: ambushes and bloom/wilt turns matter;
        // rustles, hiding, seeds, and toggles are weather.
        AudioEvent::Flora { moment, .. } => {
            if moment == 0 || moment == 5 {
                Normal
            } else {
                Low
            }
        },
        // Wind: downwind bonuses and prey winding you
        // matter; runs, gusts, veers, seeds, toggles are air.
        AudioEvent::Wind { moment, .. } => {
            if moment == 0 || moment == 6 {
                Normal
            } else {
                Low
            }
        },
        // Thermal: sweet bonuses and extreme warnings matter;
        // zone turns, basking, and toggles are weather.
        AudioEvent::Thermal { moment, .. } => {
            if moment == 0 || moment == 4 || moment == 5 {
                Normal
            } else {
                Low
            }
        },
        // Echo: silent catches and loud warnings matter;
        // quiet runs and toggles are hush.
        AudioEvent::Echo { moment, .. } => {
            if moment == 0 || moment == 2 {
                Normal
            } else {
                Low
            }
        },
        // Decay: harvests and stench warnings matter; rich
        // ground and toggles are soil-deep calm.
        AudioEvent::Decay { moment, .. } => {
            if moment == 0 || moment == 2 {
                Normal
            } else {
                Low
            }
        },
        // Fire: burn warnings and ignitions matter; ember
        // eats and toggles are hearthside calm.
        AudioEvent::Fire { moment, .. } => {
            if moment == 1 || moment == 2 {
                Normal
            } else {
                Low
            }
        },
        // Mycelium: harvests and flushes matter; planting
        // and toggles are underground calm.
        AudioEvent::Mycelium { moment, .. } => {
            if moment == 0 || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Pollinator: harvests and stings matter;
        // pollination and toggles are meadow calm.
        AudioEvent::Pollinator { moment, .. } => {
            if moment == 0 || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Aviary: chorus and alarm matter; roosting
        // and toggles are sky calm.
        AudioEvent::Aviary { moment, .. } => {
            if moment == 0 || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Burrow: feast and alarm matter; digging
        // and toggles are soil calm.
        AudioEvent::Burrow { moment, .. } => {
            if moment == 0 || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Dew: pearl and frostbite matter; the rest
        // is morning calm.
        AudioEvent::Dew { moment, detail } => {
            if detail >= 15 && moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Firefly: synchrony and the catch matter;
        // the rest is dusk calm.
        AudioEvent::Firefly { moment, detail } => {
            if detail >= 15 && moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Tide: spring, surge, and the gift matter;
        // the rest is shore calm.
        AudioEvent::Tide { moment, detail } => {
            if (detail >= 15 && moment == 0) || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Butterfly: emergence, kaleidoscope, and the
        // escort matter; the rest is meadow calm.
        AudioEvent::Butterfly { moment, detail } => {
            if (detail >= 15 && moment == 0) || moment == 1 {
                Normal
            } else {
                Low
            }
        },
        // Frog: the full chorus and the duet matter;
        // the rest is pond calm.
        AudioEvent::Frog { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Dragonfly: the squadron and the draft
        // matter; the rest is patrol calm.
        AudioEvent::Dragonfly { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Snail: the procession and the pace
        // matter; the rest is parade calm.
        AudioEvent::Snail { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Hedgehog: the snuffle, the amble, and
        // the resident verbs matter; the rest is
        // hedgerow calm.
        AudioEvent::Hedgehog { moment, .. } => {
            if moment <= 1 || moment >= 5 {
                Normal
            } else {
                Low
            }
        },
        // Raccoon: the gaze, the shadow, and the
        // raid matter; the rest is shore calm.
        AudioEvent::Raccoon { moment, .. } => {
            if moment <= 1 || moment >= 5 {
                Normal
            } else {
                Low
            }
        },
        // Skunk: the surfeit, the escort, the
        // stamp, and the spray matter; the rest
        // is meadow calm.
        // Porcupine: the prickle, the respect /
        // escort, the bristle / shed, and the
        // lowering matter at the same weight;
        // the rest is night-woods calm.
        // Opossum: the passel, the vigil, the
        // feign, and the revival matter at the same
        // weight as the skunk's surfeit; the rest
        // is thicket calm.
        AudioEvent::Skunk { moment, .. }
        | AudioEvent::Opossum { moment, .. }
        | AudioEvent::Porcupine { moment, .. }
        | AudioEvent::Armadillo { moment, .. }
        | AudioEvent::Platypus { moment, .. }
        | AudioEvent::Pangolin { moment, .. }
        | AudioEvent::Chameleon { moment, .. }
        | AudioEvent::Axolotl { moment, .. }
        | AudioEvent::Capybara { moment, .. }
        | AudioEvent::Meerkat { moment, .. }
        | AudioEvent::Kangaroo { moment, .. }
        | AudioEvent::Wombat { moment, .. }
        | AudioEvent::Echidna { moment, .. }
        | AudioEvent::Koala { moment, .. }
        | AudioEvent::Bilby { moment, .. }
        | AudioEvent::Quokka { moment, .. }
        | AudioEvent::SugarGlider { moment, .. }
        | AudioEvent::Devil { moment, .. }
        | AudioEvent::Numbat { moment, .. }
        | AudioEvent::Quoll { moment, .. }
        | AudioEvent::Bandicoot { moment, .. } => {
            if moment <= 2 || moment >= 5 {
                Normal
            } else {
                Low
            }
        },
        // Cricket: the chorus and the listen
        // matter; the rest is grass calm.
        AudioEvent::Cricket { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Owl: the parliament and the watch
        // matter; the rest is roost calm.
        AudioEvent::Owl { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Deer: the herd and the company matter;
        // the rest is cover calm.
        AudioEvent::Deer { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Fox: the skulk and the shadow matter;
        // the rest is edge calm.
        AudioEvent::Fox { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Rabbit: the colony and the stillness
        // matter; the rest is turf calm.
        AudioEvent::Rabbit { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Trophic: harmony and recovery matter;
        // the rest is web calm.
        AudioEvent::Trophic { moment, .. } => {
            if moment <= 1 {
                Normal
            } else {
                Low
            }
        },
        // Frost: crossings and breakthroughs
        // matter; creaks are pond calm.
        AudioEvent::Frost { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Beaver: breaches and completions matter;
        // pond rises are colony calm.
        AudioEvent::Beaver { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Aurora: substorms and discharges matter;
        // witnessing is sky calm.
        AudioEvent::Aurora { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Badger: alarms and ring tours matter;
        // witnessing is dusk calm.
        AudioEvent::Badger { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Bat: scatters and circuit tours matter;
        // witnessing and sonar are dusk calm.
        AudioEvent::Bat { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Otter: scatters and circuit tours matter;
        // witnessing and splashing are dawn calm.
        AudioEvent::Otter { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Wolf: scatters and boundary tours matter;
        // the chorus is dusk calm.
        AudioEvent::Wolf { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Lynx: scatters and tours matter; the
        // circuit's quiet moments are calm.
        AudioEvent::Lynx { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Bear: emergence, scatters, and tours
        // matter; feeding rounds are calm.
        AudioEvent::Bear { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Squirrel: barks, scatters, and tours
        // matter; burying rounds are calm.
        AudioEvent::Squirrel { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Mole: dives, floods, and tours
        // matter; digging rounds are calm.
        AudioEvent::Mole { moment, .. } => {
            if moment == 1 {
                Low
            } else {
                Normal
            }
        },
        // Crane, weasel, boar, ant: crossings,
        // kills, charges, swarms, and tours
        // matter; rounds are calm.
        AudioEvent::Crane { moment, .. }
        | AudioEvent::Weasel { moment, .. }
        | AudioEvent::Boar { moment, .. }
        | AudioEvent::Ant { moment, .. }
        | AudioEvent::Heron { moment, .. } => {
            if moment == 0 {
                Low
            } else {
                Normal
            }
        },
        AudioEvent::BossHunt { moment: 2, detail } => {
            if detail >= 2 {
                Normal
            } else {
                Low
            }
        },
        AudioEvent::BossHunt { moment: 3, .. } => Low,
        AudioEvent::TempoShift { tier } => {
            if tier >= 3 {
                Normal
            } else {
                Low
            }
        },
        AudioEvent::UiMove
        | AudioEvent::Shoot
        | AudioEvent::GhostSplit { .. }
        | AudioEvent::ReplayHighlight
        | AudioEvent::BiomeTile { .. }
        | AudioEvent::MomentumRecovered
        | AudioEvent::DecisionDeck { tier: 5 } => Low,
        _ => Normal,
    }
}

/// Stable per-kind key for coalescing: variant plus its moment /
/// tier / stage sub-code, so a gulp never coalesces a digestion
/// chime and a card prompt never coalesces a golden card.
#[must_use]
pub fn audio_kind_key(event: AudioEvent) -> u16 {
    let (kind, sub): (u16, u16) = match event {
        AudioEvent::Eat { .. } => (0, 0),
        AudioEvent::BonusEat => (1, 0),
        AudioEvent::Hurt => (2, 0),
        AudioEvent::PowerUp => (3, 0),
        AudioEvent::OfferBanked => (4, 0),
        AudioEvent::OfferOpened => (5, 0),
        AudioEvent::LevelUp => (6, 0),
        AudioEvent::Died => (7, 0),
        AudioEvent::GameOver => (8, 0),
        AudioEvent::Victory => (9, 0),
        AudioEvent::UiMove => (10, 0),
        AudioEvent::UiSelect => (11, 0),
        AudioEvent::UiBack => (12, 0),
        AudioEvent::Shoot => (13, 0),
        AudioEvent::Explosion => (14, 0),
        AudioEvent::ArenaShift => (15, 0),
        AudioEvent::GhostSplit { .. } => (16, 0),
        AudioEvent::ContractComplete { .. } => (17, 0),
        AudioEvent::ContractFailed => (18, 0),
        AudioEvent::RivalEnter => (19, 0),
        AudioEvent::RivalSteal => (20, 0),
        AudioEvent::RivalDown => (21, 0),
        AudioEvent::ExpeditionNode { .. } => (22, 0),
        AudioEvent::ExpeditionRelic => (23, 0),
        AudioEvent::ReplayHighlight => (24, 0),
        AudioEvent::SeedLocked => (25, 0),
        AudioEvent::LessonStart => (26, 0),
        AudioEvent::LessonComplete { .. } => (27, 0),
        AudioEvent::BiomeShift { .. } => (28, 0),
        AudioEvent::BiomeTile { .. } => (29, 0),
        AudioEvent::DangerWarning { severity } => (30, u16::from(severity.min(7))),
        AudioEvent::NearMiss { .. } => (31, 0),
        AudioEvent::MomentumTier { tier } => (32, u16::from(tier.min(7))),
        AudioEvent::MomentumExhausted => (33, 0),
        AudioEvent::MomentumRecovered => (34, 0),
        AudioEvent::Forage { stage } => (35, u16::from(stage.min(7))),
        AudioEvent::Remnant { kind, legacy } => (36, u16::from(kind.min(3)) + u16::from(legacy) * 4),
        AudioEvent::Coilcraft { ability, success } => {
            (37, u16::from(ability.min(3)) + u16::from(success) * 4)
        },
        AudioEvent::DecisionDeck { tier } => (38, u16::from(tier.min(7))),
        AudioEvent::HudFocus { mode } => (39, u16::from(mode.min(7))),
        AudioEvent::Wayfinder { moment, .. } => (40, u16::from(moment.min(7))),
        AudioEvent::Reflex { moment, .. } => (41, u16::from(moment.min(7))),
        AudioEvent::Territory { moment, .. } => (42, u16::from(moment.min(7))),
        AudioEvent::Hunt { moment, .. } => (43, u16::from(moment.min(7))),
        AudioEvent::Season { moment, .. } => (44, u16::from(moment.min(7))),
        AudioEvent::Digestion { moment, .. } => (45, u16::from(moment.min(7))),
        AudioEvent::Calm { mode } => (46, u16::from(mode.min(7))),
        AudioEvent::Shadow { moment, .. } => (47, u16::from(moment.min(7))),
        AudioEvent::Conductor { moment, .. } => (48, u16::from(moment.min(7))),
        AudioEvent::Serpent { moment, .. } => (49, u16::from(moment.min(7))),
        AudioEvent::Chronicle { moment, .. } => (50, u16::from(moment.min(7))),
        AudioEvent::Scent { moment, .. } => (51, u16::from(moment.min(7))),
        AudioEvent::Terrain { moment, .. } => (52, u16::from(moment.min(7))),
        AudioEvent::Water { moment, .. } => (53, u16::from(moment.min(7))),
        AudioEvent::Flora { moment, .. } => (54, u16::from(moment.min(7))),
        AudioEvent::Wind { moment, .. } => (55, u16::from(moment.min(7))),
        AudioEvent::Thermal { moment, .. } => (56, u16::from(moment.min(7))),
        AudioEvent::Echo { moment, .. } => (57, u16::from(moment.min(7))),
        AudioEvent::Decay { moment, .. } => (58, u16::from(moment.min(7))),
        AudioEvent::Fire { moment, .. } => (59, u16::from(moment.min(7))),
        AudioEvent::Mycelium { moment, .. } => (60, u16::from(moment.min(7))),
        AudioEvent::Pollinator { moment, .. } => {
            (61, u16::from(moment.min(7)))
        },
        AudioEvent::Aviary { moment, .. } => {
            (62, u16::from(moment.min(7)))
        },
        AudioEvent::Burrow { moment, .. } => {
            (63, u16::from(moment.min(7)))
        },
        AudioEvent::Dew { moment, .. } => {
            (64, u16::from(moment.min(7)))
        },
        AudioEvent::Firefly { moment, .. } => {
            (65, u16::from(moment.min(7)))
        },
        AudioEvent::Tide { moment, .. } => {
            (66, u16::from(moment.min(7)))
        },
        AudioEvent::Butterfly { moment, .. } => {
            (67, u16::from(moment.min(7)))
        },
        AudioEvent::Frog { moment, .. } => {
            (68, u16::from(moment.min(7)))
        },
        AudioEvent::Dragonfly { moment, .. } => {
            (69, u16::from(moment.min(7)))
        },
        AudioEvent::Snail { moment, .. } => {
            (70, u16::from(moment.min(7)))
        },
        AudioEvent::Hedgehog { moment, .. } => {
            (71, u16::from(moment.min(7)))
        },
        AudioEvent::Cricket { moment, .. } => {
            (72, u16::from(moment.min(7)))
        },
        AudioEvent::Owl { moment, .. } => {
            (73, u16::from(moment.min(7)))
        },
        AudioEvent::Deer { moment, .. } => {
            (74, u16::from(moment.min(7)))
        },
        AudioEvent::Fox { moment, .. } => {
            (75, u16::from(moment.min(7)))
        },
        AudioEvent::Rabbit { moment, .. } => {
            (76, u16::from(moment.min(7)))
        },
        AudioEvent::Trophic { moment, .. } => {
            (77, u16::from(moment.min(7)))
        },
        AudioEvent::Frost { moment, .. } => {
            (78, u16::from(moment.min(7)))
        },
        AudioEvent::Beaver { moment, .. } => {
            (79, u16::from(moment.min(7)))
        },
        AudioEvent::Aurora { moment, .. } => {
            (80, u16::from(moment.min(7)))
        },
        AudioEvent::Badger { moment, .. } => {
            (81, u16::from(moment.min(7)))
        },
        AudioEvent::Bat { moment, .. } => {
            (82, u16::from(moment.min(7)))
        },
        AudioEvent::Otter { moment, .. } => {
            (83, u16::from(moment.min(7)))
        },
        AudioEvent::Wolf { moment, .. } => {
            (84, u16::from(moment.min(7)))
        },
        AudioEvent::Lynx { moment, .. } => {
            (85, u16::from(moment.min(7)))
        },
        AudioEvent::Bear { moment, .. } => {
            (86, u16::from(moment.min(7)))
        },
        AudioEvent::Squirrel { moment, .. } => {
            (87, u16::from(moment.min(7)))
        },
        AudioEvent::Mole { moment, .. } => {
            (88, u16::from(moment.min(7)))
        },
        AudioEvent::Crane { moment, .. } => {
            (89, u16::from(moment.min(7)))
        },
        AudioEvent::Weasel { moment, .. } => {
            (90, u16::from(moment.min(7)))
        },
        AudioEvent::Boar { moment, .. } => {
            (91, u16::from(moment.min(7)))
        },
        AudioEvent::Ant { moment, .. } => {
            (92, u16::from(moment.min(7)))
        },
        AudioEvent::Heron { moment, .. } => {
            (93, u16::from(moment.min(7)))
        },
        AudioEvent::Raccoon { moment, .. } => {
            (94, u16::from(moment.min(7)))
        },
        AudioEvent::Skunk { moment, .. } => {
            (95, u16::from(moment.min(7)))
        },
        AudioEvent::Opossum { moment, .. } => {
            (96, u16::from(moment.min(7)))
        },
        AudioEvent::Porcupine { moment, .. } => {
            (97, u16::from(moment.min(7)))
        },
        AudioEvent::Armadillo { moment, .. } => {
            (98, u16::from(moment.min(7)))
        },
        AudioEvent::Platypus { moment, .. } => {
            (99, u16::from(moment.min(7)))
        },
        AudioEvent::Pangolin { moment, .. } => {
            (100, u16::from(moment.min(7)))
        },
        AudioEvent::Chameleon { moment, .. } => {
            (101, u16::from(moment.min(7)))
        },
        AudioEvent::Axolotl { moment, .. } => {
            (102, u16::from(moment.min(7)))
        },
        AudioEvent::Capybara { moment, .. } => {
            (103, u16::from(moment.min(7)))
        },
        AudioEvent::Meerkat { moment, .. } => {
            (104, u16::from(moment.min(7)))
        },
        AudioEvent::Kangaroo { moment, .. } => {
            (105, u16::from(moment.min(7)))
        },
        AudioEvent::Wombat { moment, .. } => {
            (106, u16::from(moment.min(7)))
        },
        AudioEvent::Echidna { moment, .. } => {
            (107, u16::from(moment.min(7)))
        },
        AudioEvent::Koala { moment, .. } => {
            (108, u16::from(moment.min(7)))
        },
        AudioEvent::Bilby { moment, .. } => {
            (109, u16::from(moment.min(7)))
        },
        AudioEvent::Quokka { moment, .. } => {
            (110, u16::from(moment.min(7)))
        },
        AudioEvent::SugarGlider { moment, .. } => {
            (111, u16::from(moment.min(7)))
        },
        AudioEvent::Devil { moment, .. } => {
            (112, u16::from(moment.min(7)))
        },
        AudioEvent::Numbat { moment, .. } => {
            (113, u16::from(moment.min(7)))
        },
        AudioEvent::Quoll { moment, .. } => {
            (114, u16::from(moment.min(7)))
        },
        AudioEvent::Bandicoot { moment, .. } => {
            (115, u16::from(moment.min(7)))
        },
        AudioEvent::BossHunt { moment, .. } => {
            (116, u16::from(moment.min(7)))
        },
        AudioEvent::TempoShift { tier } => {
            (117, u16::from(tier.min(7)))
        },
    };
    kind * 8 + sub
}

/// Narration priority by kind: death is Critical; warnings,
/// refusals, and the player's own toggles are High; routine
/// bookkeeping (food, ghost, biome, momentum, digestion) is Low.
#[must_use]
pub const fn narration_priority(kind: AnnouncementKind) -> CalmPriority {
    use CalmPriority::{Critical, High, Low, Normal};
    match kind {
        AnnouncementKind::Death => Critical,
        AnnouncementKind::System
        | AnnouncementKind::Danger
        | AnnouncementKind::Reflex
        | AnnouncementKind::Remnant
        | AnnouncementKind::LevelUp
        | AnnouncementKind::HudFocus
        | AnnouncementKind::Calm => High,
        AnnouncementKind::Food
        | AnnouncementKind::Ghost
        | AnnouncementKind::Biome
        | AnnouncementKind::Momentum
        | AnnouncementKind::Tempo
        | AnnouncementKind::Territory
        | AnnouncementKind::Wayfinder
        | AnnouncementKind::Replay
        | AnnouncementKind::Digestion
        | AnnouncementKind::Shadow
        | AnnouncementKind::Conductor
        | AnnouncementKind::Serpent
        | AnnouncementKind::Chronicle
        | AnnouncementKind::Scent
        | AnnouncementKind::Terrain
        | AnnouncementKind::Water
        | AnnouncementKind::Flora
        | AnnouncementKind::Wind
        | AnnouncementKind::Thermal
        | AnnouncementKind::Echo
        | AnnouncementKind::Decay
        | AnnouncementKind::Fire
        | AnnouncementKind::Mycelium
        | AnnouncementKind::Pollinator
        | AnnouncementKind::Aviary
        | AnnouncementKind::Burrow
        | AnnouncementKind::Dew
        | AnnouncementKind::Firefly
        | AnnouncementKind::Tide
        | AnnouncementKind::Butterfly
        | AnnouncementKind::Frog
        | AnnouncementKind::Dragonfly
        | AnnouncementKind::Snail
        | AnnouncementKind::Hedgehog
        | AnnouncementKind::Raccoon
        | AnnouncementKind::Skunk
        | AnnouncementKind::Opossum
        | AnnouncementKind::Porcupine
        | AnnouncementKind::Armadillo
        | AnnouncementKind::Platypus
        | AnnouncementKind::Pangolin
        | AnnouncementKind::Chameleon
        | AnnouncementKind::Axolotl
        | AnnouncementKind::Capybara
        | AnnouncementKind::Meerkat
        | AnnouncementKind::Kangaroo
        | AnnouncementKind::Wombat
        | AnnouncementKind::Echidna
        | AnnouncementKind::Koala
        | AnnouncementKind::Bilby
        | AnnouncementKind::Quokka
        | AnnouncementKind::SugarGlider
        | AnnouncementKind::Devil
        | AnnouncementKind::Numbat
        | AnnouncementKind::Quoll
        | AnnouncementKind::Bandicoot
        | AnnouncementKind::Cricket
        | AnnouncementKind::Owl
        | AnnouncementKind::Deer
        | AnnouncementKind::Fox
        | AnnouncementKind::Rabbit
        | AnnouncementKind::Trophic
        | AnnouncementKind::Frost
        | AnnouncementKind::Beaver
        | AnnouncementKind::Aurora
        | AnnouncementKind::Badger
        | AnnouncementKind::Bat
        | AnnouncementKind::Otter
        | AnnouncementKind::Wolf
        | AnnouncementKind::Lynx
        | AnnouncementKind::Bear
        | AnnouncementKind::Squirrel
        | AnnouncementKind::Mole
        | AnnouncementKind::Crane
        | AnnouncementKind::Weasel
        | AnnouncementKind::Boar
        | AnnouncementKind::Ant
        | AnnouncementKind::Heron => Low,
        _ => Normal,
    }
}

const fn narration_kind_index(kind: AnnouncementKind) -> usize {
    match kind {
        AnnouncementKind::Food => 0,
        AnnouncementKind::LevelUp => 1,
        AnnouncementKind::Contract => 2,
        AnnouncementKind::Arena => 3,
        AnnouncementKind::Ghost => 4,
        AnnouncementKind::Rival => 5,
        AnnouncementKind::Expedition => 6,
        AnnouncementKind::Replay => 7,
        AnnouncementKind::Seed => 8,
        AnnouncementKind::Academy => 9,
        AnnouncementKind::Biome => 10,
        AnnouncementKind::Danger => 11,
        AnnouncementKind::Momentum => 12,
        AnnouncementKind::Forage => 13,
        AnnouncementKind::Remnant => 14,
        AnnouncementKind::Coilcraft => 15,
        AnnouncementKind::DecisionDeck => 16,
        AnnouncementKind::HudFocus => 17,
        AnnouncementKind::Wayfinder => 18,
        AnnouncementKind::Reflex => 19,
        AnnouncementKind::Territory => 20,
        AnnouncementKind::Hunt => 21,
        AnnouncementKind::Season => 22,
        AnnouncementKind::Digestion => 23,
        AnnouncementKind::Death => 24,
        AnnouncementKind::System => 25,
        AnnouncementKind::Calm => 26,
        AnnouncementKind::Shadow => 27,
        AnnouncementKind::Conductor => 28,
        AnnouncementKind::Serpent => 29,
        AnnouncementKind::Chronicle => 30,
        AnnouncementKind::Scent => 31,
        AnnouncementKind::Terrain => 32,
        AnnouncementKind::Water => 33,
        AnnouncementKind::Flora => 34,
        AnnouncementKind::Wind => 35,
        AnnouncementKind::Thermal => 36,
        AnnouncementKind::Echo => 37,
        AnnouncementKind::Decay => 38,
        AnnouncementKind::Fire => 39,
        AnnouncementKind::Mycelium => 40,
        AnnouncementKind::Pollinator => 41,
        AnnouncementKind::Aviary => 42,
        AnnouncementKind::Burrow => 43,
        AnnouncementKind::Dew => 44,
        AnnouncementKind::Firefly => 45,
        AnnouncementKind::Tide => 46,
        AnnouncementKind::Butterfly => 47,
        AnnouncementKind::Frog => 48,
        AnnouncementKind::Dragonfly => 49,
        AnnouncementKind::Snail => 50,
        AnnouncementKind::Hedgehog => 51,
        AnnouncementKind::Cricket => 52,
        AnnouncementKind::Owl => 53,
        AnnouncementKind::Deer => 54,
        AnnouncementKind::Fox => 55,
        AnnouncementKind::Rabbit => 56,
        AnnouncementKind::Trophic => 57,
        AnnouncementKind::Frost => 58,
        AnnouncementKind::Beaver => 59,
        AnnouncementKind::Aurora => 60,
        AnnouncementKind::Badger => 61,
        AnnouncementKind::Bat => 62,
        AnnouncementKind::Otter => 63,
        AnnouncementKind::Wolf => 64,
        AnnouncementKind::Lynx => 65,
        AnnouncementKind::Bear => 66,
        AnnouncementKind::Squirrel => 67,
        AnnouncementKind::Mole => 68,
        AnnouncementKind::Crane => 69,
        AnnouncementKind::Weasel => 70,
        AnnouncementKind::Boar => 71,
        AnnouncementKind::Ant => 72,
        AnnouncementKind::Heron => 73,
        AnnouncementKind::Raccoon => 74,
        AnnouncementKind::Skunk => 75,
        AnnouncementKind::Opossum => 76,
        AnnouncementKind::Porcupine => 77,
        AnnouncementKind::Armadillo => 78,
        AnnouncementKind::Platypus => 79,
        AnnouncementKind::Pangolin => 80,
        AnnouncementKind::Chameleon => 81,
        AnnouncementKind::Axolotl => 82,
        AnnouncementKind::Capybara => 83,
        AnnouncementKind::Meerkat => 84,
        AnnouncementKind::Kangaroo => 85,
        AnnouncementKind::Wombat => 86,
        AnnouncementKind::Echidna => 87,
        AnnouncementKind::Koala => 88,
        AnnouncementKind::Bilby => 89,
        AnnouncementKind::Quokka => 90,
        AnnouncementKind::SugarGlider => 91,
        AnnouncementKind::Devil => 92,
        AnnouncementKind::Numbat => 93,
        AnnouncementKind::Quoll => 94,
        AnnouncementKind::Bandicoot => 95,
        AnnouncementKind::Tempo => 96,
    }
}

/// The arbiter state for one run. The mode preference survives
/// resets; the ledgers are per-run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CalmEngine {
    pub mode: CalmMode,
    pub audio: CalmChannelStats,
    pub popup: CalmChannelStats,
    pub particle: CalmChannelStats,
    pub narration: CalmChannelStats,
    /// Rolling sensory intensity: offered events add weight,
    /// every tick decays it. The HUD meter reads this.
    pub intensity: f32,
    pub peak_intensity: f32,
    /// Peak concurrent popups after arbitration.
    pub popup_peak: usize,
    pub critical_offered: u64,
    /// Invariant: always zero. Tracked so tests and the game-over
    /// card can prove the arbiter never ate a critical signal.
    pub critical_suppressed: u64,
    pub toggles: u32,
    /// Last admitted tick per audio kind key (sparse).
    last_audio: Vec<(u16, u64)>,
    /// Last admitted tick per narration kind.
    /// Vec, not an array: serde stops at 32 and kinds keep coming.
    last_narration: Vec<Option<u64>>,
    /// Hash + tick of the last admitted narration text, for
    /// exact-repeat dedup across kinds.
    last_narration_text: Option<(u64, u64)>,
}

impl Default for CalmEngine {
    fn default() -> Self {
        Self {
            mode: CalmMode::Balanced,
            audio: CalmChannelStats::default(),
            popup: CalmChannelStats::default(),
            particle: CalmChannelStats::default(),
            narration: CalmChannelStats::default(),
            intensity: 0.0,
            peak_intensity: 0.0,
            popup_peak: 0,
            critical_offered: 0,
            critical_suppressed: 0,
            toggles: 0,
            last_audio: Vec::new(),
            last_narration: vec![None; 33],
            last_narration_text: None,
        }
    }
}

impl CalmEngine {
    /// Fresh run; the mode preference stays.
    pub fn reset(&mut self) {
        let mode = self.mode;
        *self = Self::default();
        self.mode = mode;
    }

    /// Cycle the intensity dial (`I`). Returns the new mode.
    pub fn cycle(&mut self) -> CalmMode {
        self.mode = self.mode.next();
        self.toggles = self.toggles.saturating_add(1);
        self.mode
    }

    fn note_offered(&mut self, priority: CalmPriority) {
        self.intensity += priority.intensity_weight();
        if self.intensity > self.peak_intensity {
            self.peak_intensity = self.intensity;
        }
        if priority == CalmPriority::Critical {
            self.critical_offered += 1;
        }
    }

    /// Per-tick decay of the intensity meter. Called once per
    /// game tick; events between ticks accumulate on top.
    pub fn tick(&mut self) {
        self.intensity *= 0.84;
        if self.intensity < 0.01 {
            self.intensity = 0.0;
        }
    }

    /// Intensity as 0..=5 meter pips for the HUD.
    #[must_use]
    pub fn intensity_pips(&self) -> usize {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "intensity is non-negative and clamped to the pip count"
        )]
        let pips = (self.intensity / 2.0).ceil() as usize;
        pips.min(5)
    }

    /// True when the board is shouting: intensity pinned near the
    /// top of the meter, so the HUD segment raises itself.
    #[must_use]
    pub fn intensity_pinned(&self) -> bool {
        self.intensity >= 8.0
    }

    /// Arbitrate one audio event. `effective` is the mode actually
    /// in force (Full during academy lessons). Returns true when
    /// the event may sound — and, by the sight/sound contract in
    /// `sound.rs`, drive its juice side-effect too. A hushed event
    /// is hushed in both senses, so sight and sound never drift.
    pub fn admit_audio(&mut self, event: AudioEvent, tick: u64, effective: CalmMode) -> bool {
        let priority = audio_priority(event);
        self.audio.offered += 1;
        self.note_offered(priority);
        if effective == CalmMode::Full || priority >= CalmPriority::High {
            self.remember_audio(event, tick);
            return true;
        }
        let key = audio_kind_key(event);
        let window = effective.audio_coalesce_window();
        if let Some(&(_, last)) = self.last_audio.iter().find(|(k, _)| *k == key) {
            let delta = tick.saturating_sub(last);
            // Same-tick duplicates are one moment announced by two
            // subsystems, not a repeat; staged tests also emit at
            // tick 0. Only true repeats across ticks coalesce.
            if delta > 0 && delta <= window {
                self.audio.coalesced += 1;
                return false;
            }
        }
        if priority == CalmPriority::Low && self.intensity > effective.audio_low_budget() {
            self.audio.suppressed += 1;
            return false;
        }
        self.remember_audio(event, tick);
        true
    }

    fn remember_audio(&mut self, event: AudioEvent, tick: u64) {
        let key = audio_kind_key(event);
        if let Some(slot) = self.last_audio.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = tick;
        } else {
            self.last_audio.push((key, tick));
        }
    }

    /// Arbitrate one narration line. Exact repeats dedup across
    /// kinds; Low/Normal kinds hush inside their repeat window.
    /// Critical and High lines always land.
    pub fn admit_narration(
        &mut self,
        kind: AnnouncementKind,
        text: &str,
        tick: u64,
        effective: CalmMode,
    ) -> bool {
        let priority = narration_priority(kind);
        self.narration.offered += 1;
        self.note_offered(priority);
        if effective == CalmMode::Full || priority >= CalmPriority::High {
            self.remember_narration(kind, text, tick);
            return true;
        }
        let hash = text_hash(text);
        if let Some((last_hash, last_tick)) = self.last_narration_text {
            let delta = tick.saturating_sub(last_tick);
            if last_hash == hash && delta > 0 && delta <= effective.narration_low_window() {
                self.narration.coalesced += 1;
                return false;
            }
        }
        let window = match priority {
            CalmPriority::Low => effective.narration_low_window(),
            _ => effective.narration_normal_window(),
        };
        if let Some(Some(last)) =
            self.last_narration.get(narration_kind_index(kind))
        {
            let delta = tick.saturating_sub(*last);
            if delta > 0 && delta <= window {
                self.narration.suppressed += 1;
                return false;
            }
        }
        self.remember_narration(kind, text, tick);
        true
    }

    fn remember_narration(&mut self, kind: AnnouncementKind, text: &str, tick: u64) {
        let index = narration_kind_index(kind);
        if self.last_narration.len() <= index {
            self.last_narration.resize(index + 1, None);
        }
        self.last_narration[index] = Some(tick);
        self.last_narration_text = Some((text_hash(text), tick));
    }

    /// Mirror the popup and particle ledgers owned by the juice
    /// layer and particle engine into the arbiter, so the HUD,
    /// summary, and save all read one place.
    pub fn sync_channels(
        &mut self,
        popup: CalmChannelStats,
        popup_peak: usize,
        particle: CalmChannelStats,
    ) {
        self.popup = popup;
        self.popup_peak = self.popup_peak.max(popup_peak);
        self.particle = particle;
    }

    /// Total signals hushed across every channel.
    #[must_use]
    pub const fn hushed_total(&self) -> u64 {
        self.audio.hushed()
            + self.popup.hushed()
            + self.particle.hushed()
            + self.narration.hushed()
    }

    /// Total signals offered across every channel.
    #[must_use]
    pub const fn offered_total(&self) -> u64 {
        self.audio.offered + self.popup.offered + self.particle.offered + self.narration.offered
    }

    /// Share of offered signals hushed, 0..=100.
    #[must_use]
    pub const fn hushed_percent(&self) -> u64 {
        match (self.hushed_total() * 100).checked_div(self.offered_total()) {
            Some(percent) => percent,
            None => 0,
        }
    }

    /// Arbiter rank by share hushed — with the standing proof
    /// that no critical signal was ever among the hushed.
    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.critical_suppressed > 0 {
            return "Static";
        }
        match self.hushed_percent() {
            0..=4 => "Static",
            5..=14 => "Murmur",
            15..=29 => "Hushed",
            30..=44 => "Serene",
            45..=59 => "Stillwater",
            _ => "Zen Master",
        }
    }

    /// Always-visible HUD segment: mode, intensity meter, hushed
    /// count, and the dial key, so the governor is discoverable
    /// before the board starts shouting.
    #[must_use]
    pub fn hud_label(&self) -> String {
        let pips = self.intensity_pips();
        format!(
            "◐ calm {} · intensity {}{} · hushed {} [I]",
            self.mode.name(),
            "▰".repeat(pips),
            "▱".repeat(5 - pips),
            self.hushed_total(),
        )
    }

    /// Game-over recap lines.
    #[must_use]
    pub fn summary_lines(&self) -> Vec<String> {
        if self.offered_total() == 0 {
            return Vec::new();
        }
        vec![format!(
            "Calm Engine: {} mode, {} of {} signals hushed ({}%) — audio {}/{}, popups {}/{}, particles {}/{}, narration {}/{}; peak intensity {:.1}, popup peak {}, critical {}/{} kept, rank {}",
            self.mode.name(),
            self.hushed_total(),
            self.offered_total(),
            self.hushed_percent(),
            self.audio.hushed(),
            self.audio.offered,
            self.popup.hushed(),
            self.popup.offered,
            self.particle.hushed(),
            self.particle.offered,
            self.narration.hushed(),
            self.narration.offered,
            self.peak_intensity,
            self.popup_peak,
            self.critical_offered - self.critical_suppressed,
            self.critical_offered,
            self.rank(),
        )]
    }
}

fn text_hash(text: &str) -> u64 {
    // FNV-1a; narration dedup only, never gameplay.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

impl Game {
    /// The mode actually in force: academy lessons run
    /// unarbitrated, matching the other engines' gating, so a
    /// lesson's staged feedback is never hushed.
    #[must_use]
    pub const fn calm_effective_mode(&self) -> CalmMode {
        if self.academy.is_active() {
            CalmMode::Full
        } else {
            self.calm.mode
        }
    }

    /// Push the arbiter's budgets into the juice layer and the
    /// particle engine. Reduced motion stacks on top: one fewer
    /// popup slot here, and its own particle-density factor
    /// multiplies the Calm density in the particle engine,
    /// because less motion asked for less of everything.
    pub(crate) fn sync_calm_budgets(&mut self) {
        let mode = self.calm_effective_mode();
        let reduced = self.anim.reduced_motion;
        self.anim.juice.calm_cap = if reduced {
            mode.popup_cap().saturating_sub(1).max(2)
        } else {
            mode.popup_cap()
        };
        self.anim.juice.calm_merge = mode != CalmMode::Full;
        // Reduced motion stacks through the particle engine's
        // own density factor (0.25), which multiplies this one.
        self.particles.calm_density = mode.particle_density();
        self.particles.calm_soft_cap = mode.particle_soft_cap();
    }

    /// Mirror juice/particle ledgers into the arbiter.
    pub(crate) fn sync_calm_stats(&mut self) {
        let popup = self.anim.juice.calm_stats();
        let popup_peak = self.anim.juice.calm_popup_peak();
        let particle = self.particles.calm_stats();
        self.calm.sync_channels(popup, popup_peak, particle);
    }

    /// Calm tick: decay intensity, re-assert budgets (mode,
    /// academy, and reduced-motion can all change mid-run), and
    /// mirror the channel ledgers.
    pub(crate) fn update_calm(&mut self) {
        self.calm.tick();
        self.sync_calm_budgets();
        self.sync_calm_stats();
    }

    /// Cycle the intensity dial (`I`), with the usual audio +
    /// narration + chat confirmation. The announcement itself is
    /// High priority, so even Minimal confirms the change.
    pub fn cycle_calm_mode(&mut self) -> CalmMode {
        let mode = self.calm.cycle();
        self.sync_calm_budgets();
        self.emit_audio(AudioEvent::Calm { mode: mode.code() });
        self.narrate(
            self.tick_counter,
            AnnouncementKind::Calm,
            format!(
                "Calm Engine {}: {}",
                mode.name(),
                match mode {
                    CalmMode::Full => "every signal at full volume",
                    CalmMode::Balanced => "routine repeats coalesce, critical signals keep the stage",
                    CalmMode::Calm => "wider windows, smaller budgets",
                    CalmMode::Minimal => "only high and critical moments speak",
                }
            ),
        );
        self.chat_log.push_back((
            format!(
                "Calm: {} (I cycles Full/Balanced/Calm/Minimal; critical signals are never hushed).",
                mode.name()
            ),
            crate::color::Color::Cyan,
        ));
        mode
    }

    /// Narration choke point: every announcement in the game
    /// routes through here so the arbiter sees the whole stream.
    /// `tick` is the announcer's (wrapping) tick; arbitration
    /// uses the monotonic sim tick.
    pub fn narrate(&mut self, tick: u32, kind: AnnouncementKind, text: String) {
        let effective = self.calm_effective_mode();
        if self
            .calm
            .admit_narration(kind, &text, self.sim_tick, effective)
        {
            self.announcer.push(tick, kind, text);
        }
    }
}
