//! Scene composition:
//!
//! Turns a `Game` snapshot into the colors every
//! renderer paints with — shaded floor, gradient border, gradient snake,
//! pulsing food. Terminal, web, and the screenshot rasterizer all ask the
//! scene instead of hard-coding their own flat colors, which is how the
//! board stops looking like white squares on a black void.

use super::lighting::{vignette, Light, Lighting};
use super::palette::{legacy_rgb, Rgb, ThemePalette};
use crate::accessibility::VisionMode;
use crate::game::{Biome, Game, Particle, TimeOfDay};

/// Everything needed to shade one frame.
#[derive(Clone, Debug)]
pub struct Scene {
    pub palette: ThemePalette,
    /// Vision adaptation applied to this frame (see
    /// `crate::accessibility`); renderers adapt legacy colors with it.
    pub vision: VisionMode,
    pub lighting: Lighting,
    /// Shadow Engine sunlight map (see `game/shadow.rs`): one
    /// 0..=255 level per cell, row-major. Empty before the first
    /// shadow tick (menu backdrop), meaning unoccluded.
    pub sun_map: Vec<u8>,
    /// Sun phase tint/ambient for this frame.
    pub sun_phase: crate::game::SunPhase,
    /// Umbral active: the head's light burns violet.
    pub umbral: bool,
    /// Seconds since the run started; drives pulses and shimmer.
    pub phase: f32,
    /// The sky as paint (see `sky_paint.rs`): ambient and the
    /// per-cell floor wash follow the effective front/weather,
    /// the same precedence the land feels.
    pub sky: super::sky_paint::SkyPaint,
    pub width: u16,
    pub height: u16,
}

