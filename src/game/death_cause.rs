//! Death-cause attribution: the game finally says what killed you.
//!
//! Playtest evidence (2027-01-02, headless autopilot, seeds 1..=8):
//! every one of the 25 recorded deaths carried the identical cause
//! string `"You Died!"`, whether the snake hit a wall, its own body,
//! a laser, or a beam. The Danger Sense autopsy therefore had to
//! guess, and guessed wrong in the common case — its fallback advice
//! ("a sudden hazard") was printed for plain navigation deaths too.
//! Worse, sprinting runs died roughly six times faster than cruising
//! ones (seed 1: game over at tick 167 sprinting vs first death at
//! tick 1038 cruising) and the report could not say why, because the
//! cause was discarded at the collision site.
//!
//! `DeathCause` is recorded where the fatal collision is detected,
//! threaded through `handle_death` into the run director's cause
//! list, the Danger Sense autopsy, narration, and the game-over
//! summary, and each cause carries one concrete piece of advice so
//! the next run starts smarter than the last.

use serde::{Deserialize, Serialize};

/// What actually killed the player snake, recorded at the collision
/// site instead of being flattened into `"You Died!"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathCause {
    /// Ran into the arena wall (or the shrinking safe-zone edge).
    Wall,
    /// Ran into a placed obstacle / arena wall block.
    Obstacle,
    /// Bit its own body.
    OwnBody,
    /// Ran into the other player's body.
    RivalBody,
    /// Ran into a bot snake's body.
    BotBody,
    /// Head-on collision with the other snake.
    HeadOn,
    /// Touched a boss.
    Boss,
    /// Crossed a laser (head or body).
    Laser,
    /// Stood in the lightning column.
    Lightning,
    /// Crossed a crossfire beam.
    CrossfireBeam,
    /// Met the pendulum blade.
    PendulumBlade,
    /// Caught in a resonance blast.
    ResonanceBlast,
    /// Caught in the lighthouse beam.
    LighthouseBeam,
    /// Stepped on a mine.
    Mine,
    /// Stung by a hive bee.
    Bee,
    /// Lashed by thorns.
    Thorn,
    /// Swallowed by quicksand.
    Quicksand,
    /// Struck by a meteor.
    Meteor,
    /// Struck by a comet.
    Comet,
    /// Crushed by a boulder.
    Boulder,
    /// Struck by falling rock.
    Rock,
    /// Pulled into the black hole.
    BlackHole,
    /// Caught by the tornado.
    Tornado,
    /// Stung by a hornet.
    Hornet,
    /// Run down by a tumbleweed.
    Tumbleweed,
    /// Tangled in the spider web.
    Web,
    /// Bitten by a rat.
    Rat,
}

impl DeathCause {
    /// Player-facing cause line, shown on game over and in the
    /// run summary in place of the old generic `"You Died!"`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wall => "Hit the wall!",
            Self::Obstacle => "Hit an obstacle!",
            Self::OwnBody => "Bit your own body!",
            Self::RivalBody => "Ran into your rival!",
            Self::BotBody => "Ran into a bot snake!",
            Self::HeadOn => "Head-on collision!",
            Self::Boss => "Touched the boss!",
            Self::Laser => "Cut by a laser!",
            Self::Lightning => "Struck by lightning!",
            Self::CrossfireBeam => "Crossed a crossfire beam!",
            Self::PendulumBlade => "Met the pendulum blade!",
            Self::ResonanceBlast => "Caught in a resonance blast!",
            Self::LighthouseBeam => "Caught in the lighthouse beam!",
            Self::Mine => "Stepped on a mine!",
            Self::Bee => "Stung by a bee!",
            Self::Thorn => "Lashed by thorns!",
            Self::Quicksand => "Swallowed by quicksand!",
            Self::Meteor => "Struck by a meteor!",
            Self::Comet => "Struck by a comet!",
            Self::Boulder => "Crushed by a boulder!",
            Self::Rock => "Struck by falling rock!",
            Self::BlackHole => "Pulled into the black hole!",
            Self::Tornado => "Caught by the tornado!",
            Self::Hornet => "Stung by a hornet!",
            Self::Tumbleweed => "Run down by a tumbleweed!",
            Self::Web => "Tangled in the web!",
            Self::Rat => "Bitten by a rat!",
        }
    }

    /// One concrete piece of advice for this cause, used by the
    /// Danger Sense autopsy instead of its generic guess.
    #[must_use]
    pub const fn advice(self) -> &'static str {
        match self {
            Self::Wall => {
                "the wall does not move — turn while two exits remain, not on the last cell"
            },
            Self::Obstacle => {
                "arena blocks are permanent once placed — route around the pocket, not through it"
            },
            Self::OwnBody => {
                "your body is the longest wall on the board — keep a tail-chase exit open before coiling"
            },
            Self::RivalBody | Self::BotBody | Self::HeadOn => {
                "another snake's body is lethal along its whole length — cross behind its tail, never at its head"
            },
            Self::Boss => "the boss kills on contact — strike it with lasers, not with your face",
            Self::Laser
            | Self::Lightning
            | Self::CrossfireBeam
            | Self::PendulumBlade
            | Self::ResonanceBlast
            | Self::LighthouseBeam => {
                "beams and blades telegraph their line — cross the line, never travel along it"
            },
            Self::Mine | Self::Thorn | Self::Web => {
                "that hazard was placed and waiting — the marked cell is never a shortcut"
            },
            Self::Quicksand | Self::BlackHole | Self::Tornado => {
                "sinking and pulling ground punishes lingering — keep moving across it or stay out"
            },
            Self::Meteor | Self::Comet | Self::Boulder | Self::Rock | Self::Tumbleweed => {
                "falling and rolling hazards own their lane — leave the lane before the shadow lands"
            },
            Self::Bee | Self::Hornet | Self::Rat => {
                "small hunters are lethal on contact — give the swarm a wide berth"
            },
        }
    }

    /// Whether this death was a navigation mistake (wall, obstacle,
    /// body) rather than a moving hazard — the autopsy and the
    /// sprint guard treat the two differently.
    #[must_use]
    pub const fn is_navigation(self) -> bool {
        matches!(
            self,
            Self::Wall | Self::Obstacle | Self::OwnBody | Self::RivalBody | Self::BotBody
        )
    }

    /// Recover the cause from a recorded label, for consumers that
    /// only carry the cause string (autopsy, summary, save files).
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        const ALL: [DeathCause; 27] = [
            DeathCause::Wall,
            DeathCause::Obstacle,
            DeathCause::OwnBody,
            DeathCause::RivalBody,
            DeathCause::BotBody,
            DeathCause::HeadOn,
            DeathCause::Boss,
            DeathCause::Laser,
            DeathCause::Lightning,
            DeathCause::CrossfireBeam,
            DeathCause::PendulumBlade,
            DeathCause::ResonanceBlast,
            DeathCause::LighthouseBeam,
            DeathCause::Mine,
            DeathCause::Bee,
            DeathCause::Thorn,
            DeathCause::Quicksand,
            DeathCause::Meteor,
            DeathCause::Comet,
            DeathCause::Boulder,
            DeathCause::Rock,
            DeathCause::BlackHole,
            DeathCause::Tornado,
            DeathCause::Hornet,
            DeathCause::Tumbleweed,
            DeathCause::Web,
            DeathCause::Rat,
        ];
        ALL.into_iter().find(|cause| cause.label() == label)
    }
}
