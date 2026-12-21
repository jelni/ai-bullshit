use super::{Game, GameMode, Point, Snake, Weather};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SolarFlareState {
    pub core: Option<Point>,
    pub charge: u32,
    pub blast: HashSet<Point>,
    pub blast_ttl: u32,
    pub cooldown: u32,
    pub flares: u32,
    pub relocations: u32,
    pub cools: u32,
    pub fizzles: u32,
    pub calms: u32,
}

impl Game {
    pub const SOLAR_CHARGE_PERIOD: u32 = 16;
    pub const SOLAR_CHARGE_TICKS: u32 = 4;
    pub const SOLAR_RELOCATE_PERIOD: u32 = 32;
    pub const SOLAR_COOL_TICKS: u32 = 12;
    pub const SOLAR_CALM_TICK: u32 = 200;
    pub const SOLAR_BLAST_TICKS: u32 = 2;

    const fn solar_on_cross(&self, core: Point, p: Point) -> bool {
        p.x > 0
            && p.x < self.width.saturating_sub(1)
            && p.y > 0
            && p.y < self.height.saturating_sub(1)
            && (p.x == core.x || p.y == core.y)
    }

    #[must_use]
    pub fn solar_cross_cells(&self, core: Point) -> HashSet<Point> {
        let mut cells = HashSet::new();
        if core.x == 0
            || core.x >= self.width.saturating_sub(1)
            || core.y == 0
            || core.y >= self.height.saturating_sub(1)
        {
            return cells;
        }
        for x in 1..self.width.saturating_sub(1) {
            cells.insert(Point {
                x,
                y: core.y,
            });
        }
        for y in 1..self.height.saturating_sub(1) {
            cells.insert(Point {
                x: core.x,
                y,
            });
        }
        cells
    }

    #[must_use]
    pub fn solar_warning_cells(&self) -> HashSet<Point> {
        if self.mode != GameMode::SolarFlare
            || self.solar_flare.charge == 0
            || self.solar_flare.cooldown > 0
        {
            return HashSet::new();
        }
        self.solar_flare.core.map_or_else(HashSet::new, |core| self.solar_cross_cells(core))
    }

    #[must_use]
    pub(crate) fn solar_lethal(&self, p: Point) -> bool {
        self.mode == GameMode::SolarFlare
            && (self.solar_flare.core == Some(p) || self.solar_flare.blast.contains(&p))
    }

    #[must_use]
    pub fn solar_blocks(&self, p: Point) -> bool {
        if self.mode != GameMode::SolarFlare {
            return false;
        }
        if self.solar_lethal(p) {
            return true;
        }
        self.solar_flare.charge > 0
            && self.solar_flare.cooldown == 0
            && self.solar_flare.core.is_some_and(|core| self.solar_on_cross(core, p))
    }

    #[must_use]
    pub(crate) fn solar_threatened_cells(&self) -> HashSet<Point> {
        let mut cells = self.solar_warning_cells();
        if self.mode == GameMode::SolarFlare {
            cells.extend(self.solar_flare.blast.iter().copied());
            if let Some(core) = self.solar_flare.core {
                cells.insert(core);
            }
        }
        cells
    }

    fn solar_heads(&self) -> Vec<Point> {
        std::iter::once(self.snake.head())
            .chain(self.player2.as_ref().map(Snake::head))
            .chain(self.bots.iter().map(Snake::head))
            .collect()
    }

    fn solar_core_cell_fair(&self, p: Point, min_head_dist: u16, min_spawn_dist: u16) -> bool {
        if !self.singularity_cell_free(p)
            || self.solar_flare.core == Some(p)
            || self.solar_flare.blast.contains(&p)
        {
            return false;
        }
        let spawn = Point {
            x: self.width / 2,
            y: self.height / 2,
        };
        if p.x.abs_diff(spawn.x).saturating_add(p.y.abs_diff(spawn.y)) < min_spawn_dist {
            return false;
        }
        self.solar_heads()
            .iter()
            .all(|head| p.x.abs_diff(head.x).saturating_add(p.y.abs_diff(head.y)) >= min_head_dist)
    }

    fn place_solar_core(&mut self, min_head_dist: u16, min_spawn_dist: u16) -> bool {
        let margin = self.safe_zone_margin;
        let min_x = 1_u16.saturating_add(margin);
        let min_y = 1_u16.saturating_add(margin);
        let max_x = self.width.saturating_sub(1).saturating_sub(margin);
        let max_y = self.height.saturating_sub(1).saturating_sub(margin);
        if min_x >= max_x || min_y >= max_y {
            return false;
        }
        for _ in 0..100 {
            let p = Point {
                x: self.rng.gen_range(min_x..max_x),
                y: self.rng.gen_range(min_y..max_y),
            };
            if self.solar_core_cell_fair(p, min_head_dist, min_spawn_dist) {
                self.solar_flare.core = Some(p);
                return true;
            }
        }
        for y in min_y..max_y {
            for x in min_x..max_x {
                let p = Point {
                    x,
                    y,
                };
                if self.solar_core_cell_fair(p, min_head_dist, min_spawn_dist) {
                    self.solar_flare.core = Some(p);
                    return true;
                }
            }
        }
        false
    }

