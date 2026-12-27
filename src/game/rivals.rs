//! Live Rivals: AI snakes race you for the same food, in every
//! supported mode.
//!
//! Playtest evidence (2026-12-27, headless autopilot, 40x20 Normal)
//! showed the board still fundamentally solo: the ghost is a replay,
//! contracts are a checklist, the arena is architecture — nothing on
//! the board *wants* what you want. `SinglePlayer` runs ended at
//! 411/2480/885 ticks with longest food gaps of 64/209/85 ticks, and
//! during those gaps the food simply sat there waiting. There was no
//! moment where routing slowly cost you anything.
//!
//! Live Rivals fix that vertically. As a run deepens, named AI snakes
//! enter the arena and race you for the same food:
//!
//! - **Vex** (greedy) enters at 4 food: shortest-path BFS straight at
//!   the food, two moves in five ticks, faster as you eat more.
//! - **Moss** (cautious) enters at 16 food: slower, but only takes a
//!   route whose flood-filled escape space can hold its whole body
//!   twice over; otherwise it picks the roomiest survival move.
//! - **Rook** (hunter) enters at 40 food: prefers bonus food, and
//!   routes with a danger cost around your head, because running
//!   head-on into you knocks a rival out.
//!
//! Rivals grow when they eat, keep their own score, die when they box
//! themselves in, pay you a coin bounty when they go down, and return
//! after a cooldown at reduced length. Their bodies are racers, not
//! hazards — you may pass through them (a hundred authored modes keep
//! their fairness), but head-on contact is a knockout, which makes
//! intercepting a rival's head real counterplay. The HUD always shows
//! the food race (`Rivals Vex 7 · Moss 3 (you 9)`), and the game-over
//! card reports who stole what.
//!
//! The director is self-contained: `Game` feeds it the board each
//! tick and applies the events it returns (food respawn, bounty,
//! particles, narration). It runs on a private xorshift stream and
//! never consumes `Game::rng`, so seeded mode spawns are untouched.

use std::collections::{HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use super::GameMode;
use crate::color::Color;
use crate::snake::{Direction, Point};

/// Player food at which each rival enters, in entry order.
pub const ENTRY_FOOD: [u32; 3] = [4, 16, 40];
/// Ticks a downed rival stays out before returning.
pub const RESPAWN_TICKS: u32 = 180;
/// Rival bodies never grow past this; extra food only scores.
pub const MAX_RIVAL_LENGTH: usize = 60;
/// Boards smaller than this have no room for a fair race.
pub const MIN_BOARD_WIDTH: u16 = 24;
/// See [`MIN_BOARD_WIDTH`].
pub const MIN_BOARD_HEIGHT: u16 = 14;
/// A rival never spawns closer than this (Manhattan) to your head.
pub const SPAWN_HEAD_CLEARANCE: u16 = 10;

/// How a rival thinks. One of each races you; entry order is the
/// declaration order here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RivalPersonality {
    /// Shortest path to food, no safety check. Fast, mortal.
    Greedy,
    /// Food only via routes with proven escape space. Slow, durable.
    Cautious,
    /// Bonus food first; danger-cost routing around your head.
    Hunter,
}

impl RivalPersonality {
    pub const ALL: [Self; 3] = [Self::Greedy, Self::Cautious, Self::Hunter];

    /// The rival's name, as shown on the HUD and in narration.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Greedy => "Vex",
            Self::Cautious => "Moss",
            Self::Hunter => "Rook",
        }
    }

    /// One-line description for docs and the game-over card.
    #[must_use]
    pub const fn trait_line(self) -> &'static str {
        match self {
            Self::Greedy => "greedy sprinter",
            Self::Cautious => "cautious survivor",
            Self::Hunter => "bonus hunter",
        }
    }

    /// Body glyph in the terminal renderer (head is directional).
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Greedy => 'V',
            Self::Cautious => 'M',
            Self::Hunter => 'R',
        }
    }

    /// Legacy color for terminal glyphs and particles.
    #[must_use]
    pub const fn color(self) -> Color {
        match self {
            Self::Greedy => Color::Magenta,
            Self::Cautious => Color::Blue,
            Self::Hunter => Color::DarkYellow,
        }
    }

    /// Truecolor body color for web/screenshot renderers.
    #[must_use]
    pub const fn rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Greedy => (255, 80, 220),
            Self::Cautious => (80, 140, 255),
            Self::Hunter => (255, 170, 40),
        }
    }

    /// Moves per period at speed tier 0/1/2 (tier rises with your
    /// food, so the race tightens as the run deepens). Every rival
    /// is always slower than you — playtest showed a 2-in-3-ticks
    /// the pack stealing ~35% of all food from a perfect autopilot;
    /// the race should pressure your
    /// routing, not halve your income.
    #[must_use]
    pub const fn pace(self, tier: u32) -> (u32, u32) {
        match (self, tier) {
            (Self::Greedy, 0) | (Self::Cautious | Self::Hunter, 1) => (2, 5),
            (Self::Greedy, 1) | (Self::Cautious | Self::Hunter, 2..) => (1, 2),
            (Self::Greedy, _) => (2, 3),
            (Self::Cautious | Self::Hunter, 0) => (1, 3),
        }
    }
}

