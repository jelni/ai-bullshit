//! Particle engine: every burst, trail, and ambient mote in the
//! game, simulated in one place.
//!
//! Playtest evidence (2026-12-26, headless autopilot, 4000 ticks x
//! 2 seeds x 4 modes) showed the systems layer is alive — contracts
//! resolving 9-14 per run, arena phases climbing to 13, ghost
//! splits on every food — while the moment-to-moment feedback was
//! still the year-old stub: `Particle` was an 11-line struct,
//! `spawn_particles` sprayed uniform random dots with no gravity,
//! drag, bounce, or fade staging, the particle vec was unbounded,
//! and worst, spawning consumed `Game::rng`, so purely visual
//! effects perturbed seeded food placement and mode fairness.
//!
//! This engine fixes that vertically, for every mode at once:
//!
//! * **Private RNG.** All randomness comes from the engine's own
//!   xorshift stream; visuals can never shift gameplay spawns
//!   (the same lesson contracts learned the hard way).
//! * **Real physics per kind.** Sparks arc under gravity with drag,
//!   confetti flutters sideways as it falls, dust settles, motes
//!   drift almost weightlessly, death fragments bounce off the
//!   floor, rings expand and thin out. Glyphs shrink down a ladder
//!   (`✦` -> `*` -> `•` -> `·`) as particles age.
//! * **Event emitters, not call-site spray.** Eating bursts scale
//!   with the combo chain, death shatters along the whole body,
//!   level-ups fountain, contract completions confetti (more with
//!   streak), arena shifts kick dust off the new walls, ghost
//!   splits flash gold/cyan, a hot combo or a sprint leaves an
//!   ember trail behind the head, and ambient motes keep the board
//!   breathing between events.
//! * **Bounded and polite.** A hard cap evicts oldest-first, and a
//!   density factor (driven by reduced-motion) thins every emitter
//!   without changing gameplay.
//!
//! The 126 legacy `spawn_particles(x, y, count, color, symbol)`
//! call sites keep working through [`ParticleEngine::burst_legacy`],
//! now with physics and without touching the gameplay RNG.

use serde::{Deserialize, Serialize};

use super::calm::CalmChannelStats;
use super::particle::{Particle, ParticleKind};
use crate::color::Color;
use crate::snake::Point;

/// Hard cap on live particles; oldest are evicted first. Sized so a
/// death shatter plus confetti plus trail can overlap without the
/// terminal renderer drowning, and so step cost stays trivial.
pub const MAX_PARTICLES: usize = 640;

/// Density under reduced motion: bursts still read, trails and
/// ambient motes mostly stand down.
pub const REDUCED_MOTION_DENSITY: f32 = 0.25;

