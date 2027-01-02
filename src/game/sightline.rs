//! Sightlines: eyes finally need a clear line.
//!
//! Playtest evidence (2027-01-02, autopilot `SinglePlayer`
//! seeds 1-5, 57-1,477 ticks): arena shifts raised 35-57 wall
//! cells in the long runs and flora cover reached 12-25% of
//! the board, yet every sense that called itself sight was
//! Manhattan distance through solid matter. Prey bolted from
//! a head on the far side of a wall, a ridge, a thicket, or
//! the snake's own coils exactly as if it were in the open;
//! a searching boss reacquired an exposed head it could not
//! possibly see; and the hunt scent rings drew perfect
//! circles through walls, promising a sense radius the
//! animal did not have. Scent, noise, and concealment all
//! had geometry; sight had none.
//!
//! The Sightline model is one shared supercover line:
//!
//! * **Blockers are the board's real cover.** Obstacles and
//!   arena/mode walls, the snake's own body (your coils are
//!   a wall you carry), rival bodies, mature flora, and
//!   terrain ridges (level
//!   [`RIDGE_LEVEL`]+) stop a sightline. Food, power-ups,
//!   and sparse growth do not.
//! * **Prey see, or they do not.** A prey whose line to a
//!   predator head is blocked gets no sight sense from that
//!   head at all — scent pooled at its cell, a loud approach,
//!   and rustle alerts still reach it, because noses and
//!   ears bend around corners and eyes do not. A head within
//!   [`SIGHT_BLOCKED_AMBUSH_TICKS`] ticks of unseen approach
//!   inside the prey's sense radius catches it unaware and
//!   pays an ambush bonus: stalking behind your own coils
//!   is a route, not an accident.
//! * **Bosses need eyes too.** A corporeal boss that cannot
//!   see the head — wall or ridge between it and you
//!   (bosses tower over coils and brush; flora hides you
//!   through concealment, not sight) — freezes its
//!   last-seen exactly as flora concealment does, and a
//!   sustained blocked streak shakes it into searching.
//!   Breaking cover where no boss
//!   can see you no longer starts the exposed budget.
//!   Spectral kinds still track through everything, and a
//!   boss within smell radius still finds you.
//! * **Visible.** Hunt rings dim where the prey cannot
//!   actually see, an unaware prey renders without its eye
//!   (uppercase glyph in the terminal), and the hunt HUD
//!   says `sight blocked` while the nearest prey is blind
//!   to you inside its own sense radius.
//!
//! Pure integer arithmetic, no RNG: seeded runs stay seeded,
//! and the same wall hides the same head in terminal, web,
//! screenshots, and replays.

use super::Game;
use crate::snake::Point;

/// Flora density that stops a sightline: mature thicket
/// (`flora.rs`).
///
/// Cover-density brush conceals a head
/// inside it, but eyes still pick movement through it —
/// playtesting with cover density here blinded bosses
/// for most of every run.
pub const SIGHT_FLORA_DENSITY: u8 = super::MATURE_DENSITY;
/// Terrain level that counts as a ridge tall enough to
/// hide a head behind it.
pub const RIDGE_LEVEL: u8 = 8;
/// Consecutive unseen ticks inside a prey's sense radius
/// before a catch counts as an ambush.
pub const SIGHT_BLOCKED_AMBUSH_TICKS: u32 = 3;
/// Ambush bonus as a percentage of the catch's points.
pub const SIGHT_AMBUSH_BONUS_PERCENT: u32 = 25;

/// Whether a sightline reaches its target, and if not,
/// which cell stopped it (the first blocker from `from`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Clear,
    Blocked(Point),
}

impl Sight {
    /// True when nothing stands between viewer and target.
    #[must_use]
    pub const fn is_clear(self) -> bool {
        matches!(self, Self::Clear)
    }
}