/// One AI racer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rival {
    pub personality: RivalPersonality,
    pub body: VecDeque<Point>,
    pub direction: Direction,
    /// Food this rival has taken this run (kept across knockouts).
    pub food_eaten: u32,
    pub bonus_eaten: u32,
    pub score: u32,
    pub alive: bool,
    /// Ticks until return, while down.
    pub respawn_ticks: u32,
    /// Pace phase counter; moves when `phase % period < moves`.
    pub phase: u32,
    pub moves_made: u32,
    /// Current routing target (food or bonus), for renderers/debug.
    pub target: Option<Point>,
}

impl Rival {
    const fn new(personality: RivalPersonality, body: VecDeque<Point>, direction: Direction) -> Self {
        Self {
            personality,
            body,
            direction,
            food_eaten: 0,
            bonus_eaten: 0,
            score: 0,
            alive: true,
            respawn_ticks: 0,
            phase: 0,
            moves_made: 0,
            target: None,
        }
    }

    #[must_use]
    pub fn head(&self) -> Option<Point> {
        self.body.front().copied()
    }

    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        self.body.contains(&point)
    }

    /// Coin bounty paid to the player when this rival goes down.
    #[must_use]
    pub const fn bounty(&self) -> u32 {
        10 + self.food_eaten * 2 + self.bonus_eaten * 5
    }
}

/// What happened on a rival tick; `Game` applies the consequences
/// (food respawn, bounty coins, particles, sound, narration).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RivalEvent {
    /// A rival entered the arena for the first time.
    Entered {
        personality: RivalPersonality,
        at: Point,
    },
    /// A rival returned after a knockout/death cooldown.
    Returned {
        personality: RivalPersonality,
        at: Point,
    },
    /// A rival ate the food you were routing for.
    StoleFood {
        personality: RivalPersonality,
        at: Point,
        rival_food: u32,
    },
    /// A rival ate the bonus food.
    StoleBonus {
        personality: RivalPersonality,
        at: Point,
    },
    /// A rival went down: boxed itself in, or met your head.
    Down {
        personality: RivalPersonality,
        at: Point,
        bounty: u32,
        knocked_out: bool,
    },
    /// The food-race lead changed hands.
    LeadChanged { rival_leading: bool },
}

/// Per-run rival state. Owned by `Game`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RivalDirector {
    pub rivals: Vec<Rival>,
    pub entered_total: u32,
    pub food_stolen: u32,
    pub bonus_stolen: u32,
    pub knockouts: u32,
    pub deaths: u32,
    pub bounties_paid: u32,
    pub lead_changes: u32,
    /// Entry thresholds are treated as already met up to this food
    /// count (expedition Elite/Boss nodes field the pack at once).
    #[serde(default)]
    pub entry_food_floor: u32,
    /// Academy suppression: rivals never enter while a lesson is
    /// teaching something else (see `academy.rs`).
    #[serde(default)]
    pub suppressed: bool,
    rival_leading: bool,
    rng_state: u64,
}

