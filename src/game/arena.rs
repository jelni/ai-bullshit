//! Living Arena: the board itself escalates while you play.
//!
//! Playtest evidence (2026-12-26) showed the difficulty curve flatlining:
//! autopilot runs in the vehicle modes hit the 20,000-tick cap still alive,
//! and the board a player sees at food #200 is the board they saw at food
//! #1. Modes added entities, but the arena never changed.
//!
//! The arena director fixes that vertically, for every supported mode at
//! once. Eating drives phases: every [`FOOD_PER_PHASE`] food (starting at
//! [`FIRST_PHASE_FOOD`]) the arena shifts. The old phase's walls retract, a
//! new architectural pattern (pillars, gates, cross, fort, spiral, checker)
//! is telegraphed on the board for [`TELEGRAPH_TICKS`] ticks so the player
//! can reroute, then the walls rise. Patterns grow denser as phases climb.
//!
//! Fairness is structural, not hoped for: a pattern is only telegraphed if
//! a flood fill from the snake's head still reaches the food and at least
//! [`MIN_REACHABLE_FRACTION`] of the interior, and each wall cell is
//! re-validated as it rises (cells the snake has since occupied, or that
//! would seal the food away, simply never rise). Arena walls live in the
//! game's shared `obstacles` set, so collision, autopilot pathfinding,
//! save/load, and every renderer treat them as real walls for free; the
//! director only tracks which cells it owns so it can retract exactly
//! those on the next shift.

use std::collections::{HashSet, VecDeque};

use rand::Rng;
use serde::{Deserialize, Serialize};

use super::GameMode;
use crate::snake::Point;

/// Food eaten before the first arena shift.
pub const FIRST_PHASE_FOOD: u32 = 10;
/// Additional food between later shifts.
pub const FOOD_PER_PHASE: u32 = 12;
/// Ticks a pattern is telegraphed (visible, not yet lethal) before rising.
pub const TELEGRAPH_TICKS: u32 = 30;
/// A pattern must leave at least this fraction of the interior reachable.
pub const MIN_REACHABLE_FRACTION: f32 = 0.45;
/// Walls never rise within this Manhattan distance of the head.
pub const HEAD_CLEARANCE: u16 = 3;

/// The architectural patterns the arena cycles through, one per phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArenaPattern {
    Pillars,
    Gates,
    Cross,
    Fort,
    Spiral,
    Checker,
}

impl ArenaPattern {
    pub const ALL: [Self; 6] = [
        Self::Pillars,
        Self::Gates,
        Self::Cross,
        Self::Fort,
        Self::Spiral,
        Self::Checker,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pillars => "Pillars",
            Self::Gates => "Gates",
            Self::Cross => "Cross",
            Self::Fort => "Fort",
            Self::Spiral => "Spiral",
            Self::Checker => "Checker",
        }
    }

    /// Pattern for a 1-based phase; cycles so long runs keep morphing.
    #[must_use]
    pub const fn for_phase(phase: u32) -> Self {
        Self::ALL[(phase.saturating_sub(1) as usize) % Self::ALL.len()]
    }
}

/// Per-run arena state. Owned by `Game`; walls themselves are mirrored
/// into `Game::obstacles` (see module docs).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArenaDirector {
    /// Current phase; 0 until the first shift is telegraphed.
    pub phase: u32,
    /// Pattern of the current / incoming phase.
    pub pattern: Option<ArenaPattern>,
    /// Cells this director raised (subset of `Game::obstacles`).
    pub walls: HashSet<Point>,
    /// Cells telegraphed to rise when `telegraph_ticks` reaches zero.
    pub telegraph: Vec<Point>,
    pub telegraph_ticks: u32,
    /// `food_eaten_session` value that triggers the next shift.
    pub next_phase_food: u32,
    /// Completed shifts (walls actually rose).
    pub shifts: u32,
    /// Total wall cells raised over the run.
    pub cells_raised: u32,
}

impl Default for ArenaDirector {
    fn default() -> Self {
        Self {
            phase: 0,
            pattern: None,
            walls: HashSet::new(),
            telegraph: Vec::new(),
            telegraph_ticks: 0,
            next_phase_food: FIRST_PHASE_FOOD,
            shifts: 0,
            cells_raised: 0,
        }
    }
}

impl ArenaDirector {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    #[must_use]
    pub const fn is_telegraphing(&self) -> bool {
        !self.telegraph.is_empty()
    }

    /// HUD fragment, e.g. `Arena P3 Fort` or `Arena shifting: Gates`.
    #[must_use]
    pub fn hud_label(&self) -> Option<String> {
        let pattern = self.pattern?;
        if self.is_telegraphing() {
            Some(format!("Arena shifting: {}", pattern.name()))
        } else if self.phase > 0 {
            Some(format!("Arena P{} {}", self.phase, pattern.name()))
        } else {
            None
        }
    }