/// Intermediate cells of the supercover line from `from`
/// to `to`, endpoints excluded.
///
/// Supercover means a line
/// threading a corner touches both cells sharing that
/// corner, so a diagonal gap between two walls is not a
/// window. Deterministic and symmetric: the cell set from
/// A to B equals the set from B to A.
#[must_use]
pub fn line_cells(from: Point, to: Point) -> Vec<Point> {
    let (x0, y0) = (i32::from(from.x), i32::from(from.y));
    let (x1, y1) = (i32::from(to.x), i32::from(to.y));
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut cells = Vec::new();
    let (mut x, mut y) = (x0, y0);
    // Amanatides & Woo voxel traversal in doubled integer
    // space: t values are compared as fractions without
    // floats, and exact corner crossings step diagonally
    // while recording both side cells.
    let mut ix = 0i32;
    let mut iy = 0i32;
    while ix < dx || iy < dy {
        // Compare (2*ix+1)/dx against (2*iy+1)/dy without
        // division; a zero delta never steps on that axis,
        // and equality is an exact corner crossing.
        let cmp = (2 * ix + 1) * dy - (2 * iy + 1) * dx;
        let step_x = dy == 0 || (dx > 0 && cmp < 0);
        let step_y = dx == 0 || (dy > 0 && cmp > 0);
        if !step_x && !step_y {
            // Exact corner: both side cells are touched.
            push_cell(&mut cells, x + sx, y, from, to);
            push_cell(&mut cells, x, y + sy, from, to);
            x += sx;
            y += sy;
            ix += 1;
            iy += 1;
        } else if step_x {
            x += sx;
            ix += 1;
        } else {
            y += sy;
            iy += 1;
        }
        push_cell(&mut cells, x, y, from, to);
    }
    cells
}

fn push_cell(
    cells: &mut Vec<Point>,
    x: i32,
    y: i32,
    from: Point,
    to: Point,
) {
    if x < 0 || y < 0 {
        return;
    }
    let point = Point {
        x: u16::try_from(x).unwrap_or(u16::MAX),
        y: u16::try_from(y).unwrap_or(u16::MAX),
    };
    if point != from && point != to && !cells.contains(&point) {
        cells.push(point);
    }
}

/// Cast a sightline from `from` to `to` against a blocker
/// predicate. Identical and orthogonally adjacent cells
/// always see each other; a diagonal step can be pinched
/// shut by blockers on both corner cells.
pub fn sight_between(
    from: Point,
    to: Point,
    blocked_at: &dyn Fn(Point) -> bool,
) -> Sight {
    for cell in line_cells(from, to) {
        if blocked_at(cell) {
            return Sight::Blocked(cell);
        }
    }
    Sight::Clear
}

impl Game {
    /// Whether `point` stops a sightline: walls and
    /// obstacles, the snake's own coils (the head itself is
    /// an endpoint, never an intermediate cell), rival
    /// bodies, mature flora, and ridge terrain.
    #[must_use]
    pub fn sight_blocked_at(&self, point: Point) -> bool {
        self.sight_blocked_at_with(point, true)
    }

    fn sight_blocked_at_with(
        &self,
        point: Point,
        bodies_block: bool,
    ) -> bool {
        if point == self.snake.head() {
            return false;
        }
        if self.obstacles.contains(&point)
            || self.fortress_walls.contains(&point)
            || self.hourglass_walls.contains(&point)
            || self.crusher_walls.contains(&point)
        {
            return true;
        }
        if bodies_block
            && self.snake.body_map.contains_key(&point)
        {
            return true;
        }
        if bodies_block
            && self
                .rivals
                .rivals
                .iter()
                .any(|rival| rival.body.contains(&point))
        {
            return true;
        }
        self.flora.density_at(point) >= SIGHT_FLORA_DENSITY
            || self.terrain.level_at(point) >= RIDGE_LEVEL
    }

    /// The sightline from `from` to `to` over this board.
    #[must_use]
    pub fn sight_between(&self, from: Point, to: Point) -> Sight {
        sight_between(from, to, &|point| {
            self.sight_blocked_at(point)
        })
    }

    /// Whether `from` can actually see `to` right now.
    #[must_use]
    pub fn can_see(&self, from: Point, to: Point) -> bool {
        self.sight_between(from, to).is_clear()
    }

    /// Whether `point` is solid enough to stop a boss's
    /// sightline: walls, obstacles, and ridges only.
    /// Flora already hides a head from bosses through
    /// concealment; counting thicket here too double-hid
    /// the head and left bosses searching a quarter of
    /// every playtest run.
    #[must_use]
    pub fn sight_blocked_at_solid(&self, point: Point) -> bool {
        self.obstacles.contains(&point)
            || self.fortress_walls.contains(&point)
            || self.hourglass_walls.contains(&point)
            || self.crusher_walls.contains(&point)
            || self.terrain.level_at(point) >= RIDGE_LEVEL
    }

    /// Whether a boss at `from` can see `to`: tall lines
    /// pass over snake bodies and brush; only solid cover
    /// hides a head from a boss.
    #[must_use]
    pub fn boss_can_see(&self, from: Point, to: Point) -> bool {
        sight_between(from, to, &|point| {
            self.sight_blocked_at_solid(point)
        })
        .is_clear()
    }
}