impl Scene {
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one light per board actor, kept together"
    )]
    pub fn from_game(game: &Game) -> Self {
        let vision = game.stats.accessibility.vision;
        // Biome identity (see `biome.rs`): floor/border/accent blend
        // from the previous biome to the current one over the
        // migration transition, then vision adaptation applies on
        // top so color-vision modes keep working in every place.
        let palette = vision.adapt_palette(biome_blended_palette(game));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Animation phase does not need f64 precision"
        )]
        let phase = game.start_time.elapsed().as_secs_f64() as f32;

        let sun_phase = game.shadow.sun().phase;
        // Sky paint: ambient follows the effective sky (mode
        // weather wins, else the season front), so a Rain front
        // darkens the board it is flooding and a Heatwave glares
        // on the ground it is wilting — before this, ambient
        // read only mode weather and every front painted noon.
        let head_cell = game.snake.head();
        let sky = super::sky_paint::SkyPaint::effective(
            game.weather,
            game.season.front,
            game.season.intensity,
            (head_cell.x, head_cell.y),
        );
        let ambient = biome_ambient(game)
            * sun_phase.ambient()
            * match game.time_of_day {
                TimeOfDay::Day => 1.0,
                TimeOfDay::Night => 0.45,
            }
            * sky.ambient_factor();
        let mut lighting = Lighting::new(ambient);

        // The snake carries its own light: the board is brightest where
        // the action is, and the head reads as the focal point.
        let head = game.snake.head();
        // Danger Sense: as escape space closes, the head's light
        // pool reddens and tightens — the trap is visible on the
        // floor before it is fatal (see `danger.rs`).
        let danger = game.danger.assessment.score;
        let heartbeat = if danger >= 0.45 {
            0.5f32.mul_add((phase * danger.mul_add(8.0, 6.0)).sin(), 0.5)
        } else {
            0.0
        };
        // Momentum Engine: sprinting stretches the head's light
        // pool and shifts it cyan (Surge) to gold (Overdrive);
        // danger red still wins as the trap closes.
        let momentum_tier = if game.momentum.sprinting {
            game.momentum.tier.level()
        } else {
            0
        };
        let momentum_color = match momentum_tier {
            2 => super::palette::Rgb::new(255, 210, 80),
            1 => super::palette::Rgb::new(120, 230, 255),
            _ => palette.snake_head,
        };
        let head_color = palette
            .snake_head
            .lerp(momentum_color, f32::from(momentum_tier) * 0.45)
            .lerp(
                super::palette::Rgb::new(160, 90, 255),
                if game.shadow.umbral() { 0.75 } else { 0.0 },
            )
            .lerp(super::palette::Rgb::new(255, 40, 30), danger * 0.85);
        lighting.add(Light {
            x: f32::from(head.x),
            y: f32::from(head.y),
            radius: heartbeat.mul_add(
                0.8,
                danger.mul_add(-2.5, f32::from(momentum_tier).mul_add(1.4, 7.5)),
            ),
            intensity: heartbeat.mul_add(
                0.2,
                danger.mul_add(0.45, f32::from(momentum_tier).mul_add(0.12, 0.55)),
            ),
            color: head_color,
        });
        if let Some(p2) = &game.player2 {
            let h = p2.head();
            lighting.add(Light {
                x: f32::from(h.x),
                y: f32::from(h.y),
                radius: 6.0,
                intensity: 0.4,
                color: palette.accent,
            });
        }
        for bot in game.bots.iter().take(8) {
            let h = bot.head();
            lighting.add(Light {
                x: f32::from(h.x),
                y: f32::from(h.y),
                radius: 5.0,
                intensity: 0.3,
                color: palette.accent,
            });
        }

        // Live rivals carry their own colored light, so a racer
        // entering your peripheral vision reads before its glyphs do.
        for rival in game.rivals.rivals.iter().filter(|r| r.alive) {
            if let Some(h) = rival.head() {
                let (r, g, b) = rival.personality.rgb();
                lighting.add(Light {
                    x: f32::from(h.x),
                    y: f32::from(h.y),
                    radius: 5.5,
                    intensity: 0.4,
                    color: super::palette::Rgb::new(r, g, b),
                });
            }
        }

        // Food pulses: its halo breathes so the eye finds the goal even
        // across a crowded board.
        let pulse = Self::pulse(phase);
        lighting.add(Light {
            x: f32::from(game.food.x),
            y: f32::from(game.food.y),
            radius: pulse.mul_add(1.5, 4.0),
            intensity: pulse.mul_add(0.25, 0.45),
            color: palette.food,
        });

        add_biome_terrain_lights(game, &mut lighting);
        add_forage_lights(game, &mut lighting);
        add_remnant_lights(game, &mut lighting);
        add_coilcraft_lights(game, &mut lighting);
        add_wayfinder_lights(game, &mut lighting);
        add_reflex_lights(game, &mut lighting);
        add_territory_lights(game, &mut lighting);
        add_hunt_lights(game, &mut lighting);
        add_season_lights(game, &mut lighting);
        add_digestion_lights(game, &mut lighting);

        // Particle bursts glow briefly where they erupt.
        for p in game.particles.iter().take(24) {
            let frac = if p.max_lifetime > 0.0 {
                (p.lifetime / p.max_lifetime).clamp(0.0, 1.0)
            } else {
                0.0
            };
            if frac > 0.05 {
                lighting.add(Light {
                    x: p.x,
                    y: p.y,
                    radius: 2.5,
                    intensity: 0.35 * frac,
                    color: legacy_rgb(p.color),
                });
            }
        }

        Self {
            palette,
            vision,
            lighting,
            sun_map: game.shadow.sun_map.clone(),
            sun_phase,
            umbral: game.shadow.umbral(),
            phase,
            sky,
            width: game.width,
            height: game.height,
        }
    }

    /// A `0.0..=1.0` breathing pulse, one cycle every ~1.6 seconds.
    #[must_use]
    pub fn pulse(phase: f32) -> f32 {
        0.5f32.mul_add((phase * 3.9).sin(), 0.5)
    }

    /// Shaded floor color for one cell: vertical gradient, checkerboard
    /// texture, vignette, ambient, and whatever light pools reach it.
    #[must_use]
    pub fn floor_rgb(&self, x: u16, y: u16) -> Rgb {
        let (fx, fy) = (f32::from(x), f32::from(y));
        let vertical = if self.height > 1 {
            fy / f32::from(self.height - 1)
        } else {
            0.0
        };
        let mut color = self
            .palette
            .floor_deep
            .lerp(self.palette.floor_light, vertical);
        // Checkerboard gives the floor scale and makes motion readable.
        if (x + y).is_multiple_of(2) {
            color = color.scale(1.18);
        }
        color = color.scale(
            vignette(fx, fy, f32::from(self.width), f32::from(self.height))
                * self.lighting.ambient,
        );
        // Shadow Engine: sunlight reaching this cell scales and
        // tints the floor — dawn/dusk warmth, night blue, and the
        // dark side of every wall and body segment.
        let sun = self.sun_level(x, y);
        let (tr, tg, tb) = self.sun_phase.tint();
        let shade = 0.70f32.mul_add(sun, 0.30);
        color = color.tint_scale(shade * tr, shade * tg, shade * tb);
        // Sky wash before light pools: rain streaks, snow
        // blanket, heat shimmer, fog veil take the ground,
        // then the head's light still glows through it.
        let (wash, wash_strength) = self.sky.wash(x, y, self.phase);
        if wash_strength > 0.0 {
            color = color.lerp(wash, wash_strength.clamp(0.0, 0.85));
        }
        let (tint, strength) = self.lighting.tint_at(fx, fy);
        color.lit_by(tint, strength * 0.35)
    }

    /// How strongly light pools cover a cell; the terminal renderer maps
    /// this to glyph density so pools are visible even without a
    /// background fill.
    #[must_use]
    pub fn light_density(&self, x: u16, y: u16) -> f32 {
        // Light pools still glow in shade (the head carries its
        // own), but a pool on shadowed floor reads dimmer.
        self.lighting.brightness_at(f32::from(x), f32::from(y))
            * 0.55f32.mul_add(self.sun_level(x, y), 0.45)
    }

    /// Sunlight at a cell as 0.0..=1.0 from the Shadow Engine map;
    /// 1.0 before the first shadow tick.
    #[must_use]
    pub fn sun_level(&self, x: u16, y: u16) -> f32 {
        if x >= self.width || y >= self.height {
            return 1.0;
        }
        let idx = usize::from(y) * usize::from(self.width) + usize::from(x);
        self.sun_map
            .get(idx)
            .map_or(1.0, |level| f32::from(*level) / 255.0)
    }

    /// Border color at perimeter position `t` (`0.0..=1.0` around the
    /// board), sweeping the theme's border gradient.
    #[must_use]
    pub fn border_rgb(&self, t: f32) -> Rgb {
        let wave = 0.5f32.mul_add((self.phase.mul_add(0.03, t) * std::f32::consts::TAU).sin(), 0.5);
        self.palette
            .border_a
            .lerp(self.palette.border_b, wave)
            .scale(0.25f32.mul_add(self.lighting.ambient, 0.75))
    }

    /// Snake segment color: bright head fading along the body to the
    /// tail, so length and direction read at a glance.
    #[must_use]
    pub fn snake_rgb(&self, index: usize, len: usize) -> Rgb {
        let t = if len > 1 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Segment index ratio does not need exact precision"
            )]
            let ratio = index as f32 / (len - 1) as f32;
            ratio
        } else {
            0.0
        };
        let base = self.palette.snake_head.lerp(self.palette.snake_tail, t);
        if index == 0 {
            base.scale(1.15)
        } else {
            base
        }
    }

    /// Food color at the current pulse phase.
    #[must_use]
    pub fn food_rgb(&self) -> Rgb {
        self.palette
            .food
            .scale(0.45f32.mul_add(Self::pulse(self.phase), 0.85))
    }

    /// Obstacle color shaded by the light reaching its cell, so hazards
    /// near the snake pop and distant ones recede.
    #[must_use]
    pub fn obstacle_rgb(&self, x: u16, y: u16) -> Rgb {
        let light = self.light_density(x, y);
        self.palette
            .obstacle
            .scale((0.55 + light).clamp(0.55, 1.25) * self.lighting.ambient.max(0.6))
    }

    /// Particle color fading with its remaining lifetime instead of
    /// snapping to grey at an arbitrary threshold.
    #[must_use]
    pub fn particle_rgb(&self, particle: &Particle) -> Rgb {
        let frac = if particle.max_lifetime > 0.0 {
            (particle.lifetime / particle.max_lifetime).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.vision
            .adapt_rgb(legacy_rgb(particle.color))
            .scale(0.95f32.mul_add(frac, 0.25))
    }
}