    pub fn spawn_solar_core(&mut self) {
        self.solar_flare = SolarFlareState::default();
        self.weather = Weather::Clear;
        self.place_solar_core(4, 6);
    }

    fn relocate_solar_core(&mut self) {
        self.solar_flare.charge = 0;
        self.solar_flare.blast.clear();
        self.solar_flare.blast_ttl = 0;
        if self.place_solar_core(4, 0) {
            self.solar_flare.relocations = self.solar_flare.relocations.saturating_add(1);
            let head = self.snake.head();
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y),
                "The solar core relocates!".to_string(),
                crate::color::Color::Yellow,
            );
        }
    }

    fn fire_solar_flare(&mut self) {
        let Some(core) = self.solar_flare.core else {
            return;
        };
        let cells = self.solar_cross_cells(core);
        let next_heads = self.singularity_next_heads();
        let occupied = cells.iter().any(|p| {
            next_heads.contains(p)
                || self.snake.body_map.contains_key(p)
                || self.player2.as_ref().is_some_and(|p2| p2.body_map.contains_key(p))
                || self.bots.iter().any(|bot| bot.body_map.contains_key(p))
        });
        let head = self.snake.head();
        if occupied {
            self.solar_flare.fizzles = self.solar_flare.fizzles.saturating_add(1);
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y),
                "The solar flare fizzles!".to_string(),
                crate::color::Color::DarkYellow,
            );
            return;
        }
        self.solar_flare.blast = cells;
        self.solar_flare.blast_ttl = Self::SOLAR_BLAST_TICKS;
        self.solar_flare.flares = self.solar_flare.flares.saturating_add(1);
        self.spawn_floating_text(
            f32::from(head.x),
            f32::from(head.y),
            "Solar flare!".to_string(),
            crate::color::Color::Red,
        );
    }

    pub(crate) fn cool_solar_flare(&mut self, at: Point) {
        if self.mode != GameMode::SolarFlare {
            return;
        }
        self.solar_flare.cooldown = Self::SOLAR_COOL_TICKS;
        self.solar_flare.charge = 0;
        self.solar_flare.blast.clear();
        self.solar_flare.blast_ttl = 0;
        self.solar_flare.cools = self.solar_flare.cools.saturating_add(1);
        self.spawn_floating_text(
            f32::from(at.x),
            f32::from(at.y),
            "Cooled the solar core!".to_string(),
            crate::color::Color::Cyan,
        );
    }

    pub(crate) fn manage_solar_flare(&mut self) {
        if self.mode != GameMode::SolarFlare {
            return;
        }
        self.weather = Weather::Clear;
        if self.solar_flare.core.is_none() {
            self.place_solar_core(4, 0);
            return;
        }
        let head = self.snake.head();
        if self.tick_counter == Self::SOLAR_CALM_TICK {
            self.solar_flare.charge = 0;
            self.solar_flare.blast.clear();
            self.solar_flare.blast_ttl = 0;
            self.solar_flare.cooldown = 0;
            self.solar_flare.calms = self.solar_flare.calms.saturating_add(1);
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y),
                "The solar core calms down!".to_string(),
                crate::color::Color::Cyan,
            );
            return;
        }
        if self.solar_flare.blast_ttl > 0 {
            self.solar_flare.blast_ttl = self.solar_flare.blast_ttl.saturating_sub(1);
            if self.solar_flare.blast_ttl == 0 {
                self.solar_flare.blast.clear();
            }
        }
        if self.solar_flare.cooldown > 0 {
            self.solar_flare.cooldown = self.solar_flare.cooldown.saturating_sub(1);
            self.solar_flare.charge = 0;
            self.solar_flare.blast.clear();
            self.solar_flare.blast_ttl = 0;
            return;
        }
        if self.tick_counter.is_multiple_of(Self::SOLAR_RELOCATE_PERIOD) {
            self.relocate_solar_core();
            return;
        }
        if self.solar_flare.charge > 0 {
            self.solar_flare.charge = self.solar_flare.charge.saturating_sub(1);
            if self.solar_flare.charge == 0 {
                self.fire_solar_flare();
            }
            return;
        }
        if self.tick_counter.is_multiple_of(Self::SOLAR_CHARGE_PERIOD) {
            self.solar_flare.charge = Self::SOLAR_CHARGE_TICKS;
            self.spawn_floating_text(
                f32::from(head.x),
                f32::from(head.y),
                "The solar core is charging!".to_string(),
                crate::color::Color::Yellow,
            );
        }
    }
}
