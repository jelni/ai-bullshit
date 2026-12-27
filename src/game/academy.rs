//! Snake Academy: interactive onboarding for a game that outgrew its
//! help screen.
//!
//! Playtest evidence (2026-12-27) showed the systems layer working
//! hard — in one 1,500-tick autopilot run: 5 contracts completed,
//! arena phase 3 with 44 standing walls, Vex and Moss stealing 27
//! food, 6 banked offers waiting, 57 narration events — while the
//! Help screen still listed eleven static lines ("Arrow Keys /
//! WASD: Move Snake", "P: Pause") and mentioned none of it. The
//! menu catalog is 229 entries; a new player is dropped into all of
//! it at once with no route in, and every vertical system shipped
//! since (banked offers, run director, living arena, ghost rival,
//! contracts, live rivals, expedition, replay, seeds) is invisible
//! until it happens to the player mid-run.
//!
//! The Academy fixes that vertically: nine short lessons played on
//! the real board with the real systems, one system at a time, in
//! the order a run actually introduces them. Each lesson locks a
//! seed (same board every attempt, so practice is practice),
//! suppresses the systems not being taught yet, primes the one that
//! is (a banked merchant offer waiting on `V`, a Feast contract
//! already issued, the arena about to shift, Vex already racing, a
//! slow ghost to beat on splits), and watches a measurable
//! objective from live run state. Clearing a lesson pays coins,
//! awards 1–3 stars against a par tick count and deaths, and
//! unlocks the next; progress persists in `Statistics`
//! (serde-defaulted, old `stats.json` files load unchanged). The
//! graduation lesson turns everything back on at once. Lessons are
//! a front door, not a mode: no new catalog breadth, the existing
//! game taught properly.

use serde::{Deserialize, Serialize};

use super::{
    ContractKind, ContractSnapshot, Game, GameMode, GameState, GhostFrame, GhostRun,
    PendingInterrupt,
};
use crate::color::Color;

/// One Academy lesson. Order is teaching order: each lesson assumes
/// the systems before it and introduces exactly one new idea.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lesson {
    /// Move and eat: the core loop, nothing else on the board.
    FirstBites,
    /// The direction queue: two turns tapped inside one tick both
    /// execute, in order — the difference between a planned
    /// hairpin and a death.
    TurnQueue,
    /// The run director's combo chain: eat again before the window
    /// lapses and the multiplier climbs.
    ComboChain,
    /// Banked offers: merchants and level-ups queue instead of
    /// hijacking the run; open them with `V` when it suits you.
    BankedOffers,
    /// Run contracts: one timed objective at a time, streaks pay.
    RunContract,
    /// The living arena: telegraphed wall patterns rise and the
    /// board reroutes around you.
    LivingArena,
    /// Live rivals: Vex races you for the same food.
    RivalRace,
    /// The ghost rival: your best run's splits are the pace to beat.
    GhostPace,
    /// Everything at once: the graduation run.
    Graduation,
}