/// Theme palette with the current biome's identity blended in:
/// previous biome -> current biome by the transition factor, then
/// into the theme by the biome's strength. Snake/food/obstacle
/// stops stay the theme's, so the actors never change identity —
/// only the place does.
fn biome_blended_palette(game: &Game) -> ThemePalette {
    let mut palette = ThemePalette::for_theme(game.theme);
    if !crate::game::BiomeDirector::mode_supported(game.mode) {
        return palette;
    }
    let blend = game.biome.blend();
    let from = game.biome.previous.palette();
    let to = game.biome.current.palette();
    let strength = (to.strength - from.strength).mul_add(blend, from.strength);
    let stop = |a: (u8, u8, u8), b: (u8, u8, u8)| {
        Rgb::new(a.0, a.1, a.2).lerp(Rgb::new(b.0, b.1, b.2), blend)
    };
    palette.floor_deep = palette
        .floor_deep
        .lerp(stop(from.floor_deep, to.floor_deep), strength);
    palette.floor_light = palette
        .floor_light
        .lerp(stop(from.floor_light, to.floor_light), strength);
    palette.border_a = palette
        .border_a
        .lerp(stop(from.border_a, to.border_a), strength);
    palette.border_b = palette
        .border_b
        .lerp(stop(from.border_b, to.border_b), strength);
    palette.accent = palette
        .accent
        .lerp(stop(from.accent, to.accent), strength);
    palette
}

