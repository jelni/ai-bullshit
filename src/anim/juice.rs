//! Juice: the feedback layer that makes events *felt*.
//!
//! Trauma-based screen shake, color flashes, squash-and-stretch on
//! the head, and rising score popups. Driven by the same
//! [`AudioEvent`]s the sound
//! engine consumes, so what you hear and what you see can never drift
//! apart: one event stream, two senses.

use super::easing::Easing;
use super::motion::FPos;
use crate::audio::AudioEvent;
use crate::game::calm::{CalmChannelStats, CalmPriority, audio_priority};
use crate::render::Rgb;

/// A rising, fading text popup anchored to a board cell ("+24", "x8",
/// "LEVEL UP"). Renderers draw it wherever they can put text; the
/// animation math (rise, scale pop, fade) lives here.
#[derive(Clone, Debug)]
pub struct Popup {
    pub text: String,
    pub at: FPos,
    pub color: Rgb,
    /// Seconds alive so far.
    pub age: f32,
    /// Total lifetime in seconds.
    pub life: f32,
    /// Calm Engine priority (see `calm.rs`): decides who keeps a
    /// slot when the popup budget is full.
    pub priority: CalmPriority,
}

impl Popup {
    /// `0.0` at birth, `1.0` when it should be removed.
    #[must_use]
    pub fn progress(&self) -> f32 {
        if self.life > 0.0 {
            (self.age / self.life).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Current anchor: rises about one cell over its life, decelerating.
    #[must_use]
    pub fn position(&self) -> FPos {
        FPos {
            x: self.at.x,
            y: Easing::EaseOutCubic.apply(self.progress()).mul_add(-1.1, self.at.y),
        }
    }

    /// Scale factor: pops in with a back-out overshoot, then rests.
    #[must_use]
    pub fn scale(&self) -> f32 {
        Easing::BackOut.apply((self.progress() * 3.0).min(1.0))
    }

    /// Opacity: fully visible for the first half, then fades out.
    #[must_use]
    pub fn alpha(&self) -> f32 {
        let p = self.progress();
        if p < 0.5 {
            1.0
        } else {
            (p - 0.5).mul_add(-2.0, 1.0)
        }
    }
}

/// A full-board color flash (damage red, level-up gold, victory white).
#[derive(Clone, Copy, Debug)]
pub struct Flash {
    pub color: Rgb,
    /// Peak strength `0.0..=1.0` at trigger time.
    pub peak: f32,
    pub age: f32,
    pub life: f32,
}

impl Flash {
    #[must_use]
    pub fn strength(&self) -> f32 {
        if self.life <= 0.0 {
            return 0.0;
        }
        let p = (self.age / self.life).clamp(0.0, 1.0);
        self.peak * (1.0 - Easing::EaseOutCubic.apply(p))
    }
}

/// The juice state for one run. Frontends call [`Juice::advance`] with
/// real frame time; the game calls [`Juice::on_event`] as things happen.
#[derive(Clone, Debug)]
pub struct Juice {
    /// Screen-shake energy `0.0..=1.0`. Shake amplitude is trauma², so
    /// small bumps barely register and big hits slam — the standard
    /// trauma model (Squirrel Eiserloh's GDC talk).
    trauma: f32,
    /// Seconds since start, drives the shake noise.
    clock: f32,
    pub flash: Option<Flash>,
    pub popups: Vec<Popup>,
    /// Head squash timer: seconds remaining of the eat squash.
    squash: f32,
    /// Combo pulse timer: seconds remaining of the HUD combo throb.
    combo_pulse: f32,
    /// Accessibility: no shake, no flash, no squash. Popups stay (they
    /// carry information), motion interpolation is disabled by the
    /// frontend via `AnimState::reduced_motion`.
    pub reduced_motion: bool,
    /// Calm Engine popup budget (see `calm.rs`): concurrent
    /// popups allowed before priority eviction kicks in. The
    /// game re-asserts it every tick from the intensity dial;
    /// the standalone default is the legacy cap.
    pub calm_cap: usize,
    /// Calm Engine: merge rapid "+N" score popups into one
    /// summed popup instead of stacking them.
    pub calm_merge: bool,
    /// Priority of the event currently being juiced; popups it
    /// raises inherit it.
    current_priority: CalmPriority,
    /// Calm ledger for this channel.
    calm_offered: u64,
    calm_suppressed: u64,
    calm_coalesced: u64,
    calm_peak: usize,
}

impl Default for Juice {
    fn default() -> Self {
        Self {
            trauma: 0.0,
            clock: 0.0,
            flash: None,
            popups: Vec::new(),
            squash: 0.0,
            combo_pulse: 0.0,
            reduced_motion: false,
            calm_cap: MAX_POPUPS,
            calm_merge: false,
            current_priority: CalmPriority::Normal,
            calm_offered: 0,
            calm_suppressed: 0,
            calm_coalesced: 0,
            calm_peak: 0,
        }
    }
}

/// Hard sanity bound on concurrent popups. The Calm
/// Engine's per-mode budget (see `calm.rs`) is the real
/// arbitration; Full's budget sits at this bound so Full
/// hushes nothing on any board the systems can produce.
const MAX_POPUPS: usize = 32;

impl Juice {
    #[expect(clippy::too_many_lines, reason = "one juice response per audio event")]
    pub fn on_event(&mut self, event: AudioEvent, head: FPos, score_delta: u32) {
        self.current_priority = audio_priority(event);
        match event {
            AudioEvent::Eat { combo } => {
                self.squash = 0.18;
                if combo >= 3 {
                    self.combo_pulse = 0.25;
                }
                if score_delta > 0 {
                    self.score_popup(score_delta, head);
                }
                if combo >= 5 {
                    self.popup(format!("x{combo}"), head, Rgb::new(255, 160, 60), 0.9);
                }
            },
            AudioEvent::BonusEat => {
                self.squash = 0.25;
                self.add_trauma(0.12);
                self.popup("BONUS".to_string(), head, Rgb::new(120, 255, 170), 1.0);
            },
            AudioEvent::Hurt => {
                self.add_trauma(0.35);
                self.set_flash(Rgb::new(255, 40, 40), 0.35, 0.30);
            },
            AudioEvent::PowerUp => {
                self.set_flash(Rgb::new(120, 200, 255), 0.25, 0.35);
                self.popup("POWER".to_string(), head, Rgb::new(140, 220, 255), 0.9);
            },
            AudioEvent::OfferBanked => {
                self.popup("OFFER (V)".to_string(), head, Rgb::new(200, 170, 255), 1.1);
            },
            AudioEvent::LevelUp => {
                self.add_trauma(0.18);
                self.set_flash(Rgb::new(255, 210, 80), 0.40, 0.55);
                self.popup("LEVEL UP".to_string(), head, Rgb::new(255, 220, 100), 1.3);
            },
            AudioEvent::Died => {
                self.add_trauma(0.85);
                self.set_flash(Rgb::new(255, 30, 30), 0.55, 0.60);
            },
            AudioEvent::GameOver => {
                self.add_trauma(1.0);
                self.set_flash(Rgb::new(255, 30, 30), 0.70, 0.90);
            },
            AudioEvent::Victory => {
                self.add_trauma(0.25);
                self.set_flash(Rgb::new(255, 255, 230), 0.60, 0.80);
                self.popup("VICTORY".to_string(), head, Rgb::new(255, 240, 160), 1.6);
            },
            AudioEvent::Explosion => {
                self.add_trauma(0.55);
                self.set_flash(Rgb::new(255, 140, 40), 0.40, 0.40);
            },
            AudioEvent::ArenaShift => {
                self.add_trauma(0.35);
                self.set_flash(Rgb::new(255, 190, 80), 0.30, 0.45);
                self.popup("ARENA SHIFT".to_string(), head, Rgb::new(255, 200, 110), 1.4);
            },
            AudioEvent::GhostSplit { delta_ticks } => {
                let color = if delta_ticks >= 0 {
                    Rgb::new(140, 255, 230)
                } else {
                    Rgb::new(255, 140, 140)
                };
                self.popup(format!("GHOST {delta_ticks:+}t"), head, color, 1.0);
            },
            AudioEvent::ContractComplete { streak } => {
                self.add_trauma(0.15);
                self.set_flash(Rgb::new(255, 215, 90), 0.32, 0.5);
                let label = if streak > 1 {
                    format!("CONTRACT x{streak}")
                } else {
                    "CONTRACT DONE".to_string()
                };
                self.popup(label, head, Rgb::new(255, 225, 130), 1.4);
            },
            AudioEvent::ContractFailed => {
                self.popup(
                    "CONTRACT LOST".to_string(),
                    head,
                    Rgb::new(200, 160, 160),
                    1.0,
                );
            },
            AudioEvent::RivalEnter => {
                self.add_trauma(0.12);
                self.popup("RIVAL ENTERS".to_string(), head, Rgb::new(255, 120, 230), 1.2);
            },
            AudioEvent::RivalSteal => {
                self.popup("STOLEN!".to_string(), head, Rgb::new(255, 120, 160), 0.9);
            },
            AudioEvent::RivalDown => {
                self.add_trauma(0.2);
                self.set_flash(Rgb::new(255, 210, 90), 0.3, 0.45);
                self.popup("RIVAL DOWN".to_string(), head, Rgb::new(255, 225, 130), 1.2);
            },
            AudioEvent::ExpeditionNode { depth } => {
                self.add_trauma(0.2);
                self.set_flash(Rgb::new(255, 225, 130), 0.4, 0.55);
                self.popup(
                    format!("NODE CLEARED · DEPTH {depth}"),
                    head,
                    Rgb::new(255, 235, 160),
                    1.5,
                );
            },
            AudioEvent::ExpeditionRelic => {
                self.set_flash(Rgb::new(190, 160, 255), 0.35, 0.5);
                self.popup("RELIC".to_string(), head, Rgb::new(215, 190, 255), 1.3);
            },
            AudioEvent::SeedLocked => {
                self.set_flash(Rgb::new(120, 255, 220), 0.30, 0.40);
                self.popup("SEED LOCKED".to_string(), head, Rgb::new(120, 255, 220), 1.1);
            },
            AudioEvent::ReplayHighlight => {
                self.set_flash(Rgb::new(170, 200, 255), 0.25, 0.4);
                self.popup("HIGHLIGHT".to_string(), head, Rgb::new(190, 215, 255), 1.1);
            },
            AudioEvent::LessonStart => {
                self.set_flash(Rgb::new(120, 220, 255), 0.28, 0.4);
                self.popup("LESSON".to_string(), head, Rgb::new(150, 230, 255), 1.1);
            },
            AudioEvent::LessonComplete { stars } => {
                self.add_trauma(0.15);
                self.set_flash(Rgb::new(255, 225, 130), 0.4, 0.55);
                self.popup(
                    format!("LESSON CLEAR {}", "★".repeat(usize::from(stars.min(3)))),
                    head,
                    Rgb::new(255, 235, 160),
                    1.6,
                );
            },
            AudioEvent::BiomeShift { index } => {
                // The world changes place: a soft flash in the new
                // biome's accent, no trauma — migration is wonder,
                // not impact.
                let accent = crate::game::Biome::ALL[usize::from(index.min(4))]
                    .palette()
                    .accent;
                self.set_flash(
                    Rgb::new(accent.0, accent.1, accent.2),
                    0.32,
                    0.6,
                );
                self.popup(
                    crate::game::Biome::ALL[usize::from(index.min(4))]
                        .name()
                        .to_uppercase(),
                    head,
                    Rgb::new(accent.0, accent.1, accent.2),
                    1.6,
                );
            },
            AudioEvent::BiomeTile { .. } => {
                self.squash = self.squash.max(0.12);
            },
            AudioEvent::DangerWarning { severity } => {
                // A heartbeat thump in the camera, scaled by how
                // trapped the board says you are.
                self.add_trauma(f32::from(severity.min(4)).mul_add(0.05, 0.08));
                self.set_flash(Rgb::new(255, 60, 40), 0.18, 0.25);
            },
            AudioEvent::NearMiss { streak } => {
                self.squash = self.squash.max(0.15);
                let label = if streak == 0 {
                    "ESCAPED".to_string()
                } else {
                    format!("GRAZE x{streak}")
                };
                self.popup(label, head, Rgb::new(255, 230, 120), 1.0);
            },
            AudioEvent::MomentumTier { tier } => {
                // Speed made visible: cyan flash at Surge, gold at
                // Overdrive, a squash like the snake lunged.
                self.squash = self.squash.max(0.18);
                if tier >= 2 {
                    self.set_flash(Rgb::new(255, 210, 80), 0.3, 0.55);
                    self.popup(
                        "OVERDRIVE".to_string(),
                        head,
                        Rgb::new(255, 210, 80),
                        1.2,
                    );
                } else {
                    self.set_flash(Rgb::new(120, 230, 255), 0.22, 0.45);
                    self.popup(
                        "SURGE".to_string(),
                        head,
                        Rgb::new(120, 230, 255),
                        1.0,
                    );
                }
            },
            AudioEvent::MomentumExhausted => {
                self.add_trauma(0.16);
                self.set_flash(Rgb::new(120, 120, 120), 0.25, 0.5);
                self.popup(
                    "EXHAUSTED".to_string(),
                    head,
                    Rgb::new(170, 170, 170),
                    1.2,
                );
            },
            AudioEvent::MomentumRecovered => {
                self.squash = self.squash.max(0.1);
            },
            AudioEvent::Forage { stage } => {
                // Harvest made visible: green pluck, gold flash at
                // golden, a sour grey thud when rotten.
                self.squash = self.squash.max(0.12);
                match stage {
                    2 => {
                        self.set_flash(Rgb::new(255, 205, 60), 0.28, 0.5);
                        self.popup(
                            "GOLDEN HARVEST".to_string(),
                            head,
                            Rgb::new(255, 215, 90),
                            1.1,
                        );
                    }
                    3 => {
                        self.add_trauma(0.12);
                        self.set_flash(Rgb::new(150, 130, 90), 0.25, 0.45);
                        self.popup(
                            "ROTTEN".to_string(),
                            head,
                            Rgb::new(190, 165, 110),
                            1.0,
                        );
                    }
                    _ => {}
                }
            },
            AudioEvent::Remnant { kind, legacy } => {
                // Reclaim made visible: a heartbeat squash, rose
                // flash for the heart, gold celebration for a legacy.
                self.squash = self.squash.max(0.16);
                if legacy {
                    self.set_flash(Rgb::new(255, 215, 90), 0.35, 0.55);
                    self.popup(
                        "LEGACY RECLAIMED".to_string(),
                        head,
                        Rgb::new(255, 215, 90),
                        1.4,
                    );
                } else if kind == 0 {
                    self.set_flash(Rgb::new(255, 110, 140), 0.3, 0.5);
                    self.popup(
                        "HEART RECLAIMED".to_string(),
                        head,
                        Rgb::new(255, 140, 165),
                        1.2,
                    );
                }
            },
            AudioEvent::Coilcraft { ability, success } => {
                // Body verbs made visible: guard flash, lash trauma,
                // shed shimmer; a refusal is a small grey shrug.
                if success {
                    match ability {
                        0 => {
                            self.squash = self.squash.max(0.18);
                            self.set_flash(Rgb::new(140, 220, 255), 0.3, 0.5);
                            self.popup(
                                "COIL GUARD".to_string(),
                                head,
                                Rgb::new(160, 225, 255),
                                1.1,
                            );
                        },
                        1 => {
                            self.add_trauma(0.16);
                            self.squash = self.squash.max(0.22);
                        },
                        _ => {
                            self.set_flash(Rgb::new(200, 255, 210), 0.28, 0.45);
                            self.popup(
                                "SHED SKIN".to_string(),
                                head,
                                Rgb::new(190, 255, 205),
                                1.1,
                            );
                        },
                    }
                } else {
                    self.squash = self.squash.max(0.06);
                }
            },
            AudioEvent::DecisionDeck { tier } => {
                // Card moments made visible: golden flashes gold,
                // stale greys out, the prompt is a soft nudge.
                match tier {
                    2 => {
                        self.set_flash(Rgb::new(255, 210, 80), 0.35, 0.5);
                        self.popup(
                            "GOLDEN CARD".to_string(),
                            head,
                            Rgb::new(255, 220, 100),
                            1.3,
                        );
                    }
                    3 => {
                        self.popup(
                            "CARD STALE".to_string(),
                            head,
                            Rgb::new(150, 150, 150),
                            1.0,
                        );
                    }
                    4 => {
                        self.popup(
                            "LIQUIDATED".to_string(),
                            head,
                            Rgb::new(220, 140, 255),
                            1.1,
                        );
                    }
                    5 => {
                        self.popup(
                            "SPEND A CARD (V)".to_string(),
                            head,
                            Rgb::new(140, 230, 255),
                            1.2,
                        );
                    }
                    _ => {
                        self.popup(
                            "CARD OPENED".to_string(),
                            head,
                            Rgb::new(200, 170, 255),
                            1.0,
                        );
                    }
                }
            },
            AudioEvent::HudFocus { mode } => {
                // Mode cycles announce themselves over the head, so
                // the strip changing shape is never a mystery.
                let (label, color) = match mode {
                    1 => ("HUD FULL", Rgb::new(255, 220, 100)),
                    2 => ("HUD MINIMAL", Rgb::new(160, 200, 255)),
                    _ => ("HUD FOCUS", Rgb::new(140, 255, 190)),
                };
                self.popup(label.to_string(), head, color, 1.0);
            },
            AudioEvent::Wayfinder { moment, detail } => {
                // Wayfinder moments over the head: the preference
                // just chosen, the Trailblazer payoff, the race
                // warning, the blocked knock.
                let (label, color) = match moment {
                    1 => ("TRAILBLAZER".to_string(), Rgb::new(120, 255, 230)),
                    2 => ("RIVAL CLOSER!".to_string(), Rgb::new(255, 120, 215)),
                    3 => ("ROUTE BLOCKED".to_string(), Rgb::new(170, 170, 180)),
                    _ => (
                        match detail {
                            1 => "WAYFINDER FOOD",
                            2 => "WAYFINDER FORAGE",
                            3 => "WAYFINDER REMNANT",
                            4 => "WAYFINDER OFF",
                            _ => "WAYFINDER AUTO",
                        }
                        .to_string(),
                        Rgb::new(140, 240, 220),
                    ),
                };
                self.popup(label, head, color, 1.1);
            },
            AudioEvent::Reflex { moment, detail } => {
                // Reflex moments over the head: armed/disarmed, the
                // dodge itself (the floating text carries the
                // points), meter full, and the missed fatal cell.
                let (label, color) = match moment {
                    1 => (format!("REFLEX x{}", detail.max(1)), Rgb::new(140, 240, 255)),
                    2 => ("REFLEX FULL".to_string(), Rgb::new(190, 250, 255)),
                    3 => ("REFLEX MISSED".to_string(), Rgb::new(255, 150, 120)),
                    _ => (
                        if detail > 0 { "REFLEX ARMED" } else { "REFLEX OFF" }.to_string(),
                        Rgb::new(140, 240, 255),
                    ),
                };
                self.popup(label, head, color, 1.0);
            },
            AudioEvent::Territory { moment, detail } => {
                // Territory moments over the head: overlay
                // shown/hidden, the enclosure stamp (floating
                // text carries the points), and the coverage
                // milestone banner.
                let (label, color) = match moment {
                    1 => ("ENCLOSED!".to_string(), Rgb::new(64, 230, 160)),
                    2 => (
                        format!("TURF {detail}%"),
                        Rgb::new(120, 255, 190),
                    ),
                    _ => (
                        if detail > 0 {
                            "TERRITORY ON"
                        } else {
                            "TERRITORY OFF"
                        }
                        .to_string(),
                        Rgb::new(64, 230, 160),
                    ),
                };
                self.popup(label, head, color, 1.1);
            },
            AudioEvent::Hunt { moment, detail } => {
                // Hunt moments over the head: markers shown/hidden,
                // the bolt and winded calls (floating text carries
                // the species), and the catch feast banner.
                let (label, color) = match moment {
                    1 => ("BOLTED!".to_string(), Rgb::new(255, 220, 150)),
                    2 => ("WINDED!".to_string(), Rgb::new(255, 190, 90)),
                    3 => (
                        match detail {
                            2 => "FAWN FEAST!",
                            1 => "HARE CAUGHT!",
                            _ => "MOUSE CAUGHT!",
                        }
                        .to_string(),
                        Rgb::new(255, 205, 80),
                    ),
                    _ => (
                        if detail > 0 {
                            "HUNT MARKERS ON"
                        } else {
                            "HUNT MARKERS OFF"
                        }
                        .to_string(),
                        Rgb::new(255, 205, 80),
                    ),
                };
                self.popup(label, head, color, 1.1);
            },
            AudioEvent::Season { moment, detail } => {
                // Season moments over the head: the front arriving,
                // the year turning, the sky answering an
                // attunement, and the forecast tolling.
                let (label, color) = match moment {
                    1 => (
                        ["SPRING", "SUMMER", "AUTUMN", "WINTER"]
                            [usize::from(detail.min(3))]
                        .to_string(),
                        Rgb::new(255, 225, 140),
                    ),
                    2 => ("ATTUNED!".to_string(), Rgb::new(140, 235, 255)),
                    3 => ("NO EXPOSURE".to_string(), Rgb::new(255, 120, 120)),
                    4 => ("FRONT INCOMING".to_string(), Rgb::new(190, 200, 255)),
                    5 => ("ATTUNE READY [J]".to_string(), Rgb::new(140, 235, 255)),
                    _ => ("FRONT ARRIVES".to_string(), Rgb::new(170, 215, 255)),
                };
                self.popup(label, head, color, 1.1);
            },
            AudioEvent::Digestion { moment, detail } => {
                // Digestion moments over the head: the gulp stays
                // quiet (the eat popup already spoke), digestion
                // and the stuffed warning get their banners, gut
                // view confirms itself, and a spill is mourned.
                let banner = match moment {
                    1 => Some((
                        if detail >= 3 {
                            format!("CHAIN x{detail}!")
                        } else {
                            "DIGESTED".to_string()
                        },
                        Rgb::new(150, 255, 170),
                    )),
                    2 => Some(("STUFFED!".to_string(), Rgb::new(255, 200, 90))),
                    3 => Some((
                        if detail > 0 {
                            "GUT VIEW ON".to_string()
                        } else {
                            "GUT VIEW OFF".to_string()
                        },
                        Rgb::new(150, 255, 170),
                    )),
                    4 => Some((
                        "LAST MEAL SPILLED".to_string(),
                        Rgb::new(170, 255, 190),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Calm { mode } => {
                // The dial confirms itself over the head, softer
                // as it quiets — even Minimal announces the change.
                let (label, color) = match mode {
                    0 => ("CALM FULL", Rgb::new(255, 220, 100)),
                    2 => ("CALM CALM", Rgb::new(150, 220, 255)),
                    3 => ("CALM MINIMAL", Rgb::new(170, 190, 230)),
                    _ => ("CALM BALANCED", Rgb::new(140, 255, 215)),
                };
                self.popup(label.to_string(), head, color, 1.1);
            },
            AudioEvent::Shadow { moment, detail } => {
                // Shadow moments over the head: phase changes stay
                // quiet (the light itself speaks), feasts already
                // pop at the food, Umbral and the view toggle get
                // violet banners.
                let banner = match moment {
                    2 if detail > 0 => {
                        Some(("🌑 UMBRAL".to_string(), Rgb::new(190, 140, 255)))
                    },
                    2 => Some(("UMBRAL FADES".to_string(), Rgb::new(150, 140, 200))),
                    3 => Some((
                        if detail > 0 {
                            "UMBRA VIEW ON".to_string()
                        } else {
                            "UMBRA VIEW OFF".to_string()
                        },
                        Rgb::new(170, 150, 255),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Conductor { moment, .. } => {
                // Only the dramatic section changes banner; the
                // rest of the form is heard, not shouted.
                let banner = match moment {
                    3 => Some(("𝄞 CLIMAX".to_string(), Rgb::new(255, 210, 90))),
                    4 => Some(("♭ DREAD".to_string(), Rgb::new(255, 110, 110))),
                    5 => Some(("𝄾 RELEASE".to_string(), Rgb::new(150, 230, 255))),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Serpent { moment, .. } => {
                // Body language is seen on the body; only the
                // rattle and the Alert coil earn a banner, so a
                // player watching the food still gets the warning.
                let banner = match moment {
                    7 => Some(("∿ RATTLE".to_string(), Rgb::new(255, 170, 90))),
                    4 => Some(("▲ ALERT".to_string(), Rgb::new(255, 120, 100))),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.0);
                }
            },
            AudioEvent::Chronicle { moment, .. } => {
                let banner = match moment {
                    0 => Some(("🎯 OBJECTIVE".to_string(), Rgb::new(140, 220, 255))),
                    1 => Some(("🎯 OBJECTIVE DONE".to_string(), Rgb::new(150, 255, 170))),
                    3 => Some(("📰 THE DAILY COIL".to_string(), Rgb::new(255, 230, 160))),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.2);
                }
            },
            AudioEvent::Scent { moment, detail } => {
                // Sniffs are breath; danger scent and the overlay
                // toggle earn a banner, tracked arrivals pop at
                // the food already.
                let banner = match moment {
                    4 => Some((
                        "👃 DANGER SCENT".to_string(),
                        Rgb::new(255, 120, 100),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "👃 SCENT VIEW ON".to_string()
                        } else {
                            "👃 SCENT VIEW OFF".to_string()
                        },
                        Rgb::new(140, 255, 190),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.0);
                }
            },
            AudioEvent::Terrain { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("⛰ SUMMIT lvl {detail}"),
                        Rgb::new(255, 230, 150),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "⛰ TERRAIN VIEW ON".to_string()
                        } else {
                            "⛰ TERRAIN VIEW OFF".to_string()
                        },
                        Rgb::new(170, 220, 160),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Water { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("💧 SPRING lvl {detail}"),
                        Rgb::new(150, 225, 255),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌊 WATER VIEW ON".to_string()
                        } else {
                            "🌊 WATER VIEW OFF".to_string()
                        },
                        Rgb::new(140, 200, 255),
                    )),
                    5 => Some((
                        match detail {
                            3 => "🌊 FLOOD".to_string(),
                            2 => "🌊 WATERS RISING".to_string(),
                            0 => "🌊 DROUGHT".to_string(),
                            _ => "🌊 WATERS SETTLE".to_string(),
                        },
                        Rgb::new(120, 190, 255),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Flora { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🌿 AMBUSH {detail}"),
                        Rgb::new(150, 255, 170),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌿 FLORA VIEW ON".to_string()
                        } else {
                            "🌿 FLORA VIEW OFF".to_string()
                        },
                        Rgb::new(140, 240, 160),
                    )),
                    5 => Some((
                        if detail > 0 {
                            "🌿 THE MEADOW BLOOMS".to_string()
                        } else {
                            "🍂 THE FLORA WILTS".to_string()
                        },
                        Rgb::new(160, 230, 150),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Wind { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🌬 DOWNWIND {detail}"),
                        Rgb::new(160, 240, 255),
                    )),
                    2 => Some((
                        format!("🌬 GUST {detail}"),
                        Rgb::new(220, 250, 255),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌬 WIND VIEW ON".to_string()
                        } else {
                            "🌬 WIND VIEW OFF".to_string()
                        },
                        Rgb::new(170, 230, 245),
                    )),
                    6 => Some((
                        "🌬 PREY WINDED YOU".to_string(),
                        Rgb::new(255, 220, 140),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Thermal { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("☀ WARM BODY {detail}"),
                        Rgb::new(255, 220, 130),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌡 THERMAL VIEW ON".to_string()
                        } else {
                            "🌡 THERMAL VIEW OFF".to_string()
                        },
                        Rgb::new(255, 200, 150),
                    )),
                    4 => Some((
                        "🥶 TORPID".to_string(),
                        Rgb::new(150, 220, 255),
                    )),
                    5 => Some((
                        "🔥 OVERHEATING".to_string(),
                        Rgb::new(255, 150, 110),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Echo { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🔇 SILENT {detail}"),
                        Rgb::new(160, 230, 255),
                    )),
                    2 => Some((
                        "🔊 DEAFENING".to_string(),
                        Rgb::new(255, 140, 110),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🔊 ECHO VIEW ON".to_string()
                        } else {
                            "🔊 ECHO VIEW OFF".to_string()
                        },
                        Rgb::new(200, 215, 255),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Decay { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🌱 HARVEST {detail}"),
                        Rgb::new(170, 240, 140),
                    )),
                    1 => Some((
                        "🌱 RICH GROUND".to_string(),
                        Rgb::new(150, 230, 130),
                    )),
                    2 => Some((
                        "♨ RIPE STENCH".to_string(),
                        Rgb::new(240, 190, 110),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🍂 DECAY VIEW ON".to_string()
                        } else {
                            "🍂 DECAY VIEW OFF".to_string()
                        },
                        Rgb::new(220, 200, 160),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Mycelium { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🍄 CAP {detail}"),
                        Rgb::new(220, 160, 200),
                    )),
                    1 => Some((
                        "🍄 FLUSH".to_string(),
                        Rgb::new(205, 120, 190),
                    )),
                    2 => Some((
                        "🍄 PLANTED".to_string(),
                        Rgb::new(180, 150, 210),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🍄 WEB VIEW ON".to_string()
                        } else {
                            "🍄 WEB VIEW OFF".to_string()
                        },
                        Rgb::new(200, 170, 220),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Pollinator { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🍯 HARVEST {detail}"),
                        Rgb::new(245, 200, 90),
                    )),
                    1 => Some((
                        "🐝 SWARM".to_string(),
                        Rgb::new(240, 180, 60),
                    )),
                    2 => Some((
                        "🌸 POLLINATED".to_string(),
                        Rgb::new(240, 150, 190),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐝 COLONY VIEW ON".to_string()
                        } else {
                            "🐝 COLONY VIEW OFF".to_string()
                        },
                        Rgb::new(235, 195, 110),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Aviary { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐦 DAWN CHORUS".to_string(),
                        Rgb::new(130, 200, 245),
                    )),
                    1 => Some((
                        if detail >= 15 {
                            "🦉 OWL STRIKE".to_string()
                        } else {
                            "🐦 ALARM".to_string()
                        },
                        Rgb::new(245, 210, 110),
                    )),
                    2 => Some((
                        "🪺 ROOST".to_string(),
                        Rgb::new(200, 170, 120),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐦 FLOCK VIEW ON".to_string()
                        } else {
                            "🐦 FLOCK VIEW OFF".to_string()
                        },
                        Rgb::new(150, 210, 240),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Burrow { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        if detail >= 15 {
                            "🦡 MOLE CAUGHT".to_string()
                        } else {
                            "🪱 WORM FEAST".to_string()
                        },
                        Rgb::new(232, 170, 180),
                    )),
                    1 => Some((
                        if detail >= 14 {
                            "🦡 PREY DOVE".to_string()
                        } else {
                            "🦡 MOLE FLED".to_string()
                        },
                        Rgb::new(200, 170, 130),
                    )),
                    2 => Some((
                        "🦡 MOLEHILL".to_string(),
                        Rgb::new(170, 140, 100),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦡 BURROW VIEW ON".to_string()
                        } else {
                            "🦡 BURROW VIEW OFF".to_string()
                        },
                        Rgb::new(190, 160, 120),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Dew { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        if detail >= 15 {
                            "✦ PEARL".to_string()
                        } else {
                            "💧 DEWFALL".to_string()
                        },
                        Rgb::new(170, 220, 250),
                    )),
                    1 => Some((
                        if detail >= 15 {
                            "❄ FROSTBITE".to_string()
                        } else if detail >= 12 {
                            "🌫 FOG BANK".to_string()
                        } else {
                            "❄ HOARFROST".to_string()
                        },
                        Rgb::new(225, 240, 255),
                    )),
                    2 => Some((
                        "☀ BURN-OFF".to_string(),
                        Rgb::new(250, 225, 170),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "💧 DEW VIEW ON".to_string()
                        } else {
                            "💧 DEW VIEW OFF".to_string()
                        },
                        Rgb::new(160, 210, 240),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Firefly { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        if detail >= 15 {
                            "✨ SYNCHRONY".to_string()
                        } else {
                            "✨ FIREFLIES".to_string()
                        },
                        Rgb::new(215, 255, 150),
                    )),
                    1 => Some((
                        if detail >= 15 {
                            "✨ LANTERN LIT".to_string()
                        } else {
                            "✨ CAUGHT".to_string()
                        },
                        Rgb::new(230, 255, 170),
                    )),
                    2 => Some((
                        "🌑 LIGHTS OUT".to_string(),
                        Rgb::new(150, 170, 190),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "✨ GLOW VIEW ON".to_string()
                        } else {
                            "✨ GLOW VIEW OFF".to_string()
                        },
                        Rgb::new(200, 245, 160),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Tide { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        if detail >= 15 {
                            "🌊 SPRING TIDE".to_string()
                        } else {
                            "🌊 HIGH WATER".to_string()
                        },
                        Rgb::new(110, 190, 240),
                    )),
                    1 => Some((
                        "🐚 TIDE GIFT".to_string(),
                        Rgb::new(255, 220, 175),
                    )),
                    2 => Some((
                        "🌙 LOW WATER".to_string(),
                        Rgb::new(170, 200, 225),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌙 TIDE VIEW ON".to_string()
                        } else {
                            "🌙 TIDE VIEW OFF".to_string()
                        },
                        Rgb::new(150, 205, 235),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Butterfly { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        if detail >= 15 {
                            "🦋 EMERGENCE".to_string()
                        } else {
                            "🦋 BUTTERFLY".to_string()
                        },
                        Rgb::new(255, 190, 110),
                    )),
                    1 => Some((
                        "🦋 ESCORT".to_string(),
                        Rgb::new(255, 215, 150),
                    )),
                    2 => Some((
                        "🦋 SCATTER".to_string(),
                        Rgb::new(210, 200, 180),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦋 WING VIEW ON".to_string()
                        } else {
                            "🦋 WING VIEW OFF".to_string()
                        },
                        Rgb::new(255, 200, 130),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Frog { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐸 FULL CHORUS".to_string(),
                        Rgb::new(140, 230, 150),
                    )),
                    1 => Some((
                        "🐸 DUET".to_string(),
                        Rgb::new(170, 240, 170),
                    )),
                    2 => Some((
                        "🐸 PLOP".to_string(),
                        Rgb::new(150, 220, 235),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐸 POND VIEW ON".to_string()
                        } else {
                            "🐸 POND VIEW OFF".to_string()
                        },
                        Rgb::new(140, 220, 160),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Dragonfly { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "⋈ SQUADRON".to_string(),
                        Rgb::new(120, 200, 245),
                    )),
                    1 => Some((
                        "⋈ DRAFT".to_string(),
                        Rgb::new(160, 225, 250),
                    )),
                    2 => Some((
                        "⋈ SCATTER".to_string(),
                        Rgb::new(180, 210, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "⋈ PATROL VIEW ON".to_string()
                        } else {
                            "⋈ PATROL VIEW OFF".to_string()
                        },
                        Rgb::new(120, 205, 240),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Snail { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "@ PROCESSION".to_string(),
                        Rgb::new(170, 215, 160),
                    )),
                    1 => Some((
                        "@ PACE".to_string(),
                        Rgb::new(195, 230, 185),
                    )),
                    2 => Some((
                        "@ SEALED".to_string(),
                        Rgb::new(200, 195, 175),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "@ PARADE VIEW ON".to_string()
                        } else {
                            "@ PARADE VIEW OFF".to_string()
                        },
                        Rgb::new(175, 220, 165),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Hedgehog { moment, detail } => {
                // Toggle-only banner: routine hedgerow
                // moments are narration, not popups, so
                // they never crowd the calm budget.
                if moment == 3 {
                    let label = if detail > 0 {
                        "🦔 HEDGEROW VIEW ON"
                    } else {
                        "🦔 HEDGEROW VIEW OFF"
                    };
                    self.popup(
                        label.to_string(),
                        head,
                        Rgb::new(175, 220, 165),
                        1.1,
                    );
                }
            },
            AudioEvent::Raccoon { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦝 GAZE".to_string(),
                        Rgb::new(170, 180, 210),
                    )),
                    1 => Some((
                        "🦝 SHADOW".to_string(),
                        Rgb::new(190, 200, 230),
                    )),
                    2 => Some((
                        "🦝 UP A TREE".to_string(),
                        Rgb::new(180, 175, 165),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦝 PROWL VIEW ON".to_string()
                        } else {
                            "🦝 PROWL VIEW OFF".to_string()
                        },
                        Rgb::new(175, 190, 220),
                    )),
                    4 => Some((
                        "🦝 WASHING".to_string(),
                        Rgb::new(150, 195, 225),
                    )),
                    5 => Some((
                        "🦝 RAID".to_string(),
                        Rgb::new(235, 200, 140),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Skunk { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦨 SURFEIT".to_string(),
                        Rgb::new(225, 225, 215),
                    )),
                    1 => Some((
                        "🦨 ESCORT".to_string(),
                        Rgb::new(235, 235, 225),
                    )),
                    2 => Some((
                        "🦨 STAMP — BACK OFF".to_string(),
                        Rgb::new(240, 220, 160),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦨 SURFEIT VIEW ON".to_string()
                        } else {
                            "🦨 SURFEIT VIEW OFF".to_string()
                        },
                        Rgb::new(220, 225, 210),
                    )),
                    4 => Some((
                        "🦨 DIGGING".to_string(),
                        Rgb::new(200, 180, 140),
                    )),
                    5 => Some((
                        "🦨 SPRAYED".to_string(),
                        Rgb::new(185, 205, 90),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Opossum { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "opossum PASSEL".to_string(),
                        Rgb::new(200, 195, 190),
                    )),
                    1 => Some((
                        "opossum VIGIL".to_string(),
                        Rgb::new(230, 215, 200),
                    )),
                    2 => Some((
                        "opossum PLAYING DEAD".to_string(),
                        Rgb::new(240, 220, 180),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "opossum PASSEL VIEW ON".to_string()
                        } else {
                            "opossum PASSEL VIEW OFF".to_string()
                        },
                        Rgb::new(215, 210, 205),
                    )),
                    4 => Some((
                        "opossum SNUFFLING".to_string(),
                        Rgb::new(205, 190, 165),
                    )),
                    5 => Some((
                        "opossum REVIVED".to_string(),
                        Rgb::new(190, 220, 175),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Porcupine { moment, detail } => {
                // Banner on the toggle only: the
                // prickle's other moments already
                // float their labels in-world, and
                // the popup budget is shared.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "porcupine PRICKLE VIEW ON".to_string()
                        } else {
                            "porcupine PRICKLE VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(215, 195, 160),
                        1.1,
                    );
                }
            },
            AudioEvent::Armadillo { moment, detail } => {
                // Banner on the toggle only: the
                // roll's other moments already
                // float their labels in-world, and
                // the popup budget is shared.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "armadillo ROLL VIEW ON".to_string()
                        } else {
                            "armadillo ROLL VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(215, 195, 160),
                        1.1,
                    );
                }
            },
            AudioEvent::Platypus { moment, detail } => {
                // Banner on the toggle only: the
                // creek's other moments already
                // float their labels in-world.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "platypus CREEK VIEW ON".to_string()
                        } else {
                            "platypus CREEK VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(190, 160, 120),
                        1.1,
                    );
                }
            },
            AudioEvent::Pangolin { moment, detail } => {
                // Banner on the toggle only: the
                // night ground's other moments
                // already float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "pangolin NIGHT VIEW ON".to_string()
                        } else {
                            "pangolin NIGHT VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(200, 170, 130),
                        1.1,
                    );
                }
            },
            AudioEvent::Chameleon { moment, detail } => {
                // Banner on the toggle only: the
                // canopy's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "chameleon CANOPY VIEW ON".to_string()
                        } else {
                            "chameleon CANOPY VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(120, 210, 130),
                        1.1,
                    );
                }
            },
            AudioEvent::Axolotl { moment, detail } => {
                // Banner on the toggle only: the
                // pond's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "axolotl POND VIEW ON".to_string()
                        } else {
                            "axolotl POND VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(240, 170, 190),
                        1.1,
                    );
                }
            },
            AudioEvent::Capybara { moment, detail } => {
                // Banner on the toggle only: the
                // herd's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "capybara HERD VIEW ON".to_string()
                        } else {
                            "capybara HERD VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(215, 175, 95),
                        1.1,
                    );
                }
            },
            AudioEvent::Meerkat { moment, detail } => {
                // Banner on the toggle only: the
                // mob's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "meerkat MOB VIEW ON".to_string()
                        } else {
                            "meerkat MOB VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(225, 190, 120),
                        1.1,
                    );
                }
            },
            AudioEvent::Kangaroo { moment, detail } => {
                // Banner on the toggle only: the
                // mob's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "kangaroo MOB VIEW ON".to_string()
                        } else {
                            "kangaroo MOB VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(200, 150, 105),
                        1.1,
                    );
                }
            },
            AudioEvent::Wombat { moment, detail } => {
                // Banner on the toggle only: the
                // warren's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "wombat WARREN VIEW ON".to_string()
                        } else {
                            "wombat WARREN VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(190, 160, 125),
                        1.1,
                    );
                }
            },
            AudioEvent::Echidna { moment, detail } => {
                // Banner on the toggle only: the
                // shuffle's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "echidna MOUND VIEW ON".to_string()
                        } else {
                            "echidna MOUND VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(200, 165, 115),
                        1.1,
                    );
                }
            },
            AudioEvent::Koala { moment, detail } => {
                // Banner on the toggle only: the
                // canopy's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "koala CANOPY VIEW ON".to_string()
                        } else {
                            "koala CANOPY VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(140, 175, 150),
                        1.1,
                    );
                }
            },
            AudioEvent::Bilby { moment, detail } => {
                // Banner on the toggle only: the
                // warren's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "bilby WARREN VIEW ON".to_string()
                        } else {
                            "bilby WARREN VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(215, 180, 120),
                        1.1,
                    );
                }
            },
            AudioEvent::Quokka { moment, detail } => {
                // Banner on the toggle only: the
                // thicket's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "quokka THICKET VIEW ON".to_string()
                        } else {
                            "quokka THICKET VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(190, 215, 140),
                        1.1,
                    );
                }
            },
            AudioEvent::SugarGlider { moment, detail } => {
                // Banner on the toggle only: the
                // canopy's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "sugar glider CANOPY VIEW ON"
                                .to_string()
                        } else {
                            "sugar glider CANOPY VIEW OFF"
                                .to_string()
                        },
                        head,
                        Rgb::new(215, 190, 120),
                        1.1,
                    );
                }
            },
            AudioEvent::Devil { moment, detail } => {
                // Banner on the toggle only: the
                // mob's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "devil MOB VIEW ON".to_string()
                        } else {
                            "devil MOB VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(200, 120, 90),
                        1.1,
                    );
                }
            },
            AudioEvent::Numbat { moment, detail } => {
                // Banner on the toggle only: the
                // drove's other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "numbat DROVE VIEW ON".to_string()
                        } else {
                            "numbat DROVE VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(214, 150, 84),
                        1.1,
                    );
                }
            },
            AudioEvent::Bandicoot { moment, detail } => {
                // Banner on the toggle only: the
                // diggers' other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "bandicoot PIT VIEW ON".to_string()
                        } else {
                            "bandicoot PIT VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(214, 178, 110),
                        1.1,
                    );
                }
            },
            AudioEvent::Quoll { moment, detail } => {
                // Banner on the toggle only: the
                // hunters' other moments already
                // float their labels.
                if moment == 3 {
                    self.popup(
                        if detail > 0 {
                            "quoll HUNTER VIEW ON".to_string()
                        } else {
                            "quoll HUNTER VIEW OFF".to_string()
                        },
                        head,
                        Rgb::new(216, 184, 96),
                        1.1,
                    );
                }
            },
            AudioEvent::Cricket { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦗 CHORUS".to_string(),
                        Rgb::new(190, 235, 170),
                    )),
                    1 => Some((
                        "🦗 LISTEN".to_string(),
                        Rgb::new(210, 245, 190),
                    )),
                    2 => Some((
                        "🦗 HUSHED".to_string(),
                        Rgb::new(200, 205, 180),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦗 CHORUS VIEW ON".to_string()
                        } else {
                            "🦗 CHORUS VIEW OFF".to_string()
                        },
                        Rgb::new(195, 240, 175),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Owl { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦉 PARLIAMENT".to_string(),
                        Rgb::new(210, 180, 130),
                    )),
                    1 => Some((
                        "🦉 WATCH".to_string(),
                        Rgb::new(225, 200, 160),
                    )),
                    2 => Some((
                        "🦉 FLUSHED".to_string(),
                        Rgb::new(190, 180, 165),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦉 PARLIAMENT VIEW ON".to_string()
                        } else {
                            "🦉 PARLIAMENT VIEW OFF".to_string()
                        },
                        Rgb::new(215, 190, 145),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Deer { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦌 HERD".to_string(),
                        Rgb::new(205, 165, 115),
                    )),
                    1 => Some((
                        "🦌 COMPANY".to_string(),
                        Rgb::new(220, 185, 140),
                    )),
                    2 => Some((
                        "🦌 STARTLED".to_string(),
                        Rgb::new(190, 170, 150),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦌 HERD VIEW ON".to_string()
                        } else {
                            "🦌 HERD VIEW OFF".to_string()
                        },
                        Rgb::new(210, 175, 125),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Fox { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦊 SKULK".to_string(),
                        Rgb::new(215, 125, 60),
                    )),
                    1 => Some((
                        "🦊 SHADOW".to_string(),
                        Rgb::new(230, 150, 85),
                    )),
                    2 => Some((
                        "🦊 BOLTED".to_string(),
                        Rgb::new(200, 140, 100),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦊 SKULK VIEW ON".to_string()
                        } else {
                            "🦊 SKULK VIEW OFF".to_string()
                        },
                        Rgb::new(220, 140, 75),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Rabbit { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐰 COLONY OUT".to_string(),
                        Rgb::new(185, 155, 120),
                    )),
                    1 => Some((
                        "🐰 STILLNESS".to_string(),
                        Rgb::new(200, 170, 135),
                    )),
                    2 => Some((
                        "🐰 BOLTED".to_string(),
                        Rgb::new(170, 145, 115),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐰 COLONY VIEW ON".to_string()
                        } else {
                            "🐰 COLONY VIEW OFF".to_string()
                        },
                        Rgb::new(190, 160, 125),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Trophic { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🕸 HARMONY".to_string(),
                        Rgb::new(240, 210, 110),
                    )),
                    1 => Some((
                        "🕸 WEB SHIFTED".to_string(),
                        Rgb::new(150, 220, 160),
                    )),
                    2 => Some((
                        "🕸 WEB STRAINED".to_string(),
                        Rgb::new(200, 140, 120),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🕸 TROPHIC VIEW ON".to_string()
                        } else {
                            "🕸 TROPHIC VIEW OFF".to_string()
                        },
                        Rgb::new(120, 200, 170),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Frost { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🧊 ON THE ICE".to_string(),
                        Rgb::new(190, 226, 246),
                    )),
                    1 => Some((
                        "🧊 ICE CREAKS".to_string(),
                        Rgb::new(240, 200, 140),
                    )),
                    2 => Some((
                        "🧊 THROUGH THE ICE".to_string(),
                        Rgb::new(120, 180, 225),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🧊 FROST VIEW ON".to_string()
                        } else {
                            "🧊 FROST VIEW OFF".to_string()
                        },
                        Rgb::new(170, 215, 240),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Beaver { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦫 DAM BUILDING".to_string(),
                        Rgb::new(216, 164, 96),
                    )),
                    1 => Some((
                        "🦫 POND RISING".to_string(),
                        Rgb::new(120, 190, 175),
                    )),
                    2 => Some((
                        "🦫 TAIL-SLAP".to_string(),
                        Rgb::new(240, 170, 110),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦫 BEAVER VIEW ON".to_string()
                        } else {
                            "🦫 BEAVER VIEW OFF".to_string()
                        },
                        Rgb::new(200, 160, 105),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Aurora { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🌌 AURORA".to_string(),
                        Rgb::new(110, 235, 170),
                    )),
                    1 => Some((
                        "🌌 WITNESSED".to_string(),
                        Rgb::new(110, 225, 215),
                    )),
                    2 => Some((
                        "🌌 SUBSTORM".to_string(),
                        Rgb::new(220, 140, 240),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🌌 AURORA VIEW ON".to_string()
                        } else {
                            "🌌 AURORA VIEW OFF".to_string()
                        },
                        Rgb::new(140, 220, 190),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Badger { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦡 BADGERS".to_string(),
                        Rgb::new(220, 195, 150),
                    )),
                    1 => Some((
                        "🦡 WITNESSED".to_string(),
                        Rgb::new(235, 220, 180),
                    )),
                    2 => Some((
                        "🦡 BOLTED".to_string(),
                        Rgb::new(240, 170, 120),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦡 BADGER VIEW ON".to_string()
                        } else {
                            "🦡 BADGER VIEW OFF".to_string()
                        },
                        Rgb::new(210, 190, 150),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Bat { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦇 BATS".to_string(),
                        Rgb::new(200, 170, 255),
                    )),
                    1 => Some((
                        "🦇 ECHO-LOCATED".to_string(),
                        Rgb::new(170, 230, 255),
                    )),
                    2 => Some((
                        "🦇 SCATTERED".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦇 BAT VIEW ON".to_string()
                        } else {
                            "🦇 BAT VIEW OFF".to_string()
                        },
                        Rgb::new(190, 175, 230),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Otter { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🦦 OTTERS".to_string(),
                        Rgb::new(215, 160, 105),
                    )),
                    1 => Some((
                        "🦦 SPLASHED".to_string(),
                        Rgb::new(170, 230, 255),
                    )),
                    2 => Some((
                        "🦦 SCATTERED".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🦦 OTTER VIEW ON".to_string()
                        } else {
                            "🦦 OTTER VIEW OFF".to_string()
                        },
                        Rgb::new(200, 175, 140),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Wolf { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐺 THE PACK".to_string(),
                        Rgb::new(190, 198, 215),
                    )),
                    1 => Some((
                        "🐺 HOWLING".to_string(),
                        Rgb::new(210, 220, 255),
                    )),
                    2 => Some((
                        "🐺 SCATTERED".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐺 WOLF VIEW ON".to_string()
                        } else {
                            "🐺 WOLF VIEW OFF".to_string()
                        },
                        Rgb::new(200, 190, 170),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Lynx { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐱 THE LYNX".to_string(),
                        Rgb::new(215, 185, 140),
                    )),
                    1 => Some((
                        "🐱 ON THE CIRCUIT".to_string(),
                        Rgb::new(235, 205, 160),
                    )),
                    2 => Some((
                        "🐱 SCATTERED".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐱 LYNX VIEW ON".to_string()
                        } else {
                            "🐱 LYNX VIEW OFF".to_string()
                        },
                        Rgb::new(205, 190, 165),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Bear { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐻 THE BEAR".to_string(),
                        Rgb::new(190, 150, 105),
                    )),
                    1 => Some((
                        "🐻 ON THE ROUND".to_string(),
                        Rgb::new(210, 175, 125),
                    )),
                    2 => Some((
                        "🐻 SCATTERED".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐻 BEAR VIEW ON".to_string()
                        } else {
                            "🐻 BEAR VIEW OFF".to_string()
                        },
                        Rgb::new(200, 170, 135),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Squirrel { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐿 THE SQUIRREL".to_string(),
                        Rgb::new(215, 150, 90),
                    )),
                    1 => Some((
                        "🐿 HOARDING".to_string(),
                        Rgb::new(225, 175, 110),
                    )),
                    2 => Some((
                        "🐿 ALARM BARK".to_string(),
                        Rgb::new(240, 170, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐿 SQUIRREL VIEW ON".to_string()
                        } else {
                            "🐿 SQUIRREL VIEW OFF".to_string()
                        },
                        Rgb::new(215, 165, 115),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Mole { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "⛏ THE MOLE".to_string(),
                        Rgb::new(185, 150, 110),
                    )),
                    1 => Some((
                        "⛏ MOLEHILL".to_string(),
                        Rgb::new(200, 165, 120),
                    )),
                    2 => Some((
                        "⛏ DRIVEN DEEP".to_string(),
                        Rgb::new(215, 175, 200),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "⛏ MOLE VIEW ON".to_string()
                        } else {
                            "⛏ MOLE VIEW OFF".to_string()
                        },
                        Rgb::new(190, 160, 125),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Crane { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🪶 THE SKEIN".to_string(),
                        Rgb::new(190, 205, 235),
                    )),
                    1 => Some((
                        "🪶 UNISON DANCE".to_string(),
                        Rgb::new(235, 215, 170),
                    )),
                    2 => Some((
                        "🪶 GONE SOUTH".to_string(),
                        Rgb::new(215, 190, 235),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🪶 CRANE VIEW ON".to_string()
                        } else {
                            "🪶 CRANE VIEW OFF".to_string()
                        },
                        Rgb::new(185, 200, 225),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Weasel { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐾 THE CIRCUIT".to_string(),
                        Rgb::new(190, 160, 115),
                    )),
                    1 => Some((
                        "🐾 WAR-DANCE".to_string(),
                        Rgb::new(235, 200, 150),
                    )),
                    2 => Some((
                        "🐾 ERMINE".to_string(),
                        Rgb::new(240, 240, 245),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐾 WEASEL VIEW ON".to_string()
                        } else {
                            "🐾 WEASEL VIEW OFF".to_string()
                        },
                        Rgb::new(200, 170, 130),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Boar { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐗 THE SOUNDER".to_string(),
                        Rgb::new(175, 135, 95),
                    )),
                    1 => Some((
                        "🐗 THE WALLOW".to_string(),
                        Rgb::new(150, 118, 82),
                    )),
                    2 => Some((
                        "🐗 CHARGE".to_string(),
                        Rgb::new(225, 120, 90),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐗 BOAR VIEW ON".to_string()
                        } else {
                            "🐗 BOAR VIEW OFF".to_string()
                        },
                        Rgb::new(185, 145, 105),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Ant { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        "🐜 THE COLONY".to_string(),
                        Rgb::new(195, 140, 85),
                    )),
                    1 => Some((
                        "🐜 HONEYDEW".to_string(),
                        Rgb::new(160, 190, 95),
                    )),
                    2 => Some((
                        "🐜 THE SWARM".to_string(),
                        Rgb::new(225, 115, 80),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🐜 ANT VIEW ON".to_string()
                        } else {
                            "🐜 ANT VIEW OFF".to_string()
                        },
                        Rgb::new(205, 155, 100),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::Heron { moment, detail } => {
                // Only the toggle banners: the
                // heronry's routine moments are
                // narrated and sounded, and a
                // banner per strike would crowd
                // the popup budget.
                let banner = match moment {
                    3 => Some((
                        if detail > 0 {
                            "🪶 HERON VIEW ON".to_string()
                        } else {
                            "🪶 HERON VIEW OFF".to_string()
                        },
                        Rgb::new(160, 175, 195),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
            },
            AudioEvent::BossHunt { moment, detail } => {
                // The hunt heard, made visible only where the
                // board does not already say it: floating text
                // carries shaken/found, so those get body
                // language (a settling squash, a trauma jolt);
                // the close sweep and the exposed tick get
                // banners because they are warnings to act on.
                match moment {
                    0 => {
                        self.squash = self.squash.max(0.1);
                        self.set_flash(
                            Rgb::new(90, 220, 140),
                            0.22,
                            0.45,
                        );
                    }
                    1 => {
                        self.add_trauma(0.2);
                        self.set_flash(
                            Rgb::new(255, 90, 70),
                            0.3,
                            0.5,
                        );
                    }
                    2 if detail >= 3 => {
                        self.popup(
                            "👂 SEARCHING CLOSE".to_string(),
                            head,
                            Rgb::new(255, 170, 90),
                            0.9,
                        );
                    }
                    3 if detail >= 2 => {
                        self.popup(
                            "👁 STAY HIDDEN".to_string(),
                            head,
                            Rgb::new(255, 210, 90),
                            0.9,
                        );
                    }
                    _ => {}
                }
            },
            AudioEvent::Fire { moment, detail } => {
                let banner = match moment {
                    0 => Some((
                        format!("🔥 EMBER {detail}"),
                        Rgb::new(255, 170, 80),
                    )),
                    1 => Some((
                        "🔥 FIRE".to_string(),
                        Rgb::new(255, 120, 50),
                    )),
                    2 => Some((
                        "🔥 BURNING".to_string(),
                        Rgb::new(255, 90, 60),
                    )),
                    3 => Some((
                        if detail > 0 {
                            "🔥 FIRE VIEW ON".to_string()
                        } else {
                            "🔥 FIRE VIEW OFF".to_string()
                        },
                        Rgb::new(240, 180, 120),
                    )),
                    _ => None,
                };
                if let Some((label, color)) = banner {
                    self.popup(label, head, color, 1.1);
                }
                if moment == 2 {
                    self.add_trauma(0.12);
                }
            },
            AudioEvent::TempoShift { tier } => {
                // The quickening, felt: a squash that grows
                // with the tier and a warm flash at the top end.
                self.squash = self.squash.max(0.06 + f32::from(tier) * 0.04);
                if tier >= 3 {
                    self.set_flash(Rgb::new(255, 200, 80), 0.25, 0.4);
                }
            },
            AudioEvent::Shoot => self.add_trauma(0.08),
            AudioEvent::UiMove | AudioEvent::UiSelect | AudioEvent::UiBack | AudioEvent::OfferOpened => {},
        }
    }

    /// The "+N" popup for points just scored, anchored at the head.
    /// Low priority, and under Calm arbitration rapid score popups
    /// merge into one summed popup instead of stacking.
    pub fn score_popup(&mut self, score_delta: u32, head: FPos) {
        if score_delta == 0 {
            return;
        }
        self.current_priority = CalmPriority::Low;
        if self.calm_merge
            && let Some(existing) = self
                .popups
                .iter_mut()
                .find(|p| p.priority == CalmPriority::Low && p.text.starts_with('+') && p.age < 0.4)
            && let Ok(prev) = existing.text[1..].parse::<u32>()
        {
            existing.text = format!("+{}", prev + score_delta);
            existing.at = head;
            existing.age = 0.0;
            self.calm_offered += 1;
            self.calm_coalesced += 1;
            return;
        }
        self.popup(format!("+{score_delta}"), head, Rgb::new(255, 230, 120), 0.8);
    }

    /// Raise a popup under the Calm budget: when the budget is
    /// full, a higher-priority popup evicts the lowest-priority
    /// oldest resident; a Low popup is dropped instead of
    /// evicting anyone. Critical always lands.
    fn popup(&mut self, text: String, at: FPos, color: Rgb, life: f32) {
        self.calm_offered += 1;
        let priority = self.current_priority;
        let cap = self.calm_cap.clamp(1, MAX_POPUPS);
        if self.popups.len() >= cap {
            let victim = self
                .popups
                .iter()
                .enumerate()
                .min_by_key(|(_, p)| p.priority)
                .map(|(idx, p)| (idx, p.priority));
            match victim {
                Some((idx, lowest))
                    if priority > lowest || priority == CalmPriority::Critical =>
                {
                    self.popups.remove(idx);
                    self.calm_suppressed += 1;
                },
                _ => {
                    self.calm_suppressed += 1;
                    return;
                },
            }
        }
        self.popups.push(Popup {
            text,
            at,
            color,
            age: 0.0,
            life,
            priority,
        });
        self.calm_peak = self.calm_peak.max(self.popups.len());
    }

    /// Calm ledger for the popup channel (see `calm.rs`).
    #[must_use]
    pub const fn calm_stats(&self) -> CalmChannelStats {
        CalmChannelStats {
            offered: self.calm_offered,
            suppressed: self.calm_suppressed,
            coalesced: self.calm_coalesced,
        }
    }

    /// Peak concurrent popups after arbitration.
    #[must_use]
    pub const fn calm_popup_peak(&self) -> usize {
        self.calm_peak
    }

    pub fn add_trauma(&mut self, amount: f32) {
        if !self.reduced_motion {
            self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
        }
    }

    const fn set_flash(&mut self, color: Rgb, peak: f32, life: f32) {
        if !self.reduced_motion {
            self.flash = Some(Flash {
                color,
                peak,
                age: 0.0,
                life,
            });
        }
    }

    /// Advance all timers by real elapsed seconds.
    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.clock += dt;
        // Trauma decays linearly over ~0.7s from full.
        self.trauma = dt.mul_add(-1.4, self.trauma).max(0.0);
        self.squash = (self.squash - dt).max(0.0);
        self.combo_pulse = (self.combo_pulse - dt).max(0.0);
        if let Some(flash) = &mut self.flash {
            flash.age += dt;
            if flash.age >= flash.life {
                self.flash = None;
            }
        }
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|p| p.progress() < 1.0);
    }

    #[must_use]
    pub const fn trauma(&self) -> f32 {
        self.trauma
    }

    /// Current shake offset in cell units. Deterministic smooth noise
    /// (summed sines at incommensurate frequencies) — no RNG state, so
    /// screenshots and tests reproduce exactly.
    #[must_use]
    pub fn shake_offset(&self) -> (f32, f32) {
        if self.reduced_motion || self.trauma <= 0.0 {
            return (0.0, 0.0);
        }
        let amp = self.trauma * self.trauma * 0.45;
        let t = self.clock;
        let x = (t * 31.0).sin().mul_add(0.4, (t * 47.0).sin() * 0.6);
        let y = (t * 37.0).sin().mul_add(0.4, (t * 53.0).cos() * 0.6);
        (x * amp, y * amp)
    }

    /// Head squash factor: `1.0` is round; right after eating the head
    /// stretches along travel and narrows across it, springing back
    /// with an elastic ease. Returns `(along, across)` scale factors.
    #[must_use]
    pub fn head_squash(&self) -> (f32, f32) {
        if self.reduced_motion || self.squash <= 0.0 {
            return (1.0, 1.0);
        }
        let p = 1.0 - (self.squash / 0.25).clamp(0.0, 1.0);
        let spring = Easing::ElasticOut.apply(p);
        let stretch = 0.35 * (1.0 - spring);
        (1.0 + stretch, stretch.mul_add(-0.6, 1.0))
    }

    /// Combo HUD throb `0.0..=1.0`, strongest right after a combo eat.
    #[must_use]
    pub const fn combo_pulse(&self) -> f32 {
        (self.combo_pulse / 0.25).clamp(0.0, 1.0)
    }

    /// True while anything is visibly animating — frontends use this to
    /// decide whether sub-tick frames are worth drawing.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.trauma > 0.01 || self.flash.is_some() || !self.popups.is_empty() || self.squash > 0.0
    }

    pub fn clear(&mut self) {
        self.trauma = 0.0;
        self.flash = None;
        self.popups.clear();
        self.squash = 0.0;
        self.combo_pulse = 0.0;
    }

    /// Fresh run: zero the Calm ledger (respawn snaps keep it).
    pub const fn reset_calm_stats(&mut self) {
        self.calm_offered = 0;
        self.calm_suppressed = 0;
        self.calm_coalesced = 0;
        self.calm_peak = 0;
    }
}