/// Static lesson definition: what it teaches, what the coach says,
/// and what counts as done.
#[derive(Clone, Copy, Debug)]
pub struct LessonDef {
    pub lesson: Lesson,
    pub title: &'static str,
    /// The system being taught, named as the HUD names it.
    pub system: &'static str,
    /// Coach lines shown on the lesson card and narrated at start.
    pub coach: [&'static str; 2],
    /// Objective in the player's words.
    pub objective: &'static str,
    /// Objective target in the lesson's own metric (see
    /// [`AcademyRun::observe`]).
    pub target: u32,
    /// Tick par for three stars (with no deaths).
    pub par_ticks: u32,
    /// Coins paid on first clear.
    pub reward_coins: u32,
    /// Locked seed: every attempt is the same board.
    pub seed: u64,
}

impl Lesson {
    pub const ALL: [Self; 9] = [
        Self::FirstBites,
        Self::TurnQueue,
        Self::ComboChain,
        Self::BankedOffers,
        Self::RunContract,
        Self::LivingArena,
        Self::RivalRace,
        Self::GhostPace,
        Self::Graduation,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::FirstBites => 0,
            Self::TurnQueue => 1,
            Self::ComboChain => 2,
            Self::BankedOffers => 3,
            Self::RunContract => 4,
            Self::LivingArena => 5,
            Self::RivalRace => 6,
            Self::GhostPace => 7,
            Self::Graduation => 8,
        }
    }

    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one definition per lesson, kept together")]
    pub const fn def(self) -> LessonDef {
        match self {
            Self::FirstBites => LessonDef {
                lesson: self,
                title: "First Bites",
                system: "Core loop",
                coach: [
                    "Arrows or WASD steer. Eat the food, grow longer,",
                    "and do not bite yourself or the walls.",
                ],
                objective: "Eat 3 food",
                target: 3,
                par_ticks: 300,
                reward_coins: 25,
                seed: 0xACAD_0001,
            },
            Self::TurnQueue => LessonDef {
                lesson: self,
                title: "The Turn Queue",
                system: "Input buffering",
                coach: [
                    "Tap two turns quickly and both are queued: the snake",
                    "executes them in order, one per tick. Plan hairpins.",
                ],
                objective: "Queue 3 buffered double-turns",
                target: 3,
                par_ticks: 400,
                reward_coins: 35,
                seed: 0xACAD_0002,
            },
            Self::ComboChain => LessonDef {
                lesson: self,
                title: "Combo Chain",
                system: "Run director",
                coach: [
                    "Eat again before the combo window lapses and the",
                    "chain climbs: score multiplies, the window shrinks.",
                ],
                objective: "Reach a x3 combo chain",
                target: 3,
                par_ticks: 600,
                reward_coins: 45,
                seed: 0xACAD_0003,
            },
            Self::BankedOffers => LessonDef {
                lesson: self,
                title: "Banked Offers",
                system: "Offers (V)",
                coach: [
                    "Merchants and level-ups no longer hijack your run:",
                    "they bank as offers. A merchant is waiting — press V.",
                ],
                objective: "Open the banked offer with V, then return",
                target: 1,
                par_ticks: 300,
                reward_coins: 50,
                seed: 0xACAD_0004,
            },
            Self::RunContract => LessonDef {
                lesson: self,
                title: "Run Contract",
                system: "Contracts",
                coach: [
                    "One timed contract is always live in the HUD.",
                    "Finish it for coins and XP; streaks pay extra.",
                ],
                objective: "Complete the Feast contract (eat 3)",
                target: 1,
                par_ticks: 600,
                reward_coins: 60,
                seed: 0xACAD_0005,
            },
            Self::LivingArena => LessonDef {
                lesson: self,
                title: "Living Arena",
                system: "Arena shifts",
                coach: [
                    "The arena rebuilds itself as you eat: blinking ghosts",
                    "telegraph walls about to rise. Reroute, do not panic.",
                ],
                objective: "Survive an arena shift, then eat 1 food",
                target: 2,
                par_ticks: 700,
                reward_coins: 75,
                seed: 0xACAD_0006,
            },
            Self::RivalRace => LessonDef {
                lesson: self,
                title: "Rival Race",
                system: "Live rivals",
                coach: [
                    "Vex is already on the board and wants your food.",
                    "Out-eat the rival — or knock it out head-on.",
                ],
                objective: "Eat 5 food (or knock Vex out)",
                target: 5,
                par_ticks: 900,
                reward_coins: 90,
                seed: 0xACAD_0007,
            },
            Self::GhostPace => LessonDef {
                lesson: self,
                title: "Ghost Pace",
                system: "Ghost rival",
                coach: [
                    "The translucent snake is a recorded run racing you.",
                    "Every food is a split: beat the ghost's split ticks.",
                ],
                objective: "Beat the ghost on 2 food splits",
                target: 2,
                par_ticks: 700,
                reward_coins: 100,
                seed: 0xACAD_0008,
            },
            Self::Graduation => LessonDef {
                lesson: self,
                title: "Graduation Run",
                system: "Everything",
                coach: [
                    "Contracts, arena, rivals, offers — all live at once,",
                    "exactly like a real run. Show the board who's boss.",
                ],
                objective: "Eat 10, finish a contract, survive a shift",
                target: 12,
                par_ticks: 1_800,
                reward_coins: 200,
                seed: 0xACAD_0009,
            },
        }
    }
}