/// Ambient-light multiplier from the biome: the Abyssal Deep is
/// near-dark unless a glowshroom flare is burning.
fn biome_ambient(game: &Game) -> f32 {
    if !crate::game::BiomeDirector::mode_supported(game.mode) {
        return 1.0;
    }
    let blend = game.biome.blend();
    let from = game.biome.previous.palette().ambient;
    let to = game.biome.current.palette().ambient;
    let mut ambient = (to - from).mul_add(blend, from);
    if game.biome.light_flare_ticks > 0 {
        ambient = ambient.max(0.85);
    }
    ambient
}

/// Terrain light sources (see `biome.rs`): glowshrooms light the
/// Abyssal Deep, vents burn by cycle state, crystals sparkle.
fn add_biome_terrain_lights(game: &Game, lighting: &mut Lighting) {
    // Biome terrain glows where it matters: glowshrooms are
    // light sources in the Abyssal Deep, warning/erupting vents
    // burn, crystals sparkle. Dormant tiles stay quiet.
    for tile in &game.biome.tiles {
        let (radius, intensity) = match game.biome.current {
            Biome::AbyssalDeep => (4.5, 0.55),
            Biome::CrystalCavern => (2.5, 0.3),
            Biome::EmberWastes => {
                match crate::game::vent_state(*tile, game.tick_counter) {
                    crate::game::VentState::Erupting => (4.0, 0.7),
                    crate::game::VentState::Warning => (2.5, 0.35),
                    crate::game::VentState::Dormant => (1.5, 0.12),
                }
            }
            Biome::Meadow | Biome::Frostfall => (2.0, 0.18),
        };
        let (r, g, b) = game.biome.current.palette().accent;
        lighting.add(Light {
            x: f32::from(tile.point.x),
            y: f32::from(tile.point.y),
            radius,
            intensity,
            color: Rgb::new(r, g, b),
        });
    }
}

/// Forage light sources (see `forage.rs`): golden patches are
/// lanterns worth routing for, ripe patches glow faintly in species
/// color, sprouts and rotten patches stay dark.
fn add_forage_lights(game: &Game, lighting: &mut Lighting) {
    for patch in &game.forage.patches {
        let stage = patch.stage();
        let (radius, intensity) = match stage {
            crate::game::ForageStage::Golden => (5.0, 0.65),
            crate::game::ForageStage::Ripe => (2.2, 0.22),
            crate::game::ForageStage::Sprout | crate::game::ForageStage::Rotten => {
                continue;
            }
        };
        let (r, g, b) = patch.species.color(stage);
        lighting.add(Light {
            x: f32::from(patch.point.x),
            y: f32::from(patch.point.y),
            radius,
            intensity,
            color: Rgb::new(r, g, b),
        });
    }
}