impl Default for RivalDirector {
    fn default() -> Self {
        Self {
            rivals: Vec::new(),
            entered_total: 0,
            food_stolen: 0,
            bonus_stolen: 0,
            knockouts: 0,
            deaths: 0,
            bounties_paid: 0,
            lead_changes: 0,
            entry_food_floor: 0,
            suppressed: false,
            rival_leading: false,
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

/// Board snapshot for one rival tick. Borrowed, so a tick allocates
/// only its pathfinding scratch.
pub struct RivalBoard<'a> {
    pub width: u16,
    pub height: u16,
    pub wrap_mode: bool,
    pub obstacles: &'a HashSet<Point>,
    pub player_body: &'a VecDeque<Point>,
    pub food: Point,
    pub bonus_food: Option<Point>,
    pub player_food: u32,
}

impl RivalDirector {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Field every rival whose entry threshold is at or below
    /// `food_floor` immediately, regardless of player food. Used by
    /// expedition Elite/Boss nodes, whose boards are too short to
    /// wait for the usual thresholds.
    pub fn prime_entries(&mut self, food_floor: u32) {
        self.entry_food_floor = self.entry_food_floor.max(food_floor);
    }

    /// Modes with their own opponents/architecture keep them; every
    /// other mode gets the race (same gate as the living arena).
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        super::ArenaDirector::mode_supported(mode)
    }

    /// Speed tier from your food: the race tightens as you deepen.
    #[must_use]
    pub const fn speed_tier(player_food: u32) -> u32 {
        match player_food {
            0..=29 => 0,
            30..=74 => 1,
            _ => 2,
        }
    }

    #[must_use]
    pub fn alive_count(&self) -> usize {
        self.rivals.iter().filter(|r| r.alive).count()
    }

    /// Best rival food count, for the race readout.
    #[must_use]
    pub fn best_rival_food(&self) -> u32 {
        self.rivals.iter().map(|r| r.food_eaten).max().unwrap_or(0)
    }

    /// HUD fragment, e.g. `Rivals Vex 7 · Moss 3 (you 9)`, or
    /// `RIVAL LEADS Vex 12 (you 9)` when a rival is ahead on food.
    #[must_use]
    pub fn hud_label(&self, player_food: u32) -> Option<String> {
        if self.rivals.is_empty() {
            return None;
        }
        let leader = self.rivals.iter().max_by_key(|r| r.food_eaten)?;
        if leader.food_eaten > player_food {
            return Some(format!(
                "RIVAL LEADS {} {} (you {player_food})",
                leader.personality.name(),
                leader.food_eaten
            ));
        }
        let parts: Vec<String> = self
            .rivals
            .iter()
            .map(|r| {
                if r.alive {
                    format!("{} {}", r.personality.name(), r.food_eaten)
                } else {
                    format!("{} {} (down)", r.personality.name(), r.food_eaten)
                }
            })
            .collect();
        Some(format!("Rivals {} (you {player_food})", parts.join(" · ")))
    }

    /// Game-over recap lines.
    #[must_use]
    pub fn summary_lines(&self, player_food: u32) -> Vec<String> {
        if self.rivals.is_empty() {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "Food race: you {player_food} · stolen {} · knockouts {} · bounties {}c",
            self.food_stolen, self.knockouts, self.bounties_paid
        )];
        for rival in &self.rivals {
            lines.push(format!(
                "{} ({}): {} food, {} bonus, {} pts",
                rival.personality.name(),
                rival.personality.trait_line(),
                rival.food_eaten,
                rival.bonus_eaten,
                rival.score
            ));
        }
        lines
    }