/// Persistent Academy progress, stored in `Statistics`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AcademyProgress {
    /// Best stars per lesson (0 = not cleared), in lesson order.
    #[serde(default)]
    pub stars: Vec<u8>,
    /// Best clear ticks per lesson (0 = not cleared).
    #[serde(default)]
    pub best_ticks: Vec<u32>,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub clears: u32,
    /// Set when the graduation lesson is cleared.
    #[serde(default)]
    pub graduated: bool,
}

impl Default for AcademyProgress {
    fn default() -> Self {
        Self {
            stars: vec![0; Lesson::ALL.len()],
            best_ticks: vec![0; Lesson::ALL.len()],
            attempts: 0,
            clears: 0,
            graduated: false,
        }
    }
}

impl AcademyProgress {
    fn ensure_shape(&mut self) {
        if self.stars.len() < Lesson::ALL.len() {
            self.stars.resize(Lesson::ALL.len(), 0);
        }
        if self.best_ticks.len() < Lesson::ALL.len() {
            self.best_ticks.resize(Lesson::ALL.len(), 0);
        }
    }

    #[must_use]
    pub fn stars_for(&self, lesson: Lesson) -> u8 {
        self.stars.get(lesson.index()).copied().unwrap_or(0)
    }

    #[must_use]
    pub fn best_ticks_for(&self, lesson: Lesson) -> u32 {
        self.best_ticks.get(lesson.index()).copied().unwrap_or(0)
    }

    #[must_use]
    pub fn cleared(&self, lesson: Lesson) -> bool {
        self.stars_for(lesson) > 0
    }

    /// Lessons unlock in teaching order; cleared lessons stay open
    /// for star-chasing replays.
    #[must_use]
    pub fn unlocked(&self, lesson: Lesson) -> bool {
        lesson.index() == 0
            || self.cleared(lesson)
            || Lesson::ALL
                .get(lesson.index() - 1)
                .is_some_and(|previous| self.cleared(*previous))
    }

    #[must_use]
    pub fn total_stars(&self) -> u32 {
        self.stars.iter().map(|stars| u32::from(*stars)).sum()
    }

    #[must_use]
    pub fn cleared_count(&self) -> usize {
        Lesson::ALL
            .iter()
            .filter(|lesson| self.cleared(**lesson))
            .count()
    }

    /// First lesson not yet cleared — where the Academy screen
    /// parks its selection.
    #[must_use]
    pub fn next_lesson(&self) -> Lesson {
        Lesson::ALL
            .iter()
            .copied()
            .find(|lesson| !self.cleared(*lesson))
            .unwrap_or(Lesson::Graduation)
    }

    /// Record a clear. Returns true on first clear (full reward);
    /// replays keep the best stars/ticks and pay a token.
    pub fn record_clear(&mut self, lesson: Lesson, stars: u8, ticks: u32) -> bool {
        self.ensure_shape();
        let index = lesson.index();
        let first_clear = self.stars[index] == 0;
        self.stars[index] = self.stars[index].max(stars.clamp(1, 3));
        if self.best_ticks[index] == 0 || ticks < self.best_ticks[index] {
            self.best_ticks[index] = ticks;
        }
        self.clears += 1;
        if lesson == Lesson::Graduation {
            self.graduated = true;
        }
        first_clear
    }

    /// Star rating for a clear: par time with no deaths is three,
    /// double par (or one death) is two, finishing at all is one.
    #[must_use]
    pub const fn stars_for_clear(lesson: Lesson, ticks: u32, deaths: u32) -> u8 {
        let par = lesson.def().par_ticks;
        if ticks <= par && deaths == 0 {
            3
        } else if ticks <= par * 2 && deaths <= 1 {
            2
        } else {
            1
        }
    }
}

/// Live run state the Academy objective reads each tick. A plain
/// snapshot so objective logic is testable without a whole game.
#[derive(Clone, Copy, Debug, Default)]
pub struct AcademySnapshot {
    pub food: u32,
    pub best_chain: u32,
    pub contracts_completed: u32,
    pub arena_shifts: u32,
    pub rival_knockouts: u32,
    /// Ghost splits recorded so far this run.
    pub ghost_splits: u32,
    /// Whether the most recent ghost split was ahead.
    pub ghost_last_ahead: Option<bool>,
    pub deaths: u32,
    pub game_over: bool,
}

/// What one Academy tick decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcademyEvent {
    /// Progress moved (value is the new progress).
    Progress(u32),
    Completed,
    Failed,
}