/// Remnant light sources (see `remnant.rs`): a fresh heart is a
/// lantern worth routing for, soul shards glow faintly in kind
/// color, ghost shards and graves stay dark.
fn add_remnant_lights(game: &Game, lighting: &mut Lighting) {
    for shard in &game.remnant.shards {
        let fade = shard.fade();
        let (radius, intensity) = match (shard.kind, fade) {
            (crate::game::RemnantKind::Heart, crate::game::RemnantFade::Fresh) => {
                (5.5, 0.7)
            }
            (crate::game::RemnantKind::Heart, _) => (3.0, 0.35),
            (crate::game::RemnantKind::Soul, crate::game::RemnantFade::Fresh) => {
                (2.4, 0.25)
            }
            _ => continue,
        };
        let (r, g, b) = shard.kind.color(fade);
        lighting.add(Light {
            x: f32::from(shard.point.x),
            y: f32::from(shard.point.y),
            radius,
            intensity,
            color: Rgb::new(r, g, b),
        });
    }
}

/// Coilcraft light sources (see `coilcraft.rs`): an armed guard is a
/// cyan lantern on the head, phasing glows pale green, and a fresh
/// husk keeps a faint light where the old body lies.
fn add_coilcraft_lights(game: &Game, lighting: &mut Lighting) {
    let head = game.snake.head();
    if game.coilcraft.guard_active() {
        lighting.add(Light {
            x: f32::from(head.x),
            y: f32::from(head.y),
            radius: 5.0,
            intensity: 0.55,
            color: Rgb::new(95, 212, 255),
        });
    } else if game.coilcraft.phase_active() {
        lighting.add(Light {
            x: f32::from(head.x),
            y: f32::from(head.y),
            radius: 4.0,
            intensity: 0.4,
            color: Rgb::new(174, 242, 188),
        });
    }
    if let Some(husk_head) = game.coilcraft.husk.first() {
        lighting.add(Light {
            x: f32::from(husk_head.x),
            y: f32::from(husk_head.y),
            radius: 3.0,
            intensity: 0.25,
            color: Rgb::new(170, 220, 180),
        });
    }
}

/// Wayfinder light sources (see `wayfinder.rs`): the trail target
/// carries a small lantern in its kind color (magenta when a rival
/// is closer), and the next breadcrumb glows faintly so the first
/// step reads even in a dark biome.
fn add_wayfinder_lights(game: &Game, lighting: &mut Lighting) {
    let Some(target) = game.wayfinder.target else {
        return;
    };
    let (r, g, b) = game.wayfinder.trail_color();
    lighting.add(Light {
        x: f32::from(target.point.x),
        y: f32::from(target.point.y),
        radius: 3.2,
        intensity: 0.4,
        color: Rgb::new(r, g, b),
    });
    if let Some(next) = game.wayfinder.next_step()
        && next != target.point
    {
        lighting.add(Light {
            x: f32::from(next.x),
            y: f32::from(next.y),
            radius: 2.0,
            intensity: 0.22,
            color: Rgb::new(r, g, b),
        });
    }
}

/// Reflex light sources (see `reflex.rs`): a charged, armed reflex
/// pools electric cyan light around the head — brighter as the
/// meter fills, so "the dodge is ready" reads in a dark biome —
/// and each afterimage keeps a small spark where the dodge left it.
fn add_reflex_lights(game: &Game, lighting: &mut Lighting) {
    let (r, g, b) = crate::game::Reflex::color();
    if game.reflex.armed && game.reflex.charged() {
        let head = game.snake.head();
        let charge = (game.reflex.meter / crate::game::REFLEX_MAX).clamp(0.0, 1.0);
        lighting.add(Light {
            x: f32::from(head.x),
            y: f32::from(head.y),
            radius: charge.mul_add(1.6, 2.6),
            intensity: charge.mul_add(0.3, 0.22),
            color: Rgb::new(r, g, b),
        });
    }
    for image in &game.reflex.afterimages {
        lighting.add(Light {
            x: f32::from(image.point.x),
            y: f32::from(image.point.y),
            radius: 2.2,
            intensity: 0.4 * image.fade(),
            color: Rgb::new(r, g, b),
        });
    }
}