    const fn next_below(&mut self, bound: u64) -> u64 {
        let mut x = if self.rng_state == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            self.rng_state
        };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        if bound == 0 { 0 } else { x % bound }
    }

    /// Advance every rival one tick: entries, returns, head-on
    /// knockouts, routing, eating, deaths, and the lead readout.
    pub fn tick(&mut self, board: &RivalBoard<'_>) -> Vec<RivalEvent> {
        let mut events = Vec::new();
        if board.width < MIN_BOARD_WIDTH || board.height < MIN_BOARD_HEIGHT {
            return events;
        }
        self.enter_due_rivals(board, &mut events);

        // Head-on contact knocks a rival out — checked before it
        // moves, so intercepting the head cell always counts.
        if let Some(player_head) = board.player_body.front().copied() {
            for index in 0..self.rivals.len() {
                if self.rivals[index].alive && self.rivals[index].head() == Some(player_head) {
                    self.down(index, player_head, true, &mut events);
                }
            }
        }

        let tier = Self::speed_tier(board.player_food.max(self.entry_food_floor));
        for index in 0..self.rivals.len() {
            if !self.rivals[index].alive {
                self.tick_respawn(index, board, &mut events);
                continue;
            }
            self.rivals[index].phase = self.rivals[index].phase.wrapping_add(1);
            let (moves, period) = self.rivals[index].personality.pace(tier);
            if self.rivals[index].phase % period >= moves {
                continue;
            }
            self.move_rival(index, board, &mut events);
        }

        let leading = self.best_rival_food() > board.player_food;
        if leading != self.rival_leading {
            self.rival_leading = leading;
            self.lead_changes += 1;
            events.push(RivalEvent::LeadChanged {
                rival_leading: leading,
            });
        }
        events
    }

    fn enter_due_rivals(&mut self, board: &RivalBoard<'_>, events: &mut Vec<RivalEvent>) {
        for (slot, personality) in RivalPersonality::ALL.into_iter().enumerate() {
            if board.player_food.max(self.entry_food_floor) < ENTRY_FOOD[slot]
                || self.rivals.iter().any(|r| r.personality == personality)
            {
                continue;
            }
            if let Some((body, direction)) = self.find_spawn(board, 5) {
                let at = body.front().copied().unwrap_or(board.food);
                self.rivals.push(Rival::new(personality, body, direction));
                self.entered_total += 1;
                events.push(RivalEvent::Entered { personality, at });
            }
        }
    }

    fn tick_respawn(&mut self, index: usize, board: &RivalBoard<'_>, events: &mut Vec<RivalEvent>) {
        if self.rivals[index].respawn_ticks > 0 {
            self.rivals[index].respawn_ticks -= 1;
            return;
        }
        // Return shorter than it fell, but never trivial.
        let length = usize::try_from(5 + self.rivals[index].food_eaten / 3)
            .unwrap_or(5)
            .clamp(5, 12);
        if let Some((body, direction)) = self.find_spawn(board, length) {
            let at = body.front().copied().unwrap_or(board.food);
            let rival = &mut self.rivals[index];
            rival.body = body;
            rival.direction = direction;
            rival.alive = true;
            rival.phase = 0;
            rival.target = None;
            events.push(RivalEvent::Returned {
                personality: rival.personality,
                at,
            });
        } else {
            // Board too crowded right now; try again shortly.
            self.rivals[index].respawn_ticks = 30;
        }
    }

    fn down(
        &mut self,
        index: usize,
        at: Point,
        knocked_out: bool,
        events: &mut Vec<RivalEvent>,
    ) {
        let rival = &mut self.rivals[index];
        rival.alive = false;
        rival.respawn_ticks = RESPAWN_TICKS;
        rival.target = None;
        let bounty = rival.bounty();
        let personality = rival.personality;
        rival.body.clear();
        self.bounties_paid = self.bounties_paid.saturating_add(bounty);
        if knocked_out {
            self.knockouts += 1;
        } else {
            self.deaths += 1;
        }
        events.push(RivalEvent::Down {
            personality,
            at,
            bounty,
            knocked_out,
        });
    }

    fn move_rival(&mut self, index: usize, board: &RivalBoard<'_>, events: &mut Vec<RivalEvent>) {
        let Some(head) = self.rivals[index].head() else {
            return;
        };
        let personality = self.rivals[index].personality;
        let target = match personality {
            RivalPersonality::Hunter => board.bonus_food.unwrap_or(board.food),
            _ => board.food,
        };
        self.rivals[index].target = Some(target);

        let blocked = self.blocked_cells(index, board);
        let next = self.choose_step(index, board, &blocked, target);
        let Some((next, direction)) = next else {
            // Boxed in: the board wins this one.
            self.down(index, head, false, events);
            return;
        };

        // Running into your head is a knockout, whoever moved.
        if board.player_body.front().copied() == Some(next) {
            self.down(index, next, true, events);
            return;
        }

        let eats_food = next == board.food;
        let eats_bonus = board.bonus_food == Some(next);
        let rival = &mut self.rivals[index];
        rival.direction = direction;
        rival.moves_made += 1;
        rival.body.push_front(next);
        if eats_food {
            rival.food_eaten += 1;
            rival.score += 10;
        }
        if eats_bonus {
            rival.bonus_eaten += 1;
            rival.score += 30;
        }
        let grow = (eats_food || eats_bonus) && rival.body.len() <= MAX_RIVAL_LENGTH;
        if !grow {
            rival.body.pop_back();
        }
        if eats_food {
            self.food_stolen += 1;
            events.push(RivalEvent::StoleFood {
                personality,
                at: next,
                rival_food: self.rivals[index].food_eaten,
            });
        }
        if eats_bonus {
            self.bonus_stolen += 1;
            events.push(RivalEvent::StoleBonus {
                personality,
                at: next,
            });
        }
    }

    /// Cells a rival may not enter: obstacles, your body, every
    /// rival body (tails excluded — they vacate), and your head's
    /// cell is handled as a knockout rather than a wall.
    fn blocked_cells(&self, index: usize, board: &RivalBoard<'_>) -> HashSet<Point> {
        let mut blocked: HashSet<Point> = board.obstacles.clone();
        for (i, part) in board.player_body.iter().enumerate() {
            if i + 1 < board.player_body.len() {
                blocked.insert(*part);
            }
        }
        for (other, rival) in self.rivals.iter().enumerate() {
            if !rival.alive {
                continue;
            }
            let _ = other;
            for (i, part) in rival.body.iter().enumerate() {
                if i + 1 < rival.body.len() {
                    blocked.insert(*part);
                }
            }
        }
        if let Some(head) = self.rivals[index].head() {
            blocked.remove(&head);
        }
        blocked
    }

    fn choose_step(
        &self,
        index: usize,
        board: &RivalBoard<'_>,
        blocked: &HashSet<Point>,
        target: Point,
    ) -> Option<(Point, Direction)> {
        let rival = &self.rivals[index];
        let head = rival.head()?;
        let player_head = board.player_body.front().copied();
        let danger = |p: Point| -> u32 {
            if rival.personality != RivalPersonality::Hunter {
                return 0;
            }
            match player_head {
                Some(ph) if manhattan(p, ph) <= 2 => 6,
                _ => 0,
            }
        };
        let path_step = shortest_step(board, blocked, head, target, &danger);
        match rival.personality {
            RivalPersonality::Cautious => {
                if let Some(step) = path_step {
                    let room = reachable(board, blocked, step.0, 400);
                    if room >= rival.body.len() * 2 + 6 {
                        return Some(step);
                    }
                }
                self.safest_step(index, board, blocked, target)
            },
            _ => path_step.or_else(|| self.safest_step(index, board, blocked, target)),
        }
    }

    /// Survival move: the enterable neighbor with the most reachable
    /// room, tie-broken toward the target. `None` means boxed in.
    fn safest_step(
        &self,
        index: usize,
        board: &RivalBoard<'_>,
        blocked: &HashSet<Point>,
        target: Point,
    ) -> Option<(Point, Direction)> {
        let head = self.rivals[index].head()?;
        let mut best: Option<(usize, u32, Point, Direction)> = None;
        for (next, direction) in neighbors(board, head) {
            if blocked.contains(&next) {
                continue;
            }
            let room = reachable(board, blocked, next, 400);
            let dist = u32::from(manhattan(next, target));
            let better = match best {
                None => true,
                Some((best_room, best_dist, _, _)) => {
                    room > best_room || (room == best_room && dist < best_dist)
                },
            };
            if better {
                best = Some((room, dist, next, direction));
            }
        }
        best.map(|(_, _, next, direction)| (next, direction))
    }

    /// Find a fair spawn: sampled on the private stream, scored by
    /// distance from your head and the food, body trailing straight
    /// behind the entry direction with every cell free.
    fn find_spawn(
        &mut self,
        board: &RivalBoard<'_>,
        length: usize,
    ) -> Option<(VecDeque<Point>, Direction)> {
        let player_head = board.player_body.front().copied()?;
        let mut best: Option<(u32, VecDeque<Point>, Direction)> = None;
        for _ in 0..240 {
            let x = 1 + u16::try_from(self.next_below(u64::from(board.width - 2))).unwrap_or(0);
            let y = 1 + u16::try_from(self.next_below(u64::from(board.height - 2))).unwrap_or(0);
            let head = Point { x, y };
            if manhattan(head, player_head) < SPAWN_HEAD_CLEARANCE
                || manhattan(head, board.food) < 4
            {
                continue;
            }
            // Face the board center; trail away from it.
            let direction = if x < board.width / 2 {
                Direction::Right
            } else {
                Direction::Left
            };
            let (dx, dy) = delta(direction);
            let mut body = VecDeque::new();
            let mut fits = true;
            for i in 0..length {
                let step = i32::try_from(i).unwrap_or(0);
                let cx = i32::from(x) - dx * step;
                let cy = i32::from(y) - dy * step;
                if cx < 1
                    || cy < 1
                    || cx >= i32::from(board.width) - 1
                    || cy >= i32::from(board.height) - 1
                {
                    fits = false;
                    break;
                }
                #[expect(
                    clippy::cast_sign_loss,
                    clippy::cast_possible_truncation,
                    reason = "bounds-checked above"
                )]
                let cell = Point {
                    x: cx as u16,
                    y: cy as u16,
                };
                if board.obstacles.contains(&cell)
                    || board.player_body.contains(&cell)
                    || cell == board.food
                    || board.bonus_food == Some(cell)
                    || self
                        .rivals
                        .iter()
                        .any(|r| r.alive && r.contains(cell))
                {
                    fits = false;
                    break;
                }
                body.push_back(cell);
            }
            if !fits {
                continue;
            }
            let score = u32::from(manhattan(head, player_head))
                + u32::from(manhattan(head, board.food)) / 2;
            if best.as_ref().is_none_or(|(best_score, _, _)| score > *best_score) {
                best = Some((score, body, direction));
            }
        }
        best.map(|(_, body, direction)| (body, direction))
    }
}