    /// Modes whose board is authored, shared, or already self-transforming
    /// keep their own architecture; everything else gets a living arena.
    #[must_use]
    pub const fn mode_supported(mode: GameMode) -> bool {
        !matches!(
            mode,
            GameMode::Campaign
                | GameMode::LocalMultiplayer
                | GameMode::OnlineMultiplayer
                | GameMode::MassiveMultiplayer
                | GameMode::Tournament
                | GameMode::PlayerVsBot
                | GameMode::BotVsBot
                | GameMode::BattleRoyale
                | GameMode::Maze
                | GameMode::Cave
                | GameMode::Dungeon
                | GameMode::DungeonCrawler
                | GameMode::CustomLevel
                | GameMode::PacMan
                | GameMode::CaptureTheFlag
                | GameMode::Tron
                | GameMode::Sandbox
                | GameMode::Zen
                | GameMode::Fortress
                | GameMode::TurfWar
                | GameMode::KingOfTheHill
        )
    }
}

/// Generate candidate wall cells for `pattern` on a `width`x`height` board.
///
/// Density scales with `phase` (capped), placement is randomized by `rng`,
/// and cells stay off the border ring. Candidates are unfiltered: the
/// caller removes occupied cells and validates connectivity.
#[must_use]
pub fn generate_pattern(
    pattern: ArenaPattern,
    width: u16,
    height: u16,
    phase: u32,
    rng: &mut rand::rngs::StdRng,
) -> Vec<Point> {
    if width < 12 || height < 10 {
        return Vec::new();
    }
    let density = i32::try_from(phase.min(6)).unwrap_or(6);
    let (w, h) = (i32::from(width), i32::from(height));
    let mut cells: Vec<Point> = Vec::new();
    match pattern {
        ArenaPattern::Pillars => pillars(&mut cells, w, h, density, rng),
        ArenaPattern::Gates => gates(&mut cells, w, h, density, rng),
        ArenaPattern::Cross => cross(&mut cells, w, h, density, rng),
        ArenaPattern::Fort => fort(&mut cells, w, h, density, rng),
        ArenaPattern::Spiral => spiral(&mut cells, w, h, density),
        ArenaPattern::Checker => checker(&mut cells, w, h, density, rng),
    }
    // Hard cap: never wall off more than ~14% of the interior at once.
    let cap = (usize::from(width) * usize::from(height) * 14) / 100;
    cells.truncate(cap.max(8));
    cells
}

fn push(cells: &mut Vec<Point>, width: i32, height: i32, x: i32, y: i32) {
    if x >= 2 && y >= 2 && x < width - 2 && y < height - 2 {
        let point = Point {
            x: u16::try_from(x).unwrap_or(0),
            y: u16::try_from(y).unwrap_or(0),
        };
        if !cells.contains(&point) {
            cells.push(point);
        }
    }
}

fn pillars(cells: &mut Vec<Point>, w: i32, h: i32, density: i32, rng: &mut rand::rngs::StdRng) {
    // 2x2 pillars on a jittered grid; grid tightens with phase.
    let spacing = (8 - density).max(5);
    let ox = rng.gen_range(0..spacing);
    let oy = rng.gen_range(0..spacing);
    let mut gy = 2 + oy;
    while gy < h - 3 {
        let mut gx = 2 + ox;
        while gx < w - 3 {
            for dy in 0..2 {
                for dx in 0..2 {
                    push(cells, w, h, gx + dx, gy + dy);
                }
            }
            gx += spacing;
        }
        gy += spacing;
    }
}

fn gates(cells: &mut Vec<Point>, w: i32, h: i32, density: i32, rng: &mut rand::rngs::StdRng) {
    // Full-span walls pierced by 3-cell gates; more walls per phase.
    let verticals = 1 + density / 2;
    for i in 0..verticals {
        let x = w * (i + 1) / (verticals + 1) + rng.gen_range(-2..=2);
        let gap = rng.gen_range(3..h - 5);
        for y in 2..h - 2 {
            if (y - gap).abs() > 1 {
                push(cells, w, h, x, y);
            }
        }
    }
    let y = h / 2 + rng.gen_range(-2..=2);
    let gap = rng.gen_range(3..w - 5);
    for x in 2..w - 2 {
        if (x - gap).abs() > 1 {
            push(cells, w, h, x, y);
        }
    }
}

fn cross(cells: &mut Vec<Point>, w: i32, h: i32, density: i32, rng: &mut rand::rngs::StdRng) {
    // Plus arms from an off-center hub, each arm pierced by a gate.
    let cx = w / 2 + rng.gen_range(-3..=3);
    let cy = h / 2 + rng.gen_range(-2..=2);
    let arm = 4 + density;
    let gap_x = cx + rng.gen_range(-arm..=arm);
    let gap_y = cy + rng.gen_range(-arm..=arm);
    for x in (cx - arm)..=(cx + arm) {
        if (x - gap_x).abs() > 1 {
            push(cells, w, h, x, cy);
            if density >= 3 {
                push(cells, w, h, x, cy + 1);
            }
        }
    }
    for y in (cy - arm)..=(cy + arm) {
        if (y - gap_y).abs() > 1 {
            push(cells, w, h, cx, y);
            if density >= 3 {
                push(cells, w, h, cx + 1, y);
            }
        }
    }
}