/// Territory light (see `territory.rs`): held turf glows faintly
/// emerald from its centroid, radius and intensity growing with
/// coverage, so a claimed quarter of the board reads as home
/// ground in a dark biome without a light per painted cell.
fn add_territory_lights(game: &Game, lighting: &mut Lighting) {
    if !game.territory.visible {
        return;
    }
    let coverage = game.territory.coverage_permille();
    if coverage < 50 {
        return;
    }
    let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0.0f32);
    for y in 1..game.height.saturating_sub(1) {
        for x in 1..game.width.saturating_sub(1) {
            let point = crate::snake::Point { x, y };
            if game.territory.owner_at(point) == crate::game::TURF_PLAYER {
                sx += f32::from(x);
                sy += f32::from(y);
                n += 1.0;
            }
        }
    }
    if n == 0.0 {
        return;
    }
    let (r, g, b) = crate::game::Territory::color(crate::game::TURF_PLAYER);
    #[expect(clippy::cast_precision_loss, reason = "coverage permille is small")]
    let share = coverage as f32 / 1000.0;
    lighting.add(Light {
        x: sx / n,
        y: sy / n,
        radius: share.mul_add(10.0, 4.0),
        intensity: share.mul_add(0.35, 0.10),
        color: Rgb::new(r, g, b),
    });
}

/// Hunt light sources (see `hunt.rs`): fleeing prey are lanterns
/// worth chasing in a dark biome, grazing prey glow faintly in
/// species color, winded prey gutter low.
fn add_hunt_lights(game: &Game, lighting: &mut Lighting) {
    for prey in &game.hunt.prey {
        let (radius, intensity) = match prey.mood() {
            crate::game::PreyMood::Fleeing => (4.5, 0.6),
            crate::game::PreyMood::Alert => (2.6, 0.3),
            crate::game::PreyMood::Grazing => (2.0, 0.18),
            crate::game::PreyMood::Winded => (1.6, 0.12),
        };
        let (r, g, b) = prey.species.color();
        lighting.add(Light {
            x: f32::from(prey.point.x),
            y: f32::from(prey.point.y),
            radius,
            intensity,
            color: Rgb::new(r, g, b),
        });
    }
}

/// Season light (see `season.rs`): the sky itself is a light
/// source — a wide, soft front-colored glow over the head,
/// brighter and tighter when attunement is ready, so the
/// weather reads in a dark biome before the HUD does.
fn add_season_lights(game: &Game, lighting: &mut Lighting) {
    if game.season.front == crate::game::Front::Clear
        && !game.season.attune_ready()
    {
        return;
    }
    let head = game.snake.head();
    let (r, g, b) = game.season.front.color();
    let (radius, intensity) = if game.season.attune_ready() {
        (6.0, 0.55)
    } else {
        (9.0, 0.28)
    };
    lighting.add(Light {
        x: f32::from(head.x),
        y: f32::from(head.y),
        radius,
        intensity,
        color: Rgb::new(r, g, b),
    });
}

/// Digestion light (see `digestion.rs`): the largest meal in
/// the gut glows softly through the body carrying it, brighter
/// in gut view, so a feast reads in a dark biome.
fn add_digestion_lights(game: &Game, lighting: &mut Lighting) {
    let Some(bolus) = game.digestion.largest() else {
        return;
    };
    let Some(point) = game.snake.body.get(bolus.segment(game.snake.body.len())) else {
        return;
    };
    let (r, g, b) = bolus.kind.color();
    let (radius, intensity) = if game.digestion.gut_view {
        (4.5, 0.55)
    } else {
        (3.0, 0.3)
    };
    lighting.add(Light {
        x: f32::from(point.x),
        y: f32::from(point.y),
        radius,
        intensity: intensity * bolus.swell(),
        color: Rgb::new(r, g, b),
    });
}