const fn delta(direction: Direction) -> (i32, i32) {
    match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    }
}

const fn manhattan(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

/// Enterable neighbors of a cell: interior only, wrapping across the
/// interior in wrap mode (border cells are never entered).
fn neighbors(board: &RivalBoard<'_>, from: Point) -> Vec<(Point, Direction)> {
    let mut out = Vec::with_capacity(4);
    for direction in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        let (dx, dy) = delta(direction);
        let mut nx = i32::from(from.x) + dx;
        let mut ny = i32::from(from.y) + dy;
        if board.wrap_mode {
            let inner_w = i32::from(board.width) - 2;
            let inner_h = i32::from(board.height) - 2;
            if inner_w <= 0 || inner_h <= 0 {
                continue;
            }
            nx = 1 + (nx - 1).rem_euclid(inner_w);
            ny = 1 + (ny - 1).rem_euclid(inner_h);
        } else if nx < 1
            || ny < 1
            || nx >= i32::from(board.width) - 1
            || ny >= i32::from(board.height) - 1
        {
            continue;
        }
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "interior-bounds-checked above"
        )]
        out.push((
            Point {
                x: nx as u16,
                y: ny as u16,
            },
            direction,
        ));
    }
    out
}

/// Dijkstra first step from `head` to `target` (plain BFS when the
/// danger cost is zero). The target cell is always enterable.
fn shortest_step(
    board: &RivalBoard<'_>,
    blocked: &HashSet<Point>,
    head: Point,
    target: Point,
    danger: &dyn Fn(Point) -> u32,
) -> Option<(Point, Direction)> {
    type Frontier = Vec<(u32, Point, Option<(Point, Direction)>)>;
    if head == target {
        return None;
    }
    // (cost, cell, first step taken to get there)
    let mut frontier: Frontier = vec![(0, head, None)];
    let mut best_cost: std::collections::HashMap<Point, u32> = std::collections::HashMap::new();
    best_cost.insert(head, 0);
    while let Some(pos) = frontier
        .iter()
        .enumerate()
        .min_by_key(|(_, (cost, _, _))| *cost)
        .map(|(i, _)| i)
    {
        let (cost, cell, first) = frontier.swap_remove(pos);
        if best_cost.get(&cell).is_some_and(|&known| cost > known) {
            continue;
        }
        if cell == target {
            return first;
        }
        for (next, direction) in neighbors(board, cell) {
            if next != target && blocked.contains(&next) {
                continue;
            }
            let next_cost = cost + 1 + danger(next);
            if best_cost
                .get(&next)
                .is_some_and(|&known| next_cost >= known)
            {
                continue;
            }
            best_cost.insert(next, next_cost);
            frontier.push((next_cost, next, first.or(Some((next, direction)))));
        }
    }
    None
}

/// Flood-fill reachable room from a cell, capped for speed.
fn reachable(
    board: &RivalBoard<'_>,
    blocked: &HashSet<Point>,
    from: Point,
    cap: usize,
) -> usize {
    if blocked.contains(&from) {
        return 0;
    }
    let mut seen: HashSet<Point> = HashSet::new();
    let mut queue = VecDeque::new();
    seen.insert(from);
    queue.push_back(from);
    while let Some(cell) = queue.pop_front() {
        if seen.len() >= cap {
            break;
        }
        for (next, _) in neighbors(board, cell) {
            if !blocked.contains(&next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen.len()
}