const CONFETTI_COLORS: [Color; 6] = [
    Color::Yellow,
    Color::Magenta,
    Color::Cyan,
    Color::Green,
    Color::Red,
    Color::White,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParticleEngine {
    particles: Vec<Particle>,
    /// Private xorshift64 state; never `Game::rng`.
    rng_state: u64,
    /// Emitter density multiplier (1.0 normal, lower for
    /// reduced motion).
    pub density: f32,
    /// Total particles spawned since reset (playtest evidence).
    pub spawned_total: u64,
    /// Peak simultaneous live particles since reset.
    pub peak: usize,
    /// Fractional ambient-mote accumulator.
    ambient_credit: f32,
    /// Calm Engine density multiplier (see `calm.rs`), re-asserted
    /// by the game every tick from the intensity dial. The
    /// standalone default is legacy Full (1.0); `Game` asserts
    /// the Balanced budget at construction.
    #[serde(default = "default_calm_density")]
    pub calm_density: f32,
    /// Calm Engine soft live ceiling: Low/Normal spawns past it
    /// drop (counted); Critical bursts always spawn.
    #[serde(default = "default_calm_soft_cap")]
    pub calm_soft_cap: usize,
    /// Calm ledger for this channel.
    #[serde(default)]
    calm_offered: u64,
    #[serde(default)]
    calm_suppressed: u64,
    /// Fractional accumulator thinning Low direct spawns
    /// (trail embers, ambient motes) by `calm_density`.
    #[serde(default)]
    calm_credit: f32,
    /// Positive while a Critical burst (death shatter) spawns:
    /// density and soft cap stand down.
    #[serde(default)]
    critical_depth: u32,
}

const fn default_calm_density() -> f32 {
    1.0
}

const fn default_calm_soft_cap() -> usize {
    usize::MAX
}

impl Default for ParticleEngine {
    fn default() -> Self {
        Self {
            particles: Vec::new(),
            rng_state: 0x9E37_79B9_7F4A_7C15,
            density: 1.0,
            spawned_total: 0,
            peak: 0,
            ambient_credit: 0.0,
            calm_density: default_calm_density(),
            calm_soft_cap: default_calm_soft_cap(),
            calm_offered: 0,
            calm_suppressed: 0,
            calm_credit: 0.0,
            critical_depth: 0,
        }
    }
}

impl ParticleEngine {
    pub fn iter(&self) -> std::slice::Iter<'_, Particle> {
        self.particles.iter()
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.particles.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.particles.is_empty()
    }

    pub fn clear(&mut self) {
        self.particles.clear();
    }

    /// Full reset for a new run: particles, counters, and a fresh
    /// (but deterministic) stream.
    pub fn reset(&mut self) {
        self.particles.clear();
        self.spawned_total = 0;
        self.peak = 0;
        self.ambient_credit = 0.0;
        self.calm_offered = 0;
        self.calm_suppressed = 0;
        self.calm_credit = 0.0;
        self.critical_depth = 0;
        self.rng_state = 0x9E37_79B9_7F4A_7C15;
    }

    /// Insert one hand-built particle (screenshot staging, tests).
    pub fn push(&mut self, particle: Particle) {
        self.insert(particle);
    }

    const fn next_u64(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    /// Uniform float in `lo..hi` from the private stream.
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "24-bit mantissa slice is exact in f32"
        )]
        let unit = (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        unit.mul_add(hi - lo, lo)
    }

    /// Scale an emitter count by density (reduced motion) and the
    /// Calm Engine density; real bursts always emit at least one
    /// particle so feedback never fully vanishes. Critical bursts
    /// spawn whole. The difference is the Calm ledger's
    /// suppressed count.
    fn scaled(&mut self, count: usize) -> usize {
        self.calm_offered += count as u64;
        if self.critical_depth > 0 {
            return count;
        }
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "emitter counts are small and density is clamped"
        )]
        let n = (count as f32
            * self.density.clamp(0.0, 1.0)
            * self.calm_density.clamp(0.0, 1.0))
        .round() as usize;
        let n = if count > 0 { n.max(1) } else { 0 };
        self.calm_suppressed += (count - n) as u64;
        n
    }

    /// Calm ledger for the particle channel (see `calm.rs`).
    #[must_use]
    pub const fn calm_stats(&self) -> CalmChannelStats {
        CalmChannelStats {
            offered: self.calm_offered,
            suppressed: self.calm_suppressed,
            coalesced: 0,
        }
    }

    fn insert(&mut self, particle: Particle) {
        // Calm arbitration (see `calm.rs`): Low direct spawns
        // (trail embers, ambient motes) thin by the dial density;
        // Low/Normal spawns past the soft cap drop. Shatter
        // fragments and confetti always land, and a Critical
        // burst in flight bypasses everything.
        if self.critical_depth == 0 {
            match particle.kind {
                ParticleKind::Mote | ParticleKind::Trail => {
                    self.calm_offered += 1;
                    self.calm_credit += self.calm_density.clamp(0.0, 1.0);
                    if self.calm_credit < 1.0 {
                        self.calm_suppressed += 1;
                        return;
                    }
                    self.calm_credit -= 1.0;
                    if self.particles.len() >= self.calm_soft_cap {
                        self.calm_suppressed += 1;
                        return;
                    }
                },
                ParticleKind::Spark | ParticleKind::Ring | ParticleKind::Dust => {
                    if self.particles.len() >= self.calm_soft_cap {
                        self.calm_suppressed += 1;
                        return;
                    }
                },
                ParticleKind::Confetti | ParticleKind::Shatter => {},
            }
        }
        if self.particles.len() >= MAX_PARTICLES {
            // Evict the oldest quarter in one drain so a shatter
            // burst does not pay an O(n) shift per particle.
            let evict = MAX_PARTICLES / 4;
            self.particles.drain(..evict);
        }
        self.particles.push(particle);
        self.spawned_total += 1;
        self.peak = self.peak.max(self.particles.len());
    }

    /// Radial burst of one kind/color around a point.
    #[expect(
        clippy::too_many_arguments,
        reason = "emitter spec is clearer flat than as a one-off struct"
    )]
    fn radial(
        &mut self,
        x: f32,
        y: f32,
        count: usize,
        kind: ParticleKind,
        color: Color,
        speed: (f32, f32),
        life: (f32, f32),
        size: f32,
    ) {
        for _ in 0..self.scaled(count) {
            let angle = self.range(0.0, std::f32::consts::TAU);
            let v = self.range(speed.0, speed.1);
            let mut p = Particle::new(
                x,
                y,
                angle.cos() * v,
                angle.sin() * v * 0.7,
                self.range(life.0, life.1),
                kind,
                color,
            );
            p.size = size * self.range(0.7, 1.3);
            p.flutter = self.range(0.0, std::f32::consts::TAU);
            self.insert(p);
        }
    }

    /// Legacy `spawn_particles` semantics: `count` dots of one
    /// color/symbol. Now with spark physics, glyph aging, the cap,
    /// and zero gameplay-RNG consumption. The caller's symbol is
    /// kept while the particle is fresh.
    pub fn burst_legacy(&mut self, x: f32, y: f32, count: usize, color: Color, symbol: char) {
        for _ in 0..self.scaled(count) {
            let angle = self.range(0.0, std::f32::consts::TAU);
            let v = self.range(0.2, 1.5);
            let mut p = Particle::new(
                x,
                y,
                angle.cos() * v,
                angle.sin() * v * 0.7,
                self.range(5.0, 15.0),
                ParticleKind::Spark,
                color,
            );
            p.symbol = symbol;
            self.insert(p);
        }
    }

    /// Eating: a spark burst plus an expanding ring, both scaling
    /// with the combo chain so a hot streak *looks* hotter.
    pub fn eat_burst(&mut self, x: f32, y: f32, chain: u32) {
        let heat = chain.min(20);
        self.radial(
            x,
            y,
            10 + heat as usize,
            ParticleKind::Spark,
            Color::Yellow,
            (0.25, 0.9),
            (6.0, 14.0),
            1.0,
        );
        self.ring(x, y, Color::Green, 8 + heat as usize / 2);
    }

    /// An expanding ring of evenly spaced particles.
    pub fn ring(&mut self, x: f32, y: f32, color: Color, count: usize) {
        let n = self.scaled(count);
        for i in 0..n {
            #[expect(
                clippy::cast_precision_loss,
                reason = "ring counts are small"
            )]
            let angle = std::f32::consts::TAU * i as f32 / n.max(1) as f32;
            let mut p = Particle::new(
                x,
                y,
                angle.cos() * 0.55,
                angle.sin() * 0.38,
                9.0,
                ParticleKind::Ring,
                color,
            );
            p.size = 0.8;
            self.insert(p);
        }
    }

    /// Death: the whole body shatters — fragments spray from every
    /// few segments, fall hard, and bounce off the floor.
    pub fn death_shatter(&mut self, body: &[Point], color: Color) {
        if body.is_empty() {
            return;
        }
        // Critical burst: the Calm arbiter never thins a death.
        self.critical_depth += 1;
        let step = (body.len() / 24).max(1);
        for segment in body.iter().step_by(step) {
            self.radial(
                f32::from(segment.x),
                f32::from(segment.y),
                3,
                ParticleKind::Shatter,
                color,
                (0.15, 0.8),
                (10.0, 22.0),
                1.2,
            );
        }
        let head = body[0];
        self.ring(f32::from(head.x), f32::from(head.y), Color::Red, 16);
        self.critical_depth -= 1;
    }

    /// Level-up: a fountain of confetti from the head plus a ring.
    pub fn level_up_fountain(&mut self, x: f32, y: f32) {
        for _ in 0..self.scaled(36) {
            let color = CONFETTI_COLORS[(self.next_u64() % 6) as usize];
            let mut p = Particle::new(
                x + self.range(-1.5, 1.5),
                y,
                self.range(-0.45, 0.45),
                self.range(-1.15, -0.55),
                self.range(14.0, 26.0),
                ParticleKind::Confetti,
                color,
            );
            p.flutter = self.range(0.0, std::f32::consts::TAU);
            self.insert(p);
        }
        self.ring(x, y, Color::Cyan, 18);
    }

    /// Contract completed: confetti volley that grows with streak.
    pub fn contract_confetti(&mut self, x: f32, y: f32, streak: u32) {
        let count = 24 + (streak.min(12) * 3) as usize;
        for _ in 0..self.scaled(count) {
            let color = CONFETTI_COLORS[(self.next_u64() % 6) as usize];
            let mut p = Particle::new(
                x + self.range(-3.0, 3.0),
                y + self.range(-1.0, 1.0),
                self.range(-0.6, 0.6),
                self.range(-1.0, -0.3),
                self.range(12.0, 24.0),
                ParticleKind::Confetti,
                color,
            );
            p.flutter = self.range(0.0, std::f32::consts::TAU);
            self.insert(p);
        }
    }

    /// Contract failed: a small grey puff that sinks and dies.
    pub fn contract_puff(&mut self, x: f32, y: f32) {
        self.radial(
            x,
            y,
            12,
            ParticleKind::Dust,
            Color::DarkGrey,
            (0.08, 0.35),
            (8.0, 16.0),
            1.1,
        );
    }

    /// Arena shift: dust kicked off a sample of the newly raised
    /// walls so the pattern change reads as physical.
    pub fn arena_dust(&mut self, walls: &[Point]) {
        if walls.is_empty() {
            return;
        }
        let step = (walls.len() / 28).max(1);
        for cell in walls.iter().step_by(step) {
            self.radial(
                f32::from(cell.x),
                f32::from(cell.y),
                2,
                ParticleKind::Dust,
                Color::Grey,
                (0.05, 0.3),
                (6.0, 13.0),
                1.0,
            );
        }
    }

    /// Ghost split: gold flash when ahead of the ghost, cyan when
    /// behind, at the head.
    pub fn ghost_flash(&mut self, x: f32, y: f32, ahead: bool) {
        let color = if ahead { Color::Yellow } else { Color::Cyan };
        self.radial(
            x,
            y,
            8,
            ParticleKind::Spark,
            color,
            (0.3, 0.8),
            (5.0, 10.0),
            0.9,
        );
    }

    /// One ember of head trail; callers emit per tick while the
    /// combo is hot or the snake sprints. Stands down entirely
    /// under reduced motion.
    pub fn trail_ember(&mut self, x: f32, y: f32, chain: u32) {
        if self.density < 0.5 {
            return;
        }
        let color = if chain >= 10 {
            Color::Magenta
        } else if chain >= 5 {
            Color::Yellow
        } else {
            Color::Cyan
        };
        let mut p = Particle::new(
            x + self.range(-0.3, 0.3),
            y + self.range(-0.3, 0.3),
            self.range(-0.06, 0.06),
            self.range(-0.1, -0.02),
            self.range(5.0, 9.0),
            ParticleKind::Trail,
            color,
        );
        p.size = f32::from(u8::try_from(chain.min(20)).unwrap_or(20)).mul_add(0.02, 0.7);
        self.insert(p);
    }

    /// Speed streaks streaming off the head opposite travel while
    /// sprinting; density and length scale with the momentum tier.
    /// Stands down entirely under reduced motion.
    pub fn speed_streak(
        &mut self,
        x: f32,
        y: f32,
        direction: crate::snake::Direction,
        tier: u8,
    ) {
        if self.density < 0.5 {
            return;
        }
        let (dx, dy): (f32, f32) = match direction {
            crate::snake::Direction::Up => (0.0, 1.0),
            crate::snake::Direction::Down => (0.0, -1.0),
            crate::snake::Direction::Left => (1.0, 0.0),
            crate::snake::Direction::Right => (-1.0, 0.0),
        };
        let count = 1 + usize::from(tier.min(2));
        let color = if tier >= 2 {
            Color::Yellow
        } else if tier == 1 {
            Color::Cyan
        } else {
            Color::White
        };
        for _ in 0..count {
            let speed = f32::from(tier.min(2)).mul_add(0.18, self.range(0.35, 0.6));
            let mut p = Particle::new(
                x + self.range(-0.35, 0.35),
                y + self.range(-0.35, 0.35),
                dx.mul_add(speed, self.range(-0.04, 0.04)),
                dy.mul_add(speed, self.range(-0.04, 0.04)),
                self.range(4.0, 8.0),
                ParticleKind::Trail,
                color,
            );
            p.size = f32::from(tier.min(2)).mul_add(0.25, 0.8);
            self.insert(p);
        }
    }

    /// Ambient motes: a slow trickle of drifting dust across the
    /// board so empty space still breathes. Rate scales with board
    /// area; stands down under reduced motion.
    pub fn ambient(&mut self, width: u16, height: u16) {
        if self.density < 0.5 || width < 4 || height < 4 {
            return;
        }
        self.ambient_credit += f32::from(width) * f32::from(height) / 2600.0;
        #[expect(
            clippy::while_float,
            reason = "credit accumulator drains by exactly 1.0 per mote"
        )]
        while self.ambient_credit >= 1.0 {
            self.ambient_credit -= 1.0;
            let mut p = Particle::new(
                self.range(1.0, f32::from(width - 1)),
                self.range(1.0, f32::from(height - 1)),
                self.range(-0.03, 0.03),
                self.range(-0.02, 0.01),
                self.range(40.0, 90.0),
                ParticleKind::Mote,
                Color::DarkGrey,
            );
            p.size = 0.45;
            p.flutter = self.range(0.0, std::f32::consts::TAU);
            self.insert(p);
        }
    }

    /// Biome air (see `biome.rs`): petals drift, snow falls,
    /// embers rise, spores hang, sparkles twinkle. Same trickle
    /// budget as ambient motes, scaled by the biome's rate; stands
    /// down under reduced motion.
    pub fn biome_ambient(
        &mut self,
        width: u16,
        height: u16,
        spec: super::biome::AmbientSpec,
    ) {
        if self.density < 0.5 || width < 4 || height < 4 {
            return;
        }
        self.ambient_credit = (f32::from(width) * f32::from(height) / 2600.0)
            .mul_add(spec.rate, self.ambient_credit);
        #[expect(
            clippy::while_float,
            reason = "credit accumulator drains by exactly 1.0 per mote"
        )]
        while self.ambient_credit >= 1.0 {
            self.ambient_credit -= 1.0;
            // Rising air (embers/spores) spawns low; falling air
            // (snow/petals) spawns high, so the board fills evenly.
            let y = if spec.vy < 0.0 {
                self.range(f32::from(height) * 0.5, f32::from(height - 1))
            } else {
                self.range(1.0, f32::from(height) * 0.5)
            };
            let mut p = Particle::new(
                self.range(1.0, f32::from(width - 1)),
                y,
                self.range(-0.04, 0.04),
                spec.vy * self.range(0.7, 1.3),
                self.range(50.0, 110.0),
                ParticleKind::Mote,
                spec.color,
            );
            p.symbol = spec.glyph;
            p.size = 0.55;
            p.flutter = self.range(0.0, std::f32::consts::TAU);
            self.insert(p);
        }
    }

    /// Advance every particle one tick: gravity, drag, flutter,
    /// floor/wall bounce, glyph aging, and culling.
    pub fn step(&mut self, width: u16, height: u16) {
        let max_x = f32::from(width.saturating_sub(1));
        let max_y = f32::from(height.saturating_sub(1));
        for p in &mut self.particles {
            p.vy += p.gravity;
            p.vx *= p.drag;
            p.vy *= p.drag;
            if matches!(p.kind, ParticleKind::Confetti | ParticleKind::Mote) {
                p.flutter += 0.35;
                p.vx = p.flutter.sin().mul_add(0.012, p.vx);
            }
            p.x += p.vx;
            p.y += p.vy;
            // Bounce off the board interior; fragments keep half
            // their energy, everything else just stops at the wall.
            if p.x < 1.0 {
                p.x = 1.0;
                p.vx = p.vx.abs() * 0.5;
            } else if p.x > max_x - 1.0 {
                p.x = max_x - 1.0;
                p.vx = -p.vx.abs() * 0.5;
            }
            if p.y < 1.0 {
                p.y = 1.0;
                p.vy = p.vy.abs() * 0.5;
            } else if p.y > max_y - 1.0 {
                p.y = max_y - 1.0;
                p.vy = -p.vy.abs() * 0.45;
                p.vx *= 0.8;
            }
            p.lifetime -= 1.0;
            if p.life_frac() <= 0.66 {
                p.symbol = p.aged_symbol();
            }
        }
        self.particles.retain(|p| p.lifetime > 0.0);
    }
}

impl<'a> IntoIterator for &'a ParticleEngine {
    type Item = &'a Particle;
    type IntoIter = std::slice::Iter<'a, Particle>;

    fn into_iter(self) -> Self::IntoIter {
        self.particles.iter()
    }
}