/// The lesson currently being played (session state on `Game`,
/// deliberately not persisted — like banked offers, a saved game
/// never resurrects a half-taught lesson).
#[derive(Clone, Debug, Default)]
pub struct AcademyRun {
    /// Lesson-card selection on the Academy screen.
    pub selection: usize,
    pub active: Option<Lesson>,
    /// Ticks spent in the active lesson.
    pub ticks: u32,
    /// Objective progress in the lesson's metric.
    pub progress: u32,
    /// Result banner for the Academy screen (clear, fail, locked…).
    pub last_result: Option<String>,
    // Baselines captured at lesson start, so objectives measure
    // what the player did in the lesson, not before it.
    deaths_start: u32,
    contracts_start: u32,
    shifts_start: u32,
    knockouts_start: u32,
    /// Food count when the arena first shifted (Living Arena).
    food_at_shift: Option<u32>,
    /// Buffered double-turns queued this lesson (Turn Queue).
    pub buffered_turns: u32,
    /// Banked offers opened this lesson (Banked Offers).
    pub offers_opened: u32,
    /// Ghost splits beaten this lesson (Ghost Pace).
    ahead_splits: u32,
    ghost_splits_seen: u32,
}

impl AcademyRun {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// HUD fragment, e.g. `Academy 3/9 Combo Chain 2/3`.
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        let lesson = self.active?;
        let def = lesson.def();
        Some(format!(
            "Academy {}/{} {} {}/{}",
            lesson.index() + 1,
            Lesson::ALL.len(),
            def.title,
            self.progress.min(def.target),
            def.target
        ))
    }

    const fn begin(&mut self, lesson: Lesson, snapshot: AcademySnapshot) {
        self.active = Some(lesson);
        self.selection = lesson.index();
        self.ticks = 0;
        self.progress = 0;
        self.deaths_start = snapshot.deaths;
        self.contracts_start = snapshot.contracts_completed;
        self.shifts_start = snapshot.arena_shifts;
        self.knockouts_start = snapshot.rival_knockouts;
        self.food_at_shift = None;
        self.buffered_turns = 0;
        self.offers_opened = 0;
        self.ahead_splits = 0;
        self.ghost_splits_seen = snapshot.ghost_splits;
    }

    /// Deaths inside the active lesson.
    #[must_use]
    pub const fn deaths(&self, snapshot: AcademySnapshot) -> u32 {
        snapshot.deaths.saturating_sub(self.deaths_start)
    }

    /// Advance the active lesson by one tick against live state.
    pub fn observe(&mut self, snapshot: AcademySnapshot) -> Option<AcademyEvent> {
        let lesson = self.active?;
        self.ticks += 1;
        if snapshot.game_over {
            return Some(AcademyEvent::Failed);
        }
        // Count newly beaten ghost splits exactly once each.
        if snapshot.ghost_splits > self.ghost_splits_seen {
            if snapshot.ghost_last_ahead == Some(true) {
                self.ahead_splits += snapshot.ghost_splits - self.ghost_splits_seen;
            }
            self.ghost_splits_seen = snapshot.ghost_splits;
        }
        let shifts = snapshot.arena_shifts.saturating_sub(self.shifts_start);
        if shifts > 0 && self.food_at_shift.is_none() {
            self.food_at_shift = Some(snapshot.food);
        }
        let progress = match lesson {
            Lesson::FirstBites | Lesson::RivalRace => {
                let knockouts = snapshot
                    .rival_knockouts
                    .saturating_sub(self.knockouts_start);
                if lesson == Lesson::RivalRace && knockouts > 0 {
                    lesson.def().target
                } else {
                    snapshot.food
                }
            },
            Lesson::TurnQueue => self.buffered_turns,
            Lesson::ComboChain => snapshot.best_chain,
            Lesson::BankedOffers => self.offers_opened,
            Lesson::RunContract => snapshot
                .contracts_completed
                .saturating_sub(self.contracts_start),
            Lesson::LivingArena => {
                let ate_after_shift = self
                    .food_at_shift
                    .is_some_and(|food| snapshot.food > food);
                u32::from(shifts > 0) + u32::from(ate_after_shift)
            },
            Lesson::GhostPace => self.ahead_splits,
            Lesson::Graduation => {
                snapshot.food.min(10)
                    + snapshot
                        .contracts_completed
                        .saturating_sub(self.contracts_start)
                        .min(1)
                    + shifts.min(1)
            },
        };
        let moved = progress > self.progress;
        self.progress = self.progress.max(progress);
        if self.progress >= lesson.def().target {
            Some(AcademyEvent::Completed)
        } else if moved {
            Some(AcademyEvent::Progress(self.progress))
        } else {
            None
        }
    }

    /// Academy screen lines, shared by terminal and web renderers.
    #[must_use]
    pub fn screen_lines(&self, progress: &AcademyProgress) -> Vec<String> {
        let mut lines = vec![format!(
            "SNAKE ACADEMY — {}/{} lessons, {}/{} stars{}",
            progress.cleared_count(),
            Lesson::ALL.len(),
            progress.total_stars(),
            Lesson::ALL.len() * 3,
            if progress.graduated {
                " — GRADUATED"
            } else {
                ""
            }
        )];
        if let Some(result) = &self.last_result {
            lines.push(result.clone());
        }
        for lesson in Lesson::ALL {
            let def = lesson.def();
            let marker = if lesson.index() == self.selection {
                ">"
            } else {
                " "
            };
            let stars = progress.stars_for(lesson);
            let star_text: String = (0..3)
                .map(|i| if i < stars { '★' } else { '☆' })
                .collect();
            let status = if !progress.unlocked(lesson) {
                "locked".to_string()
            } else if stars > 0 {
                format!("best {}t", progress.best_ticks_for(lesson))
            } else {
                format!("{} coins", def.reward_coins)
            };
            lines.push(format!(
                "{marker} {}. {:<16} {:<15} {star_text} {status}",
                lesson.index() + 1,
                def.title,
                def.system
            ));
        }
        if let Some(lesson) = Lesson::ALL.get(self.selection) {
            let def = lesson.def();
            lines.push(String::new());
            lines.push(format!("{} — {}", def.title, def.objective));
            lines.push(def.coach[0].to_string());
            lines.push(def.coach[1].to_string());
            lines.push(format!(
                "Par {}t for ★★★ · seed locked, same board every try",
                def.par_ticks
            ));
        }
        lines.push("Up/Down: choose   Enter: start lesson   Q: menu".to_string());
        lines
    }
}