fn fort(cells: &mut Vec<Point>, w: i32, h: i32, density: i32, rng: &mut rand::rngs::StdRng) {
    // Concentric rings, each side pierced by a gate; a second inner
    // ring joins at higher phases.
    let rings = if density >= 3 { 2 } else { 1 };
    for ring in 0..rings {
        let inset = 3 + ring * 3;
        let (x0, y0, x1, y1) = (inset, inset, w - 1 - inset, h - 1 - inset);
        if x1 - x0 < 6 || y1 - y0 < 6 {
            break;
        }
        let gap_top = rng.gen_range(x0 + 2..x1 - 1);
        let gap_bottom = rng.gen_range(x0 + 2..x1 - 1);
        let gap_left = rng.gen_range(y0 + 2..y1 - 1);
        let gap_right = rng.gen_range(y0 + 2..y1 - 1);
        for x in x0..=x1 {
            if (x - gap_top).abs() > 1 {
                push(cells, w, h, x, y0);
            }
            if (x - gap_bottom).abs() > 1 {
                push(cells, w, h, x, y1);
            }
        }
        for y in y0..=y1 {
            if (y - gap_left).abs() > 1 {
                push(cells, w, h, x0, y);
            }
            if (y - gap_right).abs() > 1 {
                push(cells, w, h, x1, y);
            }
        }
    }
}

fn spiral(cells: &mut Vec<Point>, w: i32, h: i32, density: i32) {
    // Rectangular spiral arms winding toward the center; each arm stops
    // short so the spiral is always walkable end to end.
    let turns = 2 + density / 2;
    let (mut x0, mut y0, mut x1, mut y1) = (3, 3, w - 4, h - 4);
    for turn in 0..turns {
        if x1 - x0 < 6 || y1 - y0 < 6 {
            break;
        }
        let stop = 3 + turn;
        for x in x0..=(x1 - stop) {
            push(cells, w, h, x, y0);
        }
        for y in y0..=(y1 - stop) {
            push(cells, w, h, x1, y);
        }
        for x in (x0 + stop)..=x1 {
            push(cells, w, h, x, y1);
        }
        for y in (y0 + stop)..=y1 {
            push(cells, w, h, x0, y);
        }
        x0 += 3;
        y0 += 3;
        x1 -= 3;
        y1 -= 3;
    }
}

fn checker(cells: &mut Vec<Point>, w: i32, h: i32, density: i32, rng: &mut rand::rngs::StdRng) {
    // Checkerboard blocks in horizontal bands; bands multiply with
    // phase, block size alternates by band.
    let bands = 1 + density / 2;
    for band in 0..bands {
        let y0 = 3 + band * (h - 6) / bands.max(1);
        let block = if band % 2 == 0 { 2 } else { 3 };
        let offset = rng.gen_range(0..block * 2);
        let mut x = 2 + offset;
        let mut on = band % 2 == 0;
        while x < w - 3 {
            if on {
                for dy in 0..block {
                    for dx in 0..block {
                        push(cells, w, h, x + dx, y0 + dy);
                    }
                }
            }
            on = !on;
            x += block;
        }
    }
}

/// Flood-fill fairness check for a candidate layout.
///
/// From `head`, avoiding `blocked`, the food must be reachable and at
/// least [`MIN_REACHABLE_FRACTION`] of the interior must be reachable.
/// `body` cells count as blocked except the
/// head itself (the tail will move, but treating it as blocked is the
/// conservative choice).
#[must_use]
pub fn layout_is_fair<S: std::hash::BuildHasher>(
    width: u16,
    height: u16,
    blocked: &HashSet<Point, S>,
    body: &HashSet<Point, S>,
    head: Point,
    food: Point,
) -> bool {
    if width < 3 || height < 3 {
        return false;
    }
    let mut seen: HashSet<Point> = HashSet::new();
    let mut queue: VecDeque<Point> = VecDeque::new();
    seen.insert(head);
    queue.push_back(head);
    while let Some(p) = queue.pop_front() {
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = i32::from(p.x) + dx;
            let ny = i32::from(p.y) + dy;
            if nx < 1 || ny < 1 || nx >= i32::from(width) - 1 || ny >= i32::from(height) - 1 {
                continue;
            }
            let next = Point {
                x: u16::try_from(nx).unwrap_or(0),
                y: u16::try_from(ny).unwrap_or(0),
            };
            if seen.contains(&next) || blocked.contains(&next) {
                continue;
            }
            if body.contains(&next) && next != food {
                continue;
            }
            seen.insert(next);
            queue.push_back(next);
        }
    }
    if !seen.contains(&food) {
        return false;
    }
    let interior = f32::from(width - 2) * f32::from(height - 2);
    #[expect(clippy::cast_precision_loss, reason = "board-sized counts")]
    let reachable = seen.len() as f32;
    reachable / interior >= MIN_REACHABLE_FRACTION
}