/// One Academy-screen input, frontend-agnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcademyInput {
    Previous,
    Next,
    Activate,
    Back,
}

/// The slow teaching ghost for Ghost Pace: a recorded run sweeping
/// the lower board, eating every 150 ticks, so a new player beats
/// its splits by simply playing.
fn teaching_ghost(width: u16, height: u16) -> GhostRun {
    let mut frames = Vec::new();
    let lane_y = height.saturating_sub(4).max(2);
    for tick in 0..600u32 {
        let span = u32::from(width.saturating_sub(8)).max(1);
        let step = tick % (span * 2);
        let x = if step < span {
            4 + step
        } else {
            4 + (span * 2 - step)
        };
        frames.push(GhostFrame(
            u16::try_from(x).unwrap_or(4),
            lane_y,
            u16::try_from(5 + tick / 60).unwrap_or(15),
            tick / 3,
            tick / 150,
        ));
    }
    GhostRun {
        mode: GameMode::SinglePlayer,
        width,
        height,
        score: 200,
        food: 4,
        ticks: 600,
        frames,
        splits: vec![150, 300, 450, 600],
    }
}

impl Game {
    fn academy_snapshot(&self) -> AcademySnapshot {
        AcademySnapshot {
            food: self.food_eaten_session,
            best_chain: self.director.combo.best_chain,
            contracts_completed: self.contracts.completed,
            arena_shifts: self.arena.shifts,
            rival_knockouts: self.rivals.knockouts,
            ghost_splits: u32::try_from(self.ghost.splits.len()).unwrap_or(u32::MAX),
            ghost_last_ahead: self.ghost.last_split.map(super::GhostSplit::ahead),
            deaths: self.director.deaths,
            game_over: self.state == GameState::GameOver,
        }
    }

    /// Open the Academy screen, selection parked on the next
    /// uncleared lesson.
    pub fn open_academy(&mut self) {
        self.academy.selection = self.stats.academy.next_lesson().index();
        self.state = GameState::Academy;
        self.emit_audio(crate::audio::AudioEvent::UiSelect);
    }

    /// Handle one Academy-screen input.
    pub fn handle_academy_input(&mut self, input: AcademyInput) {
        match input {
            AcademyInput::Previous => {
                self.academy.selection = if self.academy.selection == 0 {
                    Lesson::ALL.len() - 1
                } else {
                    self.academy.selection - 1
                };
                self.emit_audio(crate::audio::AudioEvent::UiMove);
            },
            AcademyInput::Next => {
                self.academy.selection = (self.academy.selection + 1) % Lesson::ALL.len();
                self.emit_audio(crate::audio::AudioEvent::UiMove);
            },
            AcademyInput::Activate => {
                if let Some(lesson) = Lesson::ALL.get(self.academy.selection).copied() {
                    if self.stats.academy.unlocked(lesson) {
                        self.start_lesson(lesson);
                    } else {
                        self.academy.last_result = Some(format!(
                            "{} is locked — clear the lesson before it first.",
                            lesson.def().title
                        ));
                        self.emit_audio(crate::audio::AudioEvent::UiBack);
                    }
                }
            },
            AcademyInput::Back => {
                self.state = GameState::Menu;
                self.emit_audio(crate::audio::AudioEvent::UiBack);
            },
        }
    }

    /// Start a lesson: a real `SinglePlayer` run on the lesson's
    /// locked seed, with not-yet-taught systems suppressed and the
    /// taught system primed so it shows up immediately instead of
    /// whenever the run feels like it.
    pub fn start_lesson(&mut self, lesson: Lesson) {
        let def = lesson.def();
        self.mode = GameMode::SinglePlayer;
        self.set_run_seed(def.seed);
        self.reset();
        self.lives = self.lives.max(3);
        self.stats.academy.attempts += 1;

        // Suppress what has not been taught yet. The arena simply
        // never shifts, contracts never issue, rivals never enter,
        // and no stored ghost races the lesson.
        let taught = lesson.index();
        if taught < Lesson::LivingArena.index() {
            self.arena.next_phase_food = u32::MAX;
        }
        if taught < Lesson::RunContract.index() {
            self.contracts.cooldown_ticks = u32::MAX;
        }
        self.rivals.suppressed = taught < Lesson::RivalRace.index();
        if lesson != Lesson::GhostPace {
            self.ghost
                .begin(GameMode::SinglePlayer, self.width, self.height, None);
        }

        // Prime the system being taught.
        match lesson {
            Lesson::BankedOffers => {
                self.queue_interrupt(PendingInterrupt::MerchantVisit);
            },
            Lesson::RunContract | Lesson::Graduation => {
                let snapshot = ContractSnapshot {
                    food: self.food_eaten_session,
                    chain: self.director.combo.chain,
                    length: u32::try_from(self.snake.body.len()).unwrap_or(0),
                    arena_phase: self.arena.phase,
                    deaths: self.director.deaths,
                    head: self.snake.head(),
                };
                self.contracts.issue(ContractKind::Feast, snapshot, None);
                if let Some(contract) = &mut self.contracts.active {
                    contract.target = if lesson == Lesson::RunContract { 3 } else { 5 };
                    contract.deadline_ticks = 900;
                }
                if lesson == Lesson::Graduation {
                    self.arena.next_phase_food = 6;
                }
            },
            Lesson::LivingArena => {
                self.arena.next_phase_food = 2;
            },
            Lesson::RivalRace => {
                self.rivals.prime_entries(4);
            },
            Lesson::GhostPace => {
                let ghost = teaching_ghost(self.width, self.height);
                self.ghost.begin(
                    GameMode::SinglePlayer,
                    self.width,
                    self.height,
                    Some(ghost),
                );
            },
            Lesson::FirstBites | Lesson::TurnQueue | Lesson::ComboChain => {},
        }

        let snapshot = self.academy_snapshot();
        self.academy.begin(lesson, snapshot);
        self.academy.last_result = None;
        self.state = GameState::Playing;
        self.emit_audio(crate::audio::AudioEvent::LessonStart);
        self.spawn_floating_text(
            f32::from(self.width) / 2.0,
            f32::from(self.height) / 3.0,
            format!("LESSON {}: {}", lesson.index() + 1, def.title.to_uppercase()),
            Color::Cyan,
        );
        self.chat_log.push_back((
            format!("Academy: {} — {}", def.title, def.objective),
            Color::Cyan,
        ));
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Academy,
            format!(
                "Lesson {}: {}. {} {}",
                lesson.index() + 1,
                def.title,
                def.objective,
                def.coach[0]
            ),
        );
    }

    /// Leave the active lesson and return to the Academy screen.
    pub fn abandon_lesson(&mut self) {
        if let Some(lesson) = self.academy.active.take() {
            self.academy.last_result = Some(format!(
                "Left {} early — progress is kept, try again any time.",
                lesson.def().title
            ));
            self.academy.selection = lesson.index();
        }
        self.state = GameState::Academy;
        self.emit_audio(crate::audio::AudioEvent::UiBack);
    }

    /// A buffered double-turn was queued (see `handle_input`).
    pub fn note_buffered_turn(&mut self) {
        if self.academy.active == Some(Lesson::TurnQueue) {
            self.academy.buffered_turns += 1;
        }
    }

    /// A banked offer was opened (see `open_next_interrupt`).
    pub const fn note_offer_opened(&mut self) {
        if self.academy.is_active() {
            self.academy.offers_opened += 1;
        }
    }

    /// Per-tick Academy hook, called at the end of `Game::update`.
    /// Completion pays out and returns to the Academy screen;
    /// running out of lives fails the lesson the same way instead
    /// of showing the generic game-over card.
    pub fn update_academy(&mut self) {
        let Some(lesson) = self.academy.active else {
            return;
        };
        if !matches!(self.state, GameState::Playing | GameState::GameOver) {
            return;
        }
        let snapshot = self.academy_snapshot();
        match self.academy.observe(snapshot) {
            Some(AcademyEvent::Progress(progress)) => {
                let def = lesson.def();
                self.spawn_floating_text(
                    f32::from(self.width) / 2.0,
                    f32::from(self.height) / 3.0,
                    format!("{progress}/{} — {}", def.target, def.objective),
                    Color::Cyan,
                );
            },
            Some(AcademyEvent::Completed) => self.complete_lesson(lesson, snapshot),
            Some(AcademyEvent::Failed) => {
                self.academy.active = None;
                self.academy.selection = lesson.index();
                self.academy.last_result = Some(format!(
                    "{} failed at {}/{} — same seed, same board. Run it back.",
                    lesson.def().title,
                    self.academy.progress,
                    lesson.def().target
                ));
                self.state = GameState::Academy;
                self.announcer.push(
                    self.tick_counter,
                    crate::accessibility::AnnouncementKind::Academy,
                    format!("Lesson failed: {}", lesson.def().title),
                );
                self.save_stats();
            },
            None => {},
        }
    }

    fn complete_lesson(&mut self, lesson: Lesson, snapshot: AcademySnapshot) {
        let def = lesson.def();
        let ticks = self.academy.ticks;
        let deaths = self.academy.deaths(snapshot);
        let stars = AcademyProgress::stars_for_clear(lesson, ticks, deaths);
        let first_clear = self.stats.academy.record_clear(lesson, stars, ticks);
        let coins = if first_clear { def.reward_coins } else { 10 };
        self.stats.coins = self.stats.coins.saturating_add(coins);
        self.academy.active = None;
        self.academy.selection = self.stats.academy.next_lesson().index();
        let star_text: String = (0..3)
            .map(|i| if i < stars { '★' } else { '☆' })
            .collect();
        self.academy.last_result = Some(if lesson == Lesson::Graduation {
            format!(
                "GRADUATED {star_text} in {ticks}t — +{coins} coins. The whole board is yours."
            )
        } else {
            format!(
                "{} cleared {star_text} in {ticks}t — +{coins} coins. Next lesson unlocked.",
                def.title
            )
        });
        self.state = GameState::Academy;
        self.emit_audio(crate::audio::AudioEvent::LessonComplete { stars });
        let head = self.snake.head();
        self.particles.contract_confetti(
            f32::from(head.x),
            f32::from(head.y),
            u32::from(stars) * 2,
        );
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Academy,
            format!("Lesson cleared: {} {star_text}", def.title),
        );
        self.save_stats();
    }
}
