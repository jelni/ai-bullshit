//! Headless playtest harness: drives the autopilot through real games and
//! reports how a run actually goes (score, food, survival, deaths, stalls),
//! so balance/feel changes can be judged on evidence instead of vibes.
//!
//! Usage: `cargo run --example playtest [ticks] [seeds]`
//! Defaults: 20000 ticks, seeds 1..=5, default board 40x20, Normal.

use snake_game::game::{Difficulty, Game, GameMode, GameState, Lesson, Theme};
use snake_game::snake::Direction;

fn play(mode: GameMode, seed: u64, max_ticks: u32) -> Game {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = mode;
    game.set_run_seed(seed);
    game.reset();
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;

    let start_lives = game.lives;
    let mut deaths = 0u32;
    let mut level_ups = 0u32;
    let mut last_food_tick = 0u32;
    let mut longest_food_gap = 0u32;
    let mut prev_food = game.food_eaten_session;
    let mut prev_just_died = false;
    let mut end = "tick cap".to_string();
    let mut audio_events = 0u32;
    let mut popup_peak = 0usize;
    let mut trauma_peak = 0.0f32;
    let mut eat_events = 0u32;
    let mut ticks_run = 0u32;

    for tick in 1..=max_ticks {
        ticks_run = tick;
        match game.state {
            GameState::Playing => {
                // Scripted player using the Decision Deck: when the
                // board reads safe and a card is Golden (or the hand
                // is piling up), cycle to the Golden card and spend
                // it — the prompt a human gets, acted on. Before the
                // deck this player finished seed 1 with 9 unopened
                // offers and zero level-up choices taken.
                let deck = &game.pending_interrupts;
                let spend = game.danger.assessment.level.severity() <= 1
                    && !deck.is_empty()
                    && (deck.hand.iter().any(|c| c.tier() == snake_game::game::DeckTier::Golden)
                        || deck.len() >= 3);
                if spend {
                    for _ in 0..deck.len() {
                        if game
                            .pending_interrupts
                            .selected_card()
                            .is_some_and(|c| c.tier() == snake_game::game::DeckTier::Golden)
                        {
                            break;
                        }
                        game.cycle_decision_deck();
                    }
                    game.open_next_interrupt();
                    if game.state == GameState::MerchantShop {
                        // Browse and leave; the dividend already paid.
                        game.state = GameState::Playing;
                    }
                } else if game.season.attune_ready()
                    && game.danger.assessment.level.severity() <= 1
                {
                    // Scripted player using the Season verb: banked
                    // exposure spent at a safe moment, as the
                    // attune-ready chime prompts a human.
                    game.attune_season();
                    game.update();
                } else {
                    // Scripted player using the Momentum verb: sprint
                    // when the board reads safe and stamina is healthy,
                    // cruise (and recover) when Danger Sense objects.
                    game.is_sprinting = game.danger.assessment.level.severity() <= 1
                        && game.momentum.stamina > 30.0
                        && !game.momentum.exhausted;
                    game.update();
                }
            }
            GameState::LevelUp => {
                level_ups += 1;
                if let Some(&chosen) = game.level_up_options.first() {
                    *game.in_game_upgrades.entry(chosen).or_insert(0) += 1;
                }
                game.state = GameState::Playing;
            }
            other => {
                end = format!("{other:?}");
                break;
            }
        }
        game.anim.advance(0.15);
        popup_peak = popup_peak.max(game.anim.juice.popups.len());
        trauma_peak = trauma_peak.max(game.anim.juice.trauma());
        for event in game.drain_audio_events() {
            audio_events += 1;
            if matches!(event, snake_game::audio::AudioEvent::Eat { .. }) {
                eat_events += 1;
            }
        }
        if game.just_died && !prev_just_died {
            deaths += 1;
        }
        prev_just_died = game.just_died;
        if game.food_eaten_session != prev_food {
            prev_food = game.food_eaten_session;
            longest_food_gap = longest_food_gap.max(tick - last_food_tick);
            last_food_tick = tick;
        }
    }
    longest_food_gap = longest_food_gap.max(ticks_run - last_food_tick);

    println!(
        "{mode:?} seed={seed} end={end} ticks={ticks_run} score={} food={} len={} lives={start_lives}->{} deaths={deaths} director_deaths={} best_chain={} grade={} ledger_food={} ledger_bonus={} ledger_pickup={} ledger_other={} grace_saves={} level_ups={level_ups} player_level={} longest_food_gap={longest_food_gap} banked_offers={} arena_phase={} arena_shifts={} arena_walls={} popup_peak={popup_peak} trauma_peak={trauma_peak:.2} audio_events={audio_events} eat_sounds={eat_events} death_msg={:?} causes={:?} boss_shakes={} boss_sight_shakes={} boss_weather_shakes={} boss_search_ticks={} boss_reacquires={}",
        game.score,
        game.food_eaten_session,
        game.snake.body.len(),
        game.lives,
        game.director.deaths,
        game.director.combo.best_chain,
        game.director.grade(),
        game.director.ledger.food,
        game.director.ledger.bonus,
        game.director.ledger.pickup,
        game.director.ledger.other,
        game.director.grace_saves,
        game.player_level,
        game.pending_interrupts.len(),
        game.arena.phase,
        game.arena.shifts,
        game.arena.walls.len(),
        game.death_message,
        game.director.death_causes,
        game.boss_scent.shakes,
        game.boss_scent.sight_shakes,
        game.boss_scent.weather_shakes,
        game.boss_scent.search_ticks_total,
        game.boss_scent.reacquires,
    );
    println!(
        "  contracts: done={} failed={} best_streak={} coins={} score_bonus={} active={:?}",
        game.contracts.completed,
        game.contracts.failed,
        game.contracts.best_streak,
        game.contracts.coins_earned,
        game.contracts.score_earned,
        game.contracts.hud_label(game.snake.head()),
    );
    println!(
        "  biome: current={} shifts={} cycle={} tiles={} collected={} vent_hits={} bonus_pts={} hud={:?}",
        game.biome.current.name(),
        game.biome.shifts,
        game.biome.cycle(),
        game.biome.tiles.len(),
        game.biome.collected_total,
        game.biome.vent_hits,
        game.biome.bonus_points_total,
        game.biome.hud_label(game.food_eaten_session),
    );
    println!(
        "  danger: level={} score={:.2} reachable={} exits={} warnings={} grazes={} best_streak={} graze_pts={} escapes={} ticks_in_danger={} peak={} autopsy={:?}",
        game.danger.assessment.level.name(),
        game.danger.assessment.score,
        game.danger.assessment.reachable,
        game.danger.assessment.safe_moves,
        game.danger.warnings,
        game.danger.near_misses,
        game.danger.best_graze_streak,
        game.danger.graze_points,
        game.danger.escapes,
        game.danger.ticks_in_danger,
        game.danger.peak_level.name(),
        game.danger.autopsy.as_ref().map(|a| a.advice.clone()),
    );
    println!(
        "  momentum: stamina={:.0} tier={} peak={} sprint_ticks={} share={:.2} best_straight={} tier_ups={} exhaustions={} turns_bled={} food_at_speed={} momentum_pts={} refuelled={:.0} hud={:?}",
        game.momentum.stamina,
        game.momentum.tier.name(),
        game.momentum.peak_tier.name(),
        game.momentum.sprint_ticks,
        game.momentum.sprint_share(),
        game.momentum.best_straight,
        game.momentum.tier_ups,
        game.momentum.exhaustions,
        game.momentum.turns_bled,
        game.momentum.food_sprinting,
        game.momentum.momentum_points,
        game.momentum.refuelled,
        game.momentum.hud_label(game.is_sprinting),
    );
    println!(
        "  forage: sprouted={} eaten sprout={} ripe={} golden={} rotten={} stolen={} withered={} pts={} best_streak={} live={} hud={:?}",
        game.forage.sprouted,
        game.forage.eaten_sprout,
        game.forage.eaten_ripe,
        game.forage.eaten_golden,
        game.forage.eaten_rotten,
        game.forage.stolen,
        game.forage.withered,
        game.forage.points_total,
        game.forage.best_golden_streak,
        game.forage.patches.len(),
        game.forage.hud_label(),
    );
    println!(
        "  remnant: deaths={} shards_left={} reclaimed={} hearts={} stolen={} hearts_stolen={} dissolved={} legacies={} best_streak={} frag={} pts={} graves={} live={} hud={:?}",
        game.remnant.deaths_remembered,
        game.remnant.shards_left,
        game.remnant.reclaimed,
        game.remnant.hearts_reclaimed,
        game.remnant.stolen,
        game.remnant.hearts_stolen,
        game.remnant.dissolved,
        game.remnant.legacies,
        game.remnant.best_legacy_streak,
        game.remnant.fragments,
        game.remnant.points_total,
        game.remnant.graves.len(),
        game.remnant.shards.len(),
        game.remnant.hud_label(),
    );
    println!(
        "  coilcraft: rank={} guards={} saves={} lashes={} rivals_hit={} cleared={} sheds={} segments_spent={} pts={} guard_left={} phase_left={} husk={} hud={:?}",
        game.coilcraft.rank(),
        game.coilcraft.guards_cast,
        game.coilcraft.guard_saves,
        game.coilcraft.lashes_cast,
        game.coilcraft.lash_rivals_hit,
        game.coilcraft.lash_cleared,
        game.coilcraft.sheds_cast,
        game.coilcraft.segments_spent,
        game.coilcraft.points_total,
        game.coilcraft.guard_ticks,
        game.coilcraft.phase_ticks,
        game.coilcraft.husk.len(),
        game.coilcraft.hud_label(game.snake.body.len()),
    );
    println!(
        "  deck: rank={} banked={} opened={} liquidated={} golden={} stale={} best_tempo={} pts={} coins={} prompts={} hand={} hud={:?}",
        game.pending_interrupts.rank(),
        game.pending_interrupts.banked,
        game.pending_interrupts.opened,
        game.pending_interrupts.liquidated,
        game.pending_interrupts.golden_opened,
        game.pending_interrupts.stale_opened,
        game.pending_interrupts.best_tempo_streak,
        game.pending_interrupts.points_total,
        game.pending_interrupts.coins_total,
        game.pending_interrupts.prompts,
        game.pending_interrupts.len(),
        game.pending_interrupts.hud_label(),
    );
    println!(
        "  hud: mode={} frames={} peak_raw={} overflow_share={:.2} urgent_shown={}/{} hidden_total={} fresh_shown_total={} fresh_now={:?} strip={:?}",
        game.hud_focus.mode.name(),
        game.hud_focus.frames,
        game.hud_focus.peak_raw_width,
        game.hud_focus.overflow_share(),
        game.hud_focus.urgent_shown_total,
        game.hud_focus.urgent_total_total,
        game.hud_focus.hidden_total,
        game.hud_focus.fresh_shown_total,
        game.hud_focus.fresh_keys(game.sim_tick),
        game.hud_focus
            .layout_for_display(
                &game.hud_segments(),
                snake_game::game::HUD_DEFAULT_BUDGET,
                game.sim_tick,
            )
            .lines,
    );
    println!(
        "  wayfinder: pref={} target={:?} trail={} flow={} best_flow={} picked={} routes={} bonuses={} bonus_pts={} best_bonus={} contested_warn={} blocked_repicks={} followed={}/{} hud={:?}",
        game.wayfinder.preference.name(),
        game.wayfinder
            .target
            .map(|target| format!("{}@{}d", target.kind.label(), target.distance)),
        game.wayfinder.trail.len(),
        game.wayfinder.flow,
        game.wayfinder.best_flow,
        game.wayfinder.targets_picked,
        game.wayfinder.routes_completed,
        game.wayfinder.trailblazer_bonuses,
        game.wayfinder.bonus_points_total,
        game.wayfinder.best_bonus,
        game.wayfinder.contested_warnings,
        game.wayfinder.blocked_repicks,
        game.wayfinder.steps_followed,
        game.wayfinder.steps_total,
        game.wayfinder.hud_label(),
    );
    println!(
        "  reflex: meter={:.1} armed={} dodges={} missed={} missed_no_turn={} best_chain={} pts={} avoided=wall{}/body{}/hazard{} hud={:?}",
        game.reflex.meter,
        game.reflex.armed,
        game.reflex.dodges,
        game.reflex.missed,
        game.reflex.missed_no_turn,
        game.reflex.best_chain,
        game.reflex.points_total,
        game.reflex.avoided_wall,
        game.reflex.avoided_body,
        game.reflex.avoided_hazard,
        game.reflex.hud_label(),
    );
    println!(
        "  territory: turf={}% peak={}% rivals={} painted={} stolen={} lost={} faded={} enclosures={} enclosed_cells={} best={} pts={} rank={} hud={:?}",
        game.territory.coverage_percent(),
        game.territory.peak_permille / 10,
        game.territory.rival_cells(),
        game.territory.painted_total,
        game.territory.stolen_from_rivals,
        game.territory.lost_to_rivals,
        game.territory.faded_total,
        game.territory.enclosures,
        game.territory.enclosed_cells_total,
        game.territory.best_enclosure,
        game.territory.points_total,
        game.territory.rank(),
        game.territory.hud_label(),
    );
    println!(
        "  hunt: spawned={} caught={} mouse={} hare={} fawn={} stolen={} winded={} sight_blocked={} ambush={} ambush_pts={} sun_hidden={} sun_keen={} front_hidden={} pts={} best={} longest_chase={} streak={} live={} rank={} hud={:?}",
        game.hunt.spawned,
        game.hunt.caught,
        game.hunt.caught_mouse,
        game.hunt.caught_hare,
        game.hunt.caught_fawn,
        game.hunt.stolen,
        game.hunt.winded_catches,
        game.hunt.sight_blocked_ticks,
        game.hunt.ambush_catches,
        game.hunt.ambush_points,
        game.hunt.sun_hidden_ticks,
        game.hunt.sun_keen_ticks,
        game.hunt.front_hidden_ticks,
        game.hunt.points_total,
        game.hunt.best_catch,
        game.hunt.longest_chase,
        game.hunt.streak,
        game.hunt.prey.len(),
        game.hunt.rank(),
        game.hunt.hud_label(game.snake.head()),
    );
    println!(
        "  season: {} front={} int={} left={} next={} exposure={:.0} peak={:.0} fronts={} turns={} years={} attunements={} refused={} pts={} coins={} rank={} hud={:?}",
        game.season.season.name(),
        game.season.front.name(),
        game.season.intensity,
        game.season.front_ticks_left,
        game.season.next_front.name(),
        game.season.exposure,
        game.season.exposure_peak,
        game.season.fronts_seen,
        game.season.seasons_turned,
        game.season.years,
        game.season.attunements,
        game.season.refused,
        game.season.points_total,
        game.season.coins_total,
        game.season.rank(),
        game.season.hud_label(),
    );
    println!(
        "  digestion: eaten={} (food={} bonus={} forage={} golden={} prey={}) digested={} gut={} peak_gut={} chain={} best_chain={} bonus_pts={} best_bonus={} stuffed_events={} stuffed_ticks={} spilled={} spilled_value={} spill_shards={} dropped={} rank={} hud={:?}",
        game.digestion.eaten,
        game.digestion.eaten_food,
        game.digestion.eaten_bonus,
        game.digestion.eaten_forage,
        game.digestion.eaten_golden,
        game.digestion.eaten_prey,
        game.digestion.digested,
        game.digestion.boluses.len(),
        game.digestion.peak_gut,
        game.digestion.chain,
        game.digestion.best_chain,
        game.digestion.bonus_total,
        game.digestion.best_bonus,
        game.digestion.stuffed_events,
        game.digestion.stuffed_ticks,
        game.digestion.spilled,
        game.digestion.spilled_value,
        game.digestion.spill_shards,
        game.digestion.dropped,
        game.digestion.rank(),
        game.digestion.hud_label(),
    );
    println!(
        "  shadow: phase={} sun={:?} len={} head_sun={} coverage={}% deep_cells={} shade_ticks={} deep_ticks={} best_lurk={} meter={} umbral={} entries={} feasts={} feast_pts={} best_feast={} phase_changes={} rank={} hud={:?}",
        game.shadow.sun().phase.name(),
        game.shadow.sun().toward,
        game.shadow.sun().shadow_length,
        game.shadow.head_sun,
        game.shadow.coverage_percent(),
        game.shadow.deep_cells,
        game.shadow.ticks_in_shade,
        game.shadow.ticks_in_deep_shade,
        game.shadow.best_shade_streak,
        game.shadow.shade_meter,
        game.shadow.umbral_ticks,
        game.shadow.umbral_entries,
        game.shadow.feasts,
        game.shadow.feast_points,
        game.shadow.best_feast,
        game.shadow.phase_changes,
        game.shadow.rank(),
        game.shadow.hud_label(),
    );
    println!(
        "  conductor: section={} int={:.2} target={:.2} tension={:.2} bright={:.2} cause={} transitions={} climax={} dread={} releases={} visited={} peak={:.2} form={:?} spark={} hud={:?}",
        game.conductor.section.name(),
        game.conductor.intensity,
        game.conductor.target_intensity,
        game.conductor.tension,
        game.conductor.brightness,
        game.conductor.cause.name(),
        game.conductor.transitions,
        game.conductor.climax_entries,
        game.conductor.dread_entries,
        game.conductor.releases,
        game.conductor.sections_visited(),
        game.conductor.peak_intensity(),
        game.conductor.section_ticks_total,
        game.conductor.sparkline(),
        game.conductor.hud_label(),
    );
    println!(
        "  serpent: posture={} transitions={} alert={} flicks={} rattle_entries={} rattle_ticks={} form={:?} rank={} hud={:?}",
        game.serpent.posture.name(),
        game.serpent.transitions,
        game.serpent.alert_entries,
        game.serpent.flicks,
        game.serpent.rattle_entries,
        game.serpent.rattle_ticks,
        game.serpent.ticks_total,
        game.serpent.rank(),
        game.serpent.hud_label(),
    );
    println!(
        "  scent: sample={} {} str={} own={} track={} best={} followed={} against={} confused={} sniffs={} bonuses={} bonus_pts={} danger_warn={} coverage={}% peak={} rank={} hud={:?}",
        game.scent.sample.channel.name(),
        game.scent
            .sample
            .direction
            .map_or("◎", snake_game::game::direction_arrow),
        game.scent.sample.strength,
        game.scent.sample.own_strength,
        game.scent.track_steps,
        game.scent.best_track,
        game.scent.followed_steps,
        game.scent.against_steps,
        game.scent.confused_steps,
        game.scent.sniffs,
        game.scent.bonuses,
        game.scent.bonus_points,
        game.scent.danger_warnings,
        game.scent.coverage_percent(),
        game.scent.peak_strength,
        game.scent.rank(),
        game.scent.hud_label(),
    );
    println!(
        "  terrain: lvl={} slope={} climbed={} descended={} climb_steps={} descent_steps={} best_drop={} summits={} summit_pts={} gravity={} gravity_pts={} valley_rests={} steep={} stood={}..{} relief={:?} summit_cells={} rank={} hud={:?}",
        game.terrain.head_level,
        game.terrain.last_slope,
        game.terrain.climbed,
        game.terrain.descended,
        game.terrain.climb_steps,
        game.terrain.descent_steps,
        game.terrain.best_descent,
        game.terrain.summits,
        game.terrain.summit_points,
        game.terrain.gravity_bonuses,
        game.terrain.gravity_points,
        game.terrain.valley_rests,
        game.terrain.steep_climbs,
        game.terrain.lowest_reached,
        game.terrain.highest_reached,
        game.terrain.relief(),
        game.terrain.summit_count(),
        game.terrain.rank(),
        game.terrain.hud_label(),
    );
    println!(
        "  water: depth={} current={} wet_steps={} swim={} with={} against={} best_surge={} springs={}/{} spring_pts={} surge={} surge_pts={} splashes={} strong={} floods={} droughts={} frozen_ticks={} washes={} deepest={} coverage={}% flood_lvl={} rank={} hud={:?}",
        game.water.head_depth,
        game.water.last_current,
        game.water.wet_steps,
        game.water.swim_steps,
        game.water.with_steps,
        game.water.against_steps,
        game.water.best_surge,
        game.water.springs_claimed,
        game.water.springs.len(),
        game.water.spring_points,
        game.water.surge_bonuses,
        game.water.surge_points,
        game.water.splashes,
        game.water.strong_currents,
        game.water.floods,
        game.water.droughts,
        game.water.frozen_ticks,
        game.water.scent_washes,
        game.water.deepest_reached,
        game.water.coverage_percent(),
        game.water.flood,
        game.water.rank(),
        game.water.hud_label(),
    );
    println!(
        "  flora: head_density={} concealed={} streak={} best_conceal={} cover_ticks={} concealed_ticks={} ambush={} ambush_pts={} rustles={} tramples={} prey_tramples={} seeds={} picked={} planted={} grown={} spread={} withered={} masks={} brush={} coverage={}% cover={}% dug_cells={} digger_grown={} bilby_cover_holds={} rank={} hud={:?}",
        game.flora.head_density,
        game.flora.concealed,
        game.flora.conceal_streak,
        game.flora.best_conceal,
        game.flora.cover_ticks,
        game.flora.concealed_ticks,
        game.flora.ambushes,
        game.flora.ambush_points,
        game.flora.rustles,
        game.flora.tramples,
        game.flora.prey_tramples,
        game.flora.seeds_carried,
        game.flora.seeds_picked,
        game.flora.seeds_planted,
        game.flora.grown,
        game.flora.spread,
        game.flora.withered,
        game.flora.scent_masks,
        game.flora.brush_steps,
        game.flora.coverage_percent(),
        game.flora.cover_percent(),
        game.flora.engineered_cells,
        game.flora.digger_grown,
        game.bilby.cover_holds,
        game.flora.rank(),
        game.flora.hud_label(),
    );
    println!(
        "  wind: compass={} base={} head_speed={} align={} sheltered={} gusting={} downwind_streak={} best_downwind={} best_tailwind={} tail_ticks={} head_ticks={} shelter_ticks={} exposed_ticks={} gust_ticks={} gusts={} veers={} bonuses={} bonus_pts={} seeds_blown={} prey_winded={} shelter={}% mean_air={}.{} rank={} hud={:?}",
        game.wind.compass,
        game.wind.base_speed,
        game.wind.head_speed,
        game.wind.head_alignment,
        game.wind.head_sheltered,
        game.wind.head_gusting,
        game.wind.downwind_streak,
        game.wind.best_downwind,
        game.wind.best_tailwind,
        game.wind.tailwind_ticks,
        game.wind.headwind_ticks,
        game.wind.shelter_ticks,
        game.wind.exposed_ticks,
        game.wind.gust_ticks,
        game.wind.gusts_felt,
        game.wind.veers,
        game.wind.downwind_bonuses,
        game.wind.downwind_points,
        game.wind.seeds_blown,
        game.wind.prey_winded,
        game.wind.shelter_percent(),
        game.wind.mean_speed_x10() / 10,
        game.wind.mean_speed_x10() % 10,
        game.wind.rank(),
        game.wind.hud_label(),
    );
    println!(
        "  thermal: body={} zone={} head_ambient={} body_ambient={} trend={} warm_streak={} best_warm={} bask={} best_bask={} zones={:?} sweet={} sweet_pts={} warm_ups={} cool_offs={} torpid_warn={} overheat_warn={} coldest={} hottest={} warm_board={}% mean_ambient={} rank={} hud={:?}",
        game.thermal.body_degrees(),
        game.thermal.zone.name(),
        game.thermal.head_ambient_milli / 1000,
        game.thermal.body_ambient_milli / 1000,
        game.thermal.trend_milli,
        game.thermal.warm_streak,
        game.thermal.best_warm_streak,
        game.thermal.bask_streak,
        game.thermal.best_bask_streak,
        game.thermal.zone_ticks,
        game.thermal.sweet_bonuses,
        game.thermal.sweet_points,
        game.thermal.warm_ups,
        game.thermal.cool_offs,
        game.thermal.torpid_warnings,
        game.thermal.overheat_warnings,
        game.thermal.coldest_body_milli / 1000,
        game.thermal.hottest_body_milli / 1000,
        game.thermal.warm_percent(),
        game.thermal.mean_ambient_milli() / 1000,
        game.thermal.rank(),
        game.thermal.hud_label(),
    );
    println!(
        "  echo: effective={} zone={} emission={} masking={} heard={} quiet_streak={} best_quiet={} zones={:?} silent={} silent_pts={} quiet_runs={} loud_warn={} peak={} noise_bolts={} noise_alerts={} rank={} hud={:?}",
        game.echo.effective,
        game.echo.zone.name(),
        game.echo.emission,
        game.echo.masking,
        game.echo.audible_radius(),
        game.echo.quiet_streak,
        game.echo.best_quiet_streak,
        game.echo.zone_ticks,
        game.echo.silent_catches,
        game.echo.silent_points,
        game.echo.quiet_runs,
        game.echo.loud_warnings,
        game.echo.peak_effective,
        game.hunt.noise_bolts,
        game.hunt.noise_alerts,
        game.echo.rank(),
        game.echo.hud_label(),
    );
    println!(
        "  decay: stage={} fert_head={} deposits={} deposited={} rotted={} fertility_made={} rich_made={} rich={} ripe={} remains={} harvests={} harvest_pts={} stench_ticks={} stench_warn={} masks={} flora_fed={} rich_grazes={} mean_fert_x10={} rank={} hud={:?}",
        game.decay.head_stage.name(),
        game.decay.fertility_at(game.decay.head),
        game.decay.deposits,
        game.decay.deposited_mass,
        game.decay.rotted_mass,
        game.decay.fertility_made,
        game.decay.rich_made,
        game.decay.rich_cells(),
        game.decay.ripe_cells(),
        game.decay.total_remains(),
        game.decay.harvests,
        game.decay.harvest_points,
        game.decay.stench_ticks,
        game.decay.stench_warnings,
        game.decay.scent_masks,
        game.decay.flora_fed,
        game.hunt.rich_grazes,
        game.decay.mean_fertility_x10(),
        game.decay.rank(),
        game.decay.hud_label(),
    );
    println!(
        "  fire: stage={} head_flame={} head_smoke={} ignitions={} sparks={} burned={} flora_burned={} ash={} peak={} flames={} smoke_cells={} scar={} smoke_ticks={} masks={} burn_ticks={} burn_warn={} hearth={} ember={} ember_pts={} doused={} rank={} hud={:?}",
        game.fire.head_stage.name(),
        game.fire.head_flame,
        game.fire.head_smoke,
        game.fire.ignitions,
        game.fire.sparks,
        game.fire.cells_burned,
        game.fire.flora_burned,
        game.fire.ash_made,
        game.fire.peak_flames,
        game.fire.burning_cells(),
        game.fire.smoke_cells(),
        game.fire.scar_cells(),
        game.fire.smoke_ticks,
        game.fire.smoke_masks,
        game.fire.burn_ticks,
        game.fire.burn_warnings,
        game.fire.hearth_ticks,
        game.fire.ember_eats,
        game.fire.ember_points,
        game.fire.doused,
        game.fire.rank(),
        game.fire.hud_label(),
    );
    println!(
        "  mycelium: stage={} head_hyphae={} head_fruit={} colonies={} planted={} spread={} web={} mature={} coverage={}% caps={} peak_caps={} flushes={} harvests={} harvest_pts={} spores={} picked={} flora_fed={} sterilized={} web_eats={} web_pts={} rank={} hud={:?}",
        game.mycelium.head_stage.name(),
        game.mycelium.head_hyphae,
        game.mycelium.head_fruit,
        game.mycelium.colonies_seeded,
        game.mycelium.colonies_planted,
        game.mycelium.spread_cells,
        game.mycelium.web_cells(),
        game.mycelium.mature_cells(),
        game.mycelium.coverage_percent(),
        game.mycelium.fruiting_cells(),
        game.mycelium.peak_fruiting,
        game.mycelium.flushes,
        game.mycelium.harvests,
        game.mycelium.harvest_points,
        game.mycelium.spores_carried,
        game.mycelium.spores_picked,
        game.mycelium.flora_fed,
        game.mycelium.sterilized,
        game.mycelium.web_eats,
        game.mycelium.web_points,
        game.mycelium.rank(),
        game.mycelium.hud_label(),
    );
    println!(
        "  pollinator: stage={} head_bloom={} head_fruit={} head_hive={} head_honey={} bees_near={} hives={} burned={} bees={} visits={} pollinated={} snake_pollinated={} fruit_set={} bloom={} peak_bloom={} fruit={} peak_fruit={} superblooms={} fruit_harvests={} fruit_pts={} deposits={} honey_banked={} honey_total={} honey_harvests={} honey_pts={} calm={} stings={} aggro={} grounded={} wind_blown={} rank={} hud={:?}",
        game.pollinator.head_stage.name(),
        game.pollinator.head_bloom,
        game.pollinator.head_fruit,
        game.pollinator.head_hive,
        game.pollinator.head_honey,
        game.pollinator.bees_near_head,
        game.pollinator.hive_count(),
        game.pollinator.hives_burned,
        game.pollinator.bees.len(),
        game.pollinator.flower_visits,
        game.pollinator.pollinated,
        game.pollinator.snake_pollinated,
        game.pollinator.fruit_set,
        game.pollinator.bloom_cells(),
        game.pollinator.peak_bloom_cells,
        game.pollinator.fruit_cells(),
        game.pollinator.peak_fruit_cells,
        game.pollinator.superblooms,
        game.pollinator.fruit_harvests,
        game.pollinator.fruit_points,
        game.pollinator.nectar_deposits,
        game.pollinator.honey_banked,
        game.pollinator.honey_total(),
        game.pollinator.honey_harvests,
        game.pollinator.honey_points,
        game.pollinator.calm_harvests,
        game.pollinator.stings,
        game.pollinator.aggro_ticks,
        game.pollinator.grounded_steps,
        game.pollinator.wind_blown,
        game.pollinator.rank(),
        game.pollinator.hud_label(),
    );
    println!(
        "  aviary: state={} flock={} flying={} peak_flying={} roosts={} burned={} flights={} meals={} fruit_eaten={} seed_meals={} seeds_dropped={} flushes={} alarms={} choruses={} roost_returns={} caught={} owl_strikes={} fledged={} murmurations={} grounded={} wind_blown={} near_head={} rank={} hud={:?}",
        game.aviary.flock_state(),
        game.aviary.birds.len(),
        game.aviary.flying_count(),
        game.aviary.peak_flying,
        game.aviary.roost_count(),
        game.aviary.roosts_burned,
        game.aviary.flights,
        game.aviary.meals,
        game.aviary.fruit_eaten,
        game.aviary.seed_meals,
        game.aviary.seeds_dropped,
        game.aviary.flushes,
        game.aviary.alarms,
        game.aviary.choruses,
        game.aviary.roost_returns,
        game.aviary.caught,
        game.aviary.owl_strikes,
        game.aviary.fledged,
        game.aviary.murmurations,
        game.aviary.grounded_steps,
        game.aviary.wind_blown,
        game.aviary.birds_near_head,
        game.aviary.rank(),
        game.aviary.hud_label(),
    );
    println!(
        "  burrow: state={} systems={} moles={} tunnels={} dug={} mounds={} mole_meals={} worms_up={} surface={} peak_surface={} worms_eaten={} caught={} fled={} flooded={} relocated={} recolonized={} shelter_ticks={} prey_escapes={} aeration={} rank={} hud={:?}",
        game.burrow.colony_state(),
        game.burrow.system_count(),
        game.burrow.moles.len(),
        game.burrow.tunnel_cells(),
        game.burrow.tunnels_dug,
        game.burrow.mounds_raised,
        game.burrow.mole_meals,
        game.burrow.worms_up,
        game.burrow.surface_worms,
        game.burrow.peak_surface_worms,
        game.burrow.worms_eaten,
        game.burrow.caught,
        game.burrow.fled,
        game.burrow.flooded,
        game.burrow.relocated,
        game.burrow.recolonized,
        game.burrow.shelter_ticks,
        game.burrow.prey_escapes,
        game.burrow.aeration_boosts,
        game.burrow.rank(),
        game.burrow.hud_label(),
    );
    println!(
        "  dew: state={} heavy={} peak_heavy={} frost={} fog={} peak_fog={} pearls_ready={} dewfalls={} hoarfrosts={} burn_offs={} melts={} fog_banks={} drinks={} pearls={} frostbites={} fog_ticks={} glide={} scent_washed={} flame_damped={} moisture_returned={} rank={} hud={:?}",
        game.dew.morning_state(),
        game.dew.heavy_cells,
        game.dew.peak_heavy,
        game.dew.frost_cells,
        game.dew.fog_cells,
        game.dew.peak_fog,
        game.dew.pearls_ready,
        game.dew.dewfalls,
        game.dew.hoarfrosts,
        game.dew.burn_offs,
        game.dew.melts,
        game.dew.fog_banks,
        game.dew.drinks,
        game.dew.pearls,
        game.dew.frostbites,
        game.dew.fog_ticks,
        game.dew.glide_ticks,
        game.dew.scent_washed,
        game.dew.flame_damped,
        game.dew.moisture_returned,
        game.dew.rank(),
        game.dew.hud_label(),
    );
    println!(
        "  firefly: state={} flying={} peak_flying={} flashing={} sync={}% peak_sync={}% glow_cells={} habitat={} emergences={} synchronies={} caught={} lantern={} lantern_total={} scatters={} lights_outs={} glow_ticks={} fog_lit={} rank={} hud={:?}",
        game.firefly.display_state(),
        game.firefly.flying,
        game.firefly.peak_flying,
        game.firefly.flashing,
        game.firefly.synchrony_permille / 10,
        game.firefly.peak_synchrony / 10,
        game.firefly.glow_cells,
        game.firefly.habitat_cells,
        game.firefly.emergences,
        game.firefly.synchronies,
        game.firefly.caught,
        game.firefly.lantern_ticks,
        game.firefly.lantern_ticks_total,
        game.firefly.scatters,
        game.firefly.lights_outs,
        game.firefly.glow_ticks,
        game.firefly.fog_lit_ticks,
        game.firefly.rank(),
        game.firefly.hud_label(),
    );
    println!(
        "  tide: moon={} state={} level={} rising={} flooded={} peak_flooded={} mudflat={} peak_mudflat={} pools={} wrack={} high={} low={} spring={} neap={} surges={} gifts={}/{} washed={} drag={} flat_ticks={} rank={} hud={:?}",
        game.tide.moon.name(),
        game.tide.display_state(),
        game.tide.level_milli,
        game.tide.rising,
        game.tide.flooded_cells,
        game.tide.peak_flooded,
        game.tide.mudflat_cells,
        game.tide.peak_mudflat,
        game.tide.pool_cells,
        game.tide.wrack_cells,
        game.tide.high_waters,
        game.tide.low_waters,
        game.tide.spring_tides,
        game.tide.neap_tides,
        game.tide.surges,
        game.tide.gifts_collected,
        game.tide.gifts_spawned,
        game.tide.gifts_washed,
        game.tide.drag_ticks,
        game.tide.mudflat_ticks,
        game.tide.rank(),
        game.tide.hud_label(),
    );
    println!(
        "  butterfly: state={} adults={} flying={} nectaring={} chrysalis={} caterpillar={} egg={} emerged={} witnessed={} hatched={} pupated={} eggs_laid={} nectar_stops={} escorts={} escort_nectars={} escort_pts={} kaleidoscopes={} scatters={} roosts={} grazed={} dust_ticks={} peak_adults={} peak_flying={} rank={} hud={:?}",
        game.butterfly.display_state(),
        game.butterfly.adults,
        game.butterfly.flying,
        game.butterfly.nectaring,
        game.butterfly.chrysalises,
        game.butterfly.caterpillars,
        game.butterfly.eggs,
        game.butterfly.emergences,
        game.butterfly.witnessed,
        game.butterfly.hatched,
        game.butterfly.pupated,
        game.butterfly.eggs_laid,
        game.butterfly.nectar_stops,
        game.butterfly.escort_joins,
        game.butterfly.escort_nectars,
        game.butterfly.escort_points,
        game.butterfly.kaleidoscopes,
        game.butterfly.scatters,
        game.butterfly.roosts,
        game.butterfly.grazed,
        game.butterfly.dust_ticks,
        game.butterfly.peak_adults,
        game.butterfly.peak_flying,
        game.butterfly.rank(),
        game.butterfly.hud_label(),
    );
    println!(
        "  frog: state={} adults={} calling={} hidden={} froglet={} tadpole={} spawn={} matured={} witnessed={} hatched={} legged={} spawn_laid={} calls={} answers={} choruses={} duets={} draft_pts={} plops={} silences={} leaps={} snaps={} ripple_ticks={} peak_adults={} peak_calling={} rank={} hud={:?}",
        game.frog.display_state(),
        game.frog.adults,
        game.frog.calling,
        game.frog.hidden,
        game.frog.froglets,
        game.frog.tadpoles,
        game.frog.spawn,
        game.frog.matured,
        game.frog.witnessed,
        game.frog.hatched,
        game.frog.legged,
        game.frog.spawn_laid,
        game.frog.calls,
        game.frog.answers,
        game.frog.choruses,
        game.frog.duets,
        game.frog.duet_points,
        game.frog.plops,
        game.frog.silences,
        game.frog.leaps,
        game.frog.snaps,
        game.frog.ripple_ticks,
        game.frog.peak_adults,
        game.frog.peak_calling,
        game.frog.rank(),
        game.frog.hud_label(),
    );
    println!(
        "  dragonfly: state={} adults={} hawking={} perched={} emergent={} nymph={} egg={} matured={} witnessed={} hatched={} climbed_out={} eggs_laid={} flights={} joins={} squadrons={} drafts={} draft_pts={} flushes={} groundings={} darts={} hawks={} wake_ticks={} peak_adults={} peak_hawking={} rank={} hud={:?}",
        game.dragonfly.display_state(),
        game.dragonfly.adults,
        game.dragonfly.hawking,
        game.dragonfly.perched,
        game.dragonfly.emergents,
        game.dragonfly.nymphs,
        game.dragonfly.eggs,
        game.dragonfly.matured,
        game.dragonfly.witnessed,
        game.dragonfly.hatched,
        game.dragonfly.climbed_out,
        game.dragonfly.eggs_laid,
        game.dragonfly.flights,
        game.dragonfly.joins,
        game.dragonfly.squadrons,
        game.dragonfly.drafts,
        game.dragonfly.draft_points,
        game.dragonfly.flushes,
        game.dragonfly.groundings,
        game.dragonfly.darts,
        game.dragonfly.hawks,
        game.dragonfly.wake_ticks,
        game.dragonfly.peak_adults,
        game.dragonfly.peak_hawking,
        game.dragonfly.rank(),
        game.dragonfly.hud_label(),
    );
    println!(
        "  snail: state={} adults={} grazing={} sealed={} juvenile={} hatchling={} egg={} matured={} witnessed={} hatched={} shelled={} eggs_laid={} grazes={} steps={} processions={} paces={} pace_pts={} retreats={} sealings={} trail_ticks={} peak_adults={} peak_grazing={} rank={} hud={:?}",
        game.snail.display_state(),
        game.snail.adults,
        game.snail.grazing,
        game.snail.sealed_count,
        game.snail.juveniles,
        game.snail.hatchlings,
        game.snail.eggs,
        game.snail.matured,
        game.snail.witnessed,
        game.snail.hatched,
        game.snail.shelled,
        game.snail.eggs_laid,
        game.snail.grazes,
        game.snail.steps,
        game.snail.processions,
        game.snail.paces,
        game.snail.pace_points,
        game.snail.retreats,
        game.snail.sealings,
        game.snail.trail_ticks,
        game.snail.peak_adults,
        game.snail.peak_grazing,
        game.snail.rank(),
        game.snail.hud_label(),
    );
    println!(
        "  hedgehog: state={} adults={} foraging={} curled={} juvenile={} hoglet={} nest={} matured={} witnessed={} born={} spined={} litters={} forages={} steps={} snuffles={} ambles={} amble_pts={} curls={} hibernations={} rustle_ticks={} peak_adults={} peak_foraging={} resident={} fat={} catches={} anointings={} curl_def={} wakes={} tours={} rank={} hud={:?}",
        game.hedgehog.display_state(),
        game.hedgehog.adults,
        game.hedgehog.foraging,
        game.hedgehog.curled_count,
        game.hedgehog.juveniles,
        game.hedgehog.hoglets,
        game.hedgehog.nests,
        game.hedgehog.matured,
        game.hedgehog.witnessed,
        game.hedgehog.born,
        game.hedgehog.spined,
        game.hedgehog.litters,
        game.hedgehog.forages,
        game.hedgehog.steps,
        game.hedgehog.snuffles,
        game.hedgehog.ambles,
        game.hedgehog.amble_points,
        game.hedgehog.curls,
        game.hedgehog.hibernations,
        game.hedgehog.rustle_ticks,
        game.hedgehog.peak_adults,
        game.hedgehog.peak_foraging,
        game.hedgehog.resident_state.tag(),
        game.hedgehog.fat,
        game.hedgehog.resident_catches,
        game.hedgehog.anointings,
        game.hedgehog.curl_defences,
        game.hedgehog.hibernation_wakes,
        game.hedgehog.tours,
        game.hedgehog.rank(),
        game.hedgehog.hud_label(),
    );
    println!(
        "  raccoon: state={} adults={} out={} washing={} raiding={} juvenile={} kit={} den={} matured={} witnessed={} born={} weaned={} gazes={} shadows={} shadow_pts={} washes={} raids={} raid_washed={} intercepts={} scatters={} torpors={} paw_ticks={} peak_out={} peak_washing={} rank={} hud={:?}",
        game.raccoon.display_state(),
        game.raccoon.adults,
        game.raccoon.foraging,
        game.raccoon.washing_count,
        game.raccoon.carrying_count,
        game.raccoon.juveniles,
        game.raccoon.kits,
        game.raccoon.dens,
        game.raccoon.matured,
        game.raccoon.witnessed,
        game.raccoon.born,
        game.raccoon.weaned,
        game.raccoon.gazes,
        game.raccoon.shadows,
        game.raccoon.shadow_points,
        game.raccoon.washes,
        game.raccoon.raids,
        game.raccoon.raid_washed,
        game.raccoon.intercepts,
        game.raccoon.scatters,
        game.raccoon.torpors,
        game.raccoon.paw_ticks,
        game.raccoon.peak_foraging,
        game.raccoon.peak_washing,
        game.raccoon.rank(),
        game.raccoon.hud_label(),
    );
    println!(
        "  skunk: state={} adults={} out={} digging={} stamped={} juvenile={} kit={} den={} matured={} witnessed={} born={} weaned={} surfeits={} escorts={} escort_pts={} digs={} stamps={} respects={} sprays={} torpors={} track_ticks={} musk_ticks={} peak_out={} peak_digging={} rank={} hud={:?}",
        game.skunk.display_state(),
        game.skunk.adults,
        game.skunk.foraging,
        game.skunk.digging_count,
        game.skunk.stamped_count,
        game.skunk.juveniles,
        game.skunk.kits,
        game.skunk.dens,
        game.skunk.matured,
        game.skunk.witnessed,
        game.skunk.born,
        game.skunk.weaned,
        game.skunk.surfeits,
        game.skunk.escorts,
        game.skunk.escort_points,
        game.skunk.digs,
        game.skunk.stamps,
        game.skunk.respects,
        game.skunk.sprays,
        game.skunk.torpors,
        game.skunk.track_ticks,
        game.skunk.musk_ticks,
        game.skunk.peak_foraging,
        game.skunk.peak_digging,
        game.skunk.rank(),
        game.skunk.hud_label(),
    );
    println!(
        "  opossum: state={} adults={} out={} playing_dead={} hanging={} snuffling={} juvenile={} joey={} den={} matured={} witnessed={} born={} weaned={} passels={} vigils={} vigil_pts={} snuffles={} feigns={} startled={} revivals={} hangs={} drops={} torpors={} track_ticks={} scent_ticks={} peak_out={} peak_hanging={} rank={} hud={:?}",
        game.opossum.display_state(),
        game.opossum.adults,
        game.opossum.foraging,
        game.opossum.feigning_count,
        game.opossum.hanging_count,
        game.opossum.snuffling_count,
        game.opossum.juveniles,
        game.opossum.joeys,
        game.opossum.dens,
        game.opossum.matured,
        game.opossum.witnessed,
        game.opossum.born,
        game.opossum.weaned,
        game.opossum.passels,
        game.opossum.vigils,
        game.opossum.vigil_points,
        game.opossum.snuffles,
        game.opossum.feigns,
        game.opossum.startled,
        game.opossum.revivals,
        game.opossum.hangs,
        game.opossum.drops,
        game.opossum.torpors,
        game.opossum.track_ticks,
        game.opossum.scent_ticks,
        game.opossum.peak_foraging,
        game.opossum.peak_hanging,
        game.opossum.rank(),
        game.opossum.hud_label(),
    );
    println!(
        "  porcupine: state={} adults={} out={} bristled={} gnawing={} juvenile={} porcupette={} den={} matured={} witnessed={} born={} weaned={} prickles={} respects={} respect_pts={} escorts={} escort_pts={} gnaws={} bristles={} startled={} lowerings={} sheds={} torpors={} track_ticks={} gnawed_ticks={} quill_ticks={} peak_out={} peak_bristled={} rank={} hud={:?}",
        game.porcupine.display_state(),
        game.porcupine.adults,
        game.porcupine.foraging,
        game.porcupine.bristled_count,
        game.porcupine.gnawing_count,
        game.porcupine.juveniles,
        game.porcupine.porcupettes,
        game.porcupine.dens,
        game.porcupine.matured,
        game.porcupine.witnessed,
        game.porcupine.born,
        game.porcupine.weaned,
        game.porcupine.prickles,
        game.porcupine.respects,
        game.porcupine.respect_points,
        game.porcupine.escorts,
        game.porcupine.escort_points,
        game.porcupine.gnaws,
        game.porcupine.bristles,
        game.porcupine.startled,
        game.porcupine.lowerings,
        game.porcupine.sheds,
        game.porcupine.torpors,
        game.porcupine.track_ticks,
        game.porcupine.gnawed_ticks,
        game.porcupine.quill_ticks,
        game.porcupine.peak_foraging,
        game.porcupine.peak_bristled,
        game.porcupine.rank(),
        game.porcupine.hud_label(),
    );
    println!(
        "  armadillo: state={} adults={} out={} rolled={} digging={} juvenile={} pup={} den={} matured={} witnessed={} born={} weaned={} rolls={} respects={} respect_pts={} escorts={} escort_pts={} digs={} leaps={} startled={} unrollings={} rolled_shut={} torpors={} track_ticks={} dug_ticks={} burrow_ticks={} peak_out={} peak_rolled={} rank={} hud={:?}",
        game.armadillo.display_state(),
        game.armadillo.adults,
        game.armadillo.foraging,
        game.armadillo.rolled_count,
        game.armadillo.digging_count,
        game.armadillo.juveniles,
        game.armadillo.pups,
        game.armadillo.dens,
        game.armadillo.matured,
        game.armadillo.witnessed,
        game.armadillo.born,
        game.armadillo.weaned,
        game.armadillo.rolls,
        game.armadillo.respects,
        game.armadillo.respect_points,
        game.armadillo.escorts,
        game.armadillo.escort_points,
        game.armadillo.digs,
        game.armadillo.leaps,
        game.armadillo.startled,
        game.armadillo.unrollings,
        game.armadillo.rolls_closed,
        game.armadillo.torpors,
        game.armadillo.track_ticks,
        game.armadillo.dug_ticks,
        game.armadillo.burrow_ticks,
        game.armadillo.peak_foraging,
        game.armadillo.peak_rolled,
        game.armadillo.rank(),
        game.armadillo.hud_label(),
    );
    println!(
        "  platypus: state={} adults={} out={} diving={} chewing={} juvenile={} puggle={} nest={} matured={} witnessed={} hatched={} emerged={} creek={} readings={} reading_pts={} escorts={} escort_pts={} dives={} chews={} splash_flees={} jabs={} torpors={} track_ticks={} slide_ticks={} burrow_ticks={} peak_out={} peak_diving={} rank={} hud={:?}",
        game.platypus.display_state(),
        game.platypus.adults,
        game.platypus.foraging,
        game.platypus.diving_count,
        game.platypus.chewing_count,
        game.platypus.juveniles,
        game.platypus.puggles,
        game.platypus.nests,
        game.platypus.matured,
        game.platypus.witnessed,
        game.platypus.hatched,
        game.platypus.emerged,
        game.platypus.creek_calls,
        game.platypus.readings,
        game.platypus.reading_points,
        game.platypus.escorts,
        game.platypus.escort_points,
        game.platypus.dives,
        game.platypus.chews,
        game.platypus.splash_flees,
        game.platypus.jabs,
        game.platypus.torpors,
        game.platypus.track_ticks,
        game.platypus.slide_ticks,
        game.platypus.burrow_ticks,
        game.platypus.peak_foraging,
        game.platypus.peak_diving,
        game.platypus.rank(),
        game.platypus.hud_label(),
    );
    println!(
        "  pangolin: state={} adults={} out={} feeding={} curled={} juvenile={} pup={} riding={} matured={} witnessed={} born={} weaned={} meetings={} guards={} guard_pts={} feeds={} flicks={} depletions={} curls={} scent_curls={} uncurls={} torpors={} track_ticks={} mound_ticks={} burrow_ticks={} peak_out={} peak_curled={} rank={} hud={:?}",
        game.pangolin.display_state(),
        game.pangolin.adults,
        game.pangolin.foraging,
        game.pangolin.feeding_count,
        game.pangolin.curled_count,
        game.pangolin.juveniles,
        game.pangolin.pups,
        game.pangolin.riding_count,
        game.pangolin.matured,
        game.pangolin.witnessed,
        game.pangolin.born,
        game.pangolin.weaned,
        game.pangolin.meetings,
        game.pangolin.guards,
        game.pangolin.guard_points,
        game.pangolin.feeds,
        game.pangolin.tongue_flicks,
        game.pangolin.mound_depletions,
        game.pangolin.curls,
        game.pangolin.scent_curls,
        game.pangolin.uncurls,
        game.pangolin.torpors,
        game.pangolin.track_ticks,
        game.pangolin.mound_ticks,
        game.pangolin.burrow_ticks,
        game.pangolin.peak_foraging,
        game.pangolin.peak_curled,
        game.pangolin.rank(),
        game.pangolin.hud_label(),
    );
    println!(
        "  chameleon: state={} adults={} out={} aiming={} flushed={} juvenile={} hatchling={} egg={} camo={} matured={} witnessed={} clutches={} hatched={} gatherings={} strikes={} witnessed_strikes={} strike_pts={} flushes={} settles={} torpors={} shed_ticks={} swarm_ticks={} perch_ticks={} peak_out={} peak_aiming={} rank={} hud={:?}",
        game.chameleon.display_state(),
        game.chameleon.adults,
        game.chameleon.perched,
        game.chameleon.aiming_count,
        game.chameleon.flushed_count,
        game.chameleon.juveniles,
        game.chameleon.hatchlings,
        game.chameleon.eggs,
        game.chameleon.mean_camo,
        game.chameleon.matured,
        game.chameleon.witnessed,
        game.chameleon.clutches,
        game.chameleon.hatched,
        game.chameleon.gatherings,
        game.chameleon.strikes,
        game.chameleon.witnessed_strikes,
        game.chameleon.strike_points,
        game.chameleon.flushes,
        game.chameleon.settles,
        game.chameleon.torpors,
        game.chameleon.shed_ticks,
        game.chameleon.swarm_ticks,
        game.chameleon.perch_ticks,
        game.chameleon.peak_perched,
        game.chameleon.peak_aiming,
        game.chameleon.rank(),
        game.chameleon.hud_label(),
    );
    println!(
        "  axolotl: state={} adults={} out={} aiming={} startled={} juvenile={} larva={} egg={} regrowth={} matured={} witnessed={} clutches={} hatched={} gatherings={} gulps={} witnessed_gulps={} gulp_pts={} startles={} settles={} torpors={} trace_ticks={} bed_ticks={} reedbed_ticks={} peak_out={} peak_aiming={} rank={} hud={:?}",
        game.axolotl.display_state(),
        game.axolotl.adults,
        game.axolotl.out_count,
        game.axolotl.aiming_count,
        game.axolotl.startled_count,
        game.axolotl.juveniles,
        game.axolotl.larvae,
        game.axolotl.eggs,
        game.axolotl.mean_regrowth,
        game.axolotl.matured,
        game.axolotl.witnessed,
        game.axolotl.clutches,
        game.axolotl.hatched,
        game.axolotl.gatherings,
        game.axolotl.gulps,
        game.axolotl.witnessed_gulps,
        game.axolotl.gulp_points,
        game.axolotl.startles,
        game.axolotl.settles,
        game.axolotl.torpors,
        game.axolotl.trace_ticks,
        game.axolotl.bed_ticks,
        game.axolotl.reedbed_ticks,
        game.axolotl.peak_out,
        game.axolotl.peak_aiming,
        game.axolotl.rank(),
        game.axolotl.hud_label(),
    );
    println!(
        "  capybara: state={} adults={} out={} grazing={} soaking={} alarmed={} juvenile={} pup={} cohesion={} birds={} matured={} witnessed={} births={} gatherings={} bouts={} witnessed_bouts={} bout_pts={} alarms={} bolts={} settles={} bird_perchings={} torpors={} trace_ticks={} lawn_ticks={} spring_ticks={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.capybara.display_state(),
        game.capybara.adults,
        game.capybara.out_count,
        game.capybara.grazing_count,
        game.capybara.soaking_count,
        game.capybara.alarmed_count,
        game.capybara.juveniles,
        game.capybara.pups,
        game.capybara.cohesion,
        game.capybara.birds,
        game.capybara.matured,
        game.capybara.witnessed,
        game.capybara.births,
        game.capybara.gatherings,
        game.capybara.bouts,
        game.capybara.witnessed_bouts,
        game.capybara.bout_points,
        game.capybara.alarms,
        game.capybara.bolts,
        game.capybara.settles,
        game.capybara.bird_perchings,
        game.capybara.torpors,
        game.capybara.trace_ticks,
        game.capybara.lawn_ticks,
        game.capybara.spring_ticks,
        game.capybara.peak_out,
        game.capybara.peak_cohesion,
        game.capybara.rank(),
        game.capybara.hud_label(),
    );
    println!(
        "  meerkat: state={} adults={} out={} sentinel={}/{} digging={} babysitting={} sunning={} alarmed={} juvenile={} pup={} coverage={} matured={} witnessed={} births={} gatherings={} watches={} witnessed_watches={} watch_pts={} alarms={} aerial={} terrestrial={} bolts={} emergences={} reliefs={} teachings={} siestas={} huddles={} digging_ticks={} peak_out={} peak_coverage={} rank={} hud={:?}",
        game.meerkat.display_state(),
        game.meerkat.adults,
        game.meerkat.out_count,
        game.meerkat.sentinel_count,
        game.meerkat.sentinel_target,
        game.meerkat.foraging_count,
        game.meerkat.babysitting_count,
        game.meerkat.sunning_count,
        game.meerkat.alarmed_count,
        game.meerkat.juveniles,
        game.meerkat.pups,
        game.meerkat.coverage,
        game.meerkat.matured,
        game.meerkat.witnessed,
        game.meerkat.births,
        game.meerkat.gatherings,
        game.meerkat.watches,
        game.meerkat.witnessed_watches,
        game.meerkat.watch_points,
        game.meerkat.alarms,
        game.meerkat.aerial_alarms,
        game.meerkat.terrestrial_alarms,
        game.meerkat.bolts,
        game.meerkat.emergences,
        game.meerkat.reliefs,
        game.meerkat.teachings,
        game.meerkat.siestas,
        game.meerkat.huddles,
        game.meerkat.digging_ticks,
        game.meerkat.peak_out,
        game.meerkat.peak_coverage,
        game.meerkat.rank(),
        game.meerkat.hud_label(),
    );
    println!(
        "  kangaroo: state={} adults={} out={} grazing={} boxing={} hopping={} resting={} alarmed={} juvenile={} joey={} pouch={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} bouts={} witnessed_bouts={} bout_pts={} thumps={} bounds={} hops={} crawls={} shade_rests={} huddles={} trail_ticks={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.kangaroo.display_state(),
        game.kangaroo.adults,
        game.kangaroo.out_count,
        game.kangaroo.grazing_count,
        game.kangaroo.boxing_count,
        game.kangaroo.hopping_count,
        game.kangaroo.resting_count,
        game.kangaroo.alarmed_count,
        game.kangaroo.juveniles,
        game.kangaroo.joeys,
        game.kangaroo.pouch_count,
        game.kangaroo.cohesion,
        game.kangaroo.matured,
        game.kangaroo.witnessed,
        game.kangaroo.births,
        game.kangaroo.emergences,
        game.kangaroo.gatherings,
        game.kangaroo.bouts,
        game.kangaroo.witnessed_bouts,
        game.kangaroo.bout_points,
        game.kangaroo.thumps,
        game.kangaroo.bounds,
        game.kangaroo.hops,
        game.kangaroo.crawls,
        game.kangaroo.shade_rests,
        game.kangaroo.huddles,
        game.kangaroo.trail_ticks,
        game.kangaroo.peak_out,
        game.kangaroo.peak_cohesion,
        game.kangaroo.rank(),
        game.kangaroo.hud_label(),
    );
    println!(
        "  wombat: state={} adults={} out={} grazing={} digging={} marking={} diving={} blocking={} in_burrow={} juvenile={} joey={} pouch={} fresh_marks={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} markings={} witnessed_markings={} mark_pts={} alarms={} dives={} rump_blocks={} reemergences={} grazes={} digs={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.wombat.display_state(),
        game.wombat.adults,
        game.wombat.out_count,
        game.wombat.grazing_count,
        game.wombat.digging_count,
        game.wombat.marking_count,
        game.wombat.diving_count,
        game.wombat.blocking_count,
        game.wombat.burrow_count,
        game.wombat.juveniles,
        game.wombat.joeys,
        game.wombat.pouch_count,
        game.wombat.fresh_marks,
        game.wombat.confidence,
        game.wombat.cohesion,
        game.wombat.matured,
        game.wombat.witnessed,
        game.wombat.births,
        game.wombat.emergences,
        game.wombat.gatherings,
        game.wombat.markings,
        game.wombat.witnessed_markings,
        game.wombat.mark_points,
        game.wombat.alarms,
        game.wombat.dives,
        game.wombat.rump_blocks,
        game.wombat.reemergences,
        game.wombat.grazes,
        game.wombat.digs,
        game.wombat.peak_out,
        game.wombat.peak_cohesion,
        game.wombat.rank(),
        game.wombat.hud_label(),
    );
    println!(
        "  echidna: state={} adults={} out={} foraging={} tearing={} flicking={} curling={} curled={} uncurling={} shade={} juvenile={} puggle={} pouch={} rich_mounds={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} tears={} bouts={} witnessed_bouts={} bout_pts={} flicks={} depletions={} alarms={} curls={} uncurls={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.echidna.display_state(),
        game.echidna.adults,
        game.echidna.out_count,
        game.echidna.foraging_count,
        game.echidna.tearing_count,
        game.echidna.flicking_count,
        game.echidna.curling_count,
        game.echidna.curled_count,
        game.echidna.uncurling_count,
        game.echidna.shade_count,
        game.echidna.juveniles,
        game.echidna.puggles,
        game.echidna.pouch_count,
        game.echidna.rich_mounds,
        game.echidna.confidence,
        game.echidna.cohesion,
        game.echidna.matured,
        game.echidna.witnessed,
        game.echidna.births,
        game.echidna.emergences,
        game.echidna.gatherings,
        game.echidna.tears,
        game.echidna.tongue_bouts,
        game.echidna.witnessed_bouts,
        game.echidna.bout_points,
        game.echidna.flicks,
        game.echidna.mound_depletions,
        game.echidna.alarms,
        game.echidna.curls,
        game.echidna.uncurls,
        game.echidna.peak_out,
        game.echidna.peak_cohesion,
        game.echidna.rank(),
        game.echidna.hud_label(),
    );
    println!(
        "  koala: state={} adults={} out={} foraging={} feeding={} bellowing={} marking={} sleeping={} frozen={} trunk_hugging={} juvenile={} joey={} pouch={} rich_trees={} favourite={} fresh_marks={} toxin={} detox={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} climbs={} bouts={} witnessed_bouts={} bout_pts={} bites={} strippings={} bellows={} witnessed_bellows={} marks={} sleeps={} alarms={} freezes={} thaws={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.koala.display_state(),
        game.koala.adults,
        game.koala.out_count,
        game.koala.foraging_count,
        game.koala.feeding_count,
        game.koala.bellowing_count,
        game.koala.marking_count,
        game.koala.sleeping_count,
        game.koala.frozen_count,
        game.koala.trunk_hug_count,
        game.koala.juveniles,
        game.koala.joeys,
        game.koala.pouch_count,
        game.koala.rich_trees,
        game.koala.favourite_trees,
        game.koala.fresh_marks,
        game.koala.mean_toxin,
        game.koala.detox_rate,
        game.koala.confidence,
        game.koala.cohesion,
        game.koala.matured,
        game.koala.witnessed,
        game.koala.births,
        game.koala.emergences,
        game.koala.gatherings,
        game.koala.climbs,
        game.koala.feed_bouts,
        game.koala.witnessed_bouts,
        game.koala.bout_points,
        game.koala.bites,
        game.koala.tree_strippings,
        game.koala.bellows,
        game.koala.witnessed_bellows,
        game.koala.marks,
        game.koala.sleeps,
        game.koala.alarms,
        game.koala.freezes,
        game.koala.thaws,
        game.koala.peak_out,
        game.koala.peak_cohesion,
        game.koala.rank(),
        game.koala.hud_label(),
    );
    println!(
        "  bilby: state={} adults={} out={} foraging={} digging={} grunting={} burrow-digging={} underground={} scattered={} ear_flushing={} juvenile={} joey={} pouch={} rich_patches={} home_patch={} open_burrows={} heat={} cooling={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} descents={} bouts={} witnessed_bouts={} bout_pts={} pits={} dug_outs={} grunts={} witnessed_grunts={} burrows_dug={} underground_rests={} alarms={} predator_alarms={} hunters_near={} scatters={} reemergences={} peak_out={} peak_cohesion={} rank={} hud={:?}",
        game.bilby.display_state(),
        game.bilby.adults,
        game.bilby.out_count,
        game.bilby.foraging_count,
        game.bilby.digging_count,
        game.bilby.grunting_count,
        game.bilby.burrow_digging_count,
        game.bilby.underground_count,
        game.bilby.scattered_count,
        game.bilby.ear_flush_count,
        game.bilby.juveniles,
        game.bilby.joeys,
        game.bilby.pouch_count,
        game.bilby.rich_patches,
        game.bilby.home_patches,
        game.bilby.open_burrows,
        game.bilby.mean_heat,
        game.bilby.cooling_rate,
        game.bilby.confidence,
        game.bilby.cohesion,
        game.bilby.matured,
        game.bilby.witnessed,
        game.bilby.births,
        game.bilby.emergences,
        game.bilby.gatherings,
        game.bilby.descents,
        game.bilby.dig_bouts,
        game.bilby.witnessed_bouts,
        game.bilby.bout_points,
        game.bilby.pits_dug,
        game.bilby.patch_dug_outs,
        game.bilby.grunts,
        game.bilby.witnessed_grunts,
        game.bilby.burrows_dug,
        game.bilby.underground_rests,
        game.bilby.alarms,
        game.bilby.predator_alarms,
        game.bilby.predator_near,
        game.bilby.scatters,
        game.bilby.reemergences,
        game.bilby.peak_out,
        game.bilby.peak_cohesion,
        game.bilby.rank(),
        game.bilby.hud_label(),
    );
    println!(
        "  quokka: state={} adults={} out={} foraging={} browsing={} grinning={} shade-resting={} in cover={} scattered={} forearm_licking={} juvenile={} joey={} pouch={} rich_shrubs={} home_shrub={} open_cover={} heat={} cooling={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} approaches={} bouts={} witnessed_bouts={} bout_pts={} pruned={} cropped_outs={} grins={} witnessed_grins={} shade_sessions={} cover_rests={} alarms={} scatters={} reemergences={} peak_out={} peak_cohesion={} tail_fat={} fat_stored={} fat_burned={} joey_hides={} rank={} hud={:?}",
        game.quokka.display_state(),
        game.quokka.adults,
        game.quokka.out_count,
        game.quokka.foraging_count,
        game.quokka.browsing_count,
        game.quokka.grinning_count,
        game.quokka.shade_count,
        game.quokka.cover_count,
        game.quokka.scattered_count,
        game.quokka.licking_count,
        game.quokka.juveniles,
        game.quokka.joeys,
        game.quokka.pouch_count,
        game.quokka.rich_shrubs,
        game.quokka.home_shrubs,
        game.quokka.open_cover,
        game.quokka.mean_heat,
        game.quokka.cooling_rate,
        game.quokka.confidence,
        game.quokka.cohesion,
        game.quokka.matured,
        game.quokka.witnessed,
        game.quokka.births,
        game.quokka.emergences,
        game.quokka.gatherings,
        game.quokka.approaches,
        game.quokka.browse_bouts,
        game.quokka.witnessed_bouts,
        game.quokka.bout_points,
        game.quokka.bites_taken,
        game.quokka.shrub_cropped_outs,
        game.quokka.grins,
        game.quokka.witnessed_grins,
        game.quokka.shade_sessions,
        game.quokka.cover_rests,
        game.quokka.alarms,
        game.quokka.scatters,
        game.quokka.reemergences,
        game.quokka.peak_out,
        game.quokka.peak_cohesion,
        game.quokka.mean_tail_fat,
        game.quokka.fat_stored,
        game.quokka.fat_burned,
        game.quokka.joey_hides,
        game.quokka.rank(),
        game.quokka.hud_label(),
    );
    println!(
        "  sugar_glider: state={} adults={} out={} foraging={} gliding={} licking={} barking={} climbing={} torpor={} scattered={} shade={} juvenile={} joey={} pouch={} rich_trees={} home_trees={} open_nests={} body_temp={} heat={} cooling={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} climbs={} glides={} witnessed_glides={} glide_cells={} clean_landings={} bouts={} witnessed_bouts={} bout_pts={} licks={} tapped_outs={} bark_sessions={} insects={} nest_linings={} torpor_rests={} rewarm_ticks={} alarms={} scatters={} reemergences={} peak_out={} peak_cohesion={} fat={} fat_stored={} fat_burned={} joey_hides={} rank={} hud={:?}",
        game.sugar_glider.display_state(),
        game.sugar_glider.adults,
        game.sugar_glider.out_count,
        game.sugar_glider.foraging_count,
        game.sugar_glider.gliding_count,
        game.sugar_glider.licking_count,
        game.sugar_glider.barking_count,
        game.sugar_glider.climbing_count,
        game.sugar_glider.torpor_count,
        game.sugar_glider.scattered_count,
        game.sugar_glider.shade_count,
        game.sugar_glider.juveniles,
        game.sugar_glider.joeys,
        game.sugar_glider.pouch_count,
        game.sugar_glider.rich_trees,
        game.sugar_glider.home_trees,
        game.sugar_glider.open_nests,
        game.sugar_glider.mean_body_temp,
        game.sugar_glider.mean_heat,
        game.sugar_glider.cooling_rate,
        game.sugar_glider.confidence,
        game.sugar_glider.cohesion,
        game.sugar_glider.matured,
        game.sugar_glider.witnessed,
        game.sugar_glider.births,
        game.sugar_glider.emergences,
        game.sugar_glider.gatherings,
        game.sugar_glider.climbs,
        game.sugar_glider.glides,
        game.sugar_glider.witnessed_glides,
        game.sugar_glider.glide_distance_total,
        game.sugar_glider.clean_landings,
        game.sugar_glider.lick_bouts,
        game.sugar_glider.witnessed_bouts,
        game.sugar_glider.bout_points,
        game.sugar_glider.licks_taken,
        game.sugar_glider.trees_tapped_out,
        game.sugar_glider.bark_sessions,
        game.sugar_glider.insects_taken,
        game.sugar_glider.nest_linings,
        game.sugar_glider.torpor_rests,
        game.sugar_glider.rewarm_ticks,
        game.sugar_glider.alarms,
        game.sugar_glider.scatters,
        game.sugar_glider.reemergences,
        game.sugar_glider.peak_out,
        game.sugar_glider.peak_cohesion,
        game.sugar_glider.mean_fat,
        game.sugar_glider.fat_stored,
        game.sugar_glider.fat_burned,
        game.sugar_glider.joey_hides,
        game.sugar_glider.rank(),
        game.sugar_glider.hud_label(),
    );
    println!(
        "  devil: state={} adults={} out={} foraging={} feeding={} displaying={} circling={} tracking={} denning={} scattered={} shade={} juvenile={} joey={} pouch={} rich_carcasses={} carcasses={} bones={} scent_cells={} open_dens={} home_dens={} heat={} cooling={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} appeared={} bouts={} witnessed_bouts={} bout_pts={} crunches={} cleaned={} rotted={} displays={} screeches={} yawns={} yields={} den_rests={} alarms={} scatters={} reemergences={} peak_out={} peak_cohesion={} fat={} fat_stored={} fat_burned={} joey_hides={} rank={} hud={:?}",
        game.devil.display_state(),
        game.devil.adults,
        game.devil.out_count,
        game.devil.foraging_count,
        game.devil.feeding_count,
        game.devil.displaying_count,
        game.devil.circling_count,
        game.devil.tracking_count,
        game.devil.denning_count,
        game.devil.scattered_count,
        game.devil.shade_count,
        game.devil.juveniles,
        game.devil.joeys,
        game.devil.pouch_count,
        game.devil.rich_carcasses,
        game.devil.carcass_cells,
        game.devil.bone_cells,
        game.devil.scent_cells,
        game.devil.open_dens,
        game.devil.home_dens,
        game.devil.mean_heat,
        game.devil.cooling_rate,
        game.devil.confidence,
        game.devil.cohesion,
        game.devil.matured,
        game.devil.witnessed,
        game.devil.births,
        game.devil.emergences,
        game.devil.gatherings,
        game.devil.carcasses_appeared,
        game.devil.crunch_bouts,
        game.devil.witnessed_bouts,
        game.devil.bout_points,
        game.devil.crunches_taken,
        game.devil.carcasses_cleaned,
        game.devil.carcasses_rotted,
        game.devil.displays,
        game.devil.screeches,
        game.devil.yawns,
        game.devil.yields,
        game.devil.den_rests,
        game.devil.alarms,
        game.devil.scatters,
        game.devil.reemergences,
        game.devil.peak_out,
        game.devil.peak_cohesion,
        game.devil.mean_fat,
        game.devil.fat_stored,
        game.devil.fat_burned,
        game.devil.joey_hides,
        game.devil.rank(),
        game.devil.hud_label(),
    );
    println!(
        "  numbat: state={} adults={} out={} foraging={} licking={} listening={} waiting={} tracking={} sheltering={} dashing={} shade={} juvenile={} joey={} clinging={} rich_mounds={} mounds={} breaches_open={} scent_cells={} open_logs={} home_logs={} heat={} cooling={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} gatherings={} found={} bouts={} witnessed_bouts={} bout_pts={} licks={} hollowed={} regrown={} listens={} sniffs={} ear_flicks={} yields={} shelter_rests={} alarms={} dashes={} reemergences={} peak_out={} peak_cohesion={} fat={} fat_stored={} fat_burned={} joey_hides={} rank={} hud={:?}",
        game.numbat.display_state(),
        game.numbat.adults,
        game.numbat.out_count,
        game.numbat.foraging_count,
        game.numbat.licking_count,
        game.numbat.listening_count,
        game.numbat.waiting_count,
        game.numbat.tracking_count,
        game.numbat.sheltering_count,
        game.numbat.dashing_count,
        game.numbat.shade_count,
        game.numbat.juveniles,
        game.numbat.joeys,
        game.numbat.clinging_count,
        game.numbat.rich_mounds,
        game.numbat.mound_cells,
        game.numbat.breach_cells,
        game.numbat.scent_cells,
        game.numbat.open_logs,
        game.numbat.home_logs,
        game.numbat.mean_heat,
        game.numbat.cooling_rate,
        game.numbat.confidence,
        game.numbat.cohesion,
        game.numbat.matured,
        game.numbat.witnessed,
        game.numbat.births,
        game.numbat.emergences,
        game.numbat.gatherings,
        game.numbat.mounds_found,
        game.numbat.lick_bouts,
        game.numbat.witnessed_bouts,
        game.numbat.bout_points,
        game.numbat.licks_taken,
        game.numbat.mounds_hollowed,
        game.numbat.mounds_regrown,
        game.numbat.listens,
        game.numbat.sniffs,
        game.numbat.ear_flicks,
        game.numbat.yields,
        game.numbat.shelter_rests,
        game.numbat.alarms,
        game.numbat.dashes,
        game.numbat.reemergences,
        game.numbat.peak_out,
        game.numbat.peak_cohesion,
        game.numbat.mean_fat,
        game.numbat.fat_stored,
        game.numbat.fat_burned,
        game.numbat.joey_hides,
        game.numbat.rank(),
        game.numbat.hud_label(),
    );
    println!(
        "  quoll: state={} adults={} out={} hunting={} stalking={} pouncing={} feeding={} marking={} hopping={} waiting={} denning={} fleeing={} shade={} juvenile={} joey={} pouch={} claimed_latrines={} latrines={} rich_prey={} prey={} rich_carrion={} carrion={} devil_cells={} open_dens={} home_dens={} scent_cells={} stamina={} rest={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} rendezvous={} prey_found={} carrion_found={} hops={} marks={} stalks={} pounces={} kills={} misses={} carrion_bouts={} witnessed_bouts={} bout_pts={} devil_yields={} waits={} den_rests={} alarms={} flights={} reemergences={} peak_out={} peak_cohesion={} fat={} fat_stored={} fat_burned={} joey_hides={} rank={} hud={:?}",
        game.quoll.display_state(),
        game.quoll.adults,
        game.quoll.out_count,
        game.quoll.hunting_count,
        game.quoll.stalking_count,
        game.quoll.pouncing_count,
        game.quoll.feeding_count,
        game.quoll.marking_count,
        game.quoll.hopping_count,
        game.quoll.waiting_count,
        game.quoll.denning_count,
        game.quoll.fleeing_count,
        game.quoll.shade_count,
        game.quoll.juveniles,
        game.quoll.joeys,
        game.quoll.pouch_count,
        game.quoll.claimed_latrines,
        game.quoll.latrine_cells,
        game.quoll.rich_prey,
        game.quoll.prey_cells,
        game.quoll.rich_carrion,
        game.quoll.carrion_cells,
        game.quoll.devil_cells,
        game.quoll.open_dens,
        game.quoll.home_dens,
        game.quoll.scent_cells,
        game.quoll.mean_stamina,
        game.quoll.rest_rate,
        game.quoll.confidence,
        game.quoll.cohesion,
        game.quoll.matured,
        game.quoll.witnessed,
        game.quoll.births,
        game.quoll.emergences,
        game.quoll.rendezvous,
        game.quoll.prey_found,
        game.quoll.carrion_found,
        game.quoll.den_hops,
        game.quoll.marking_bouts,
        game.quoll.stalks,
        game.quoll.pounces,
        game.quoll.kills,
        game.quoll.misses,
        game.quoll.carrion_bouts,
        game.quoll.witnessed_bouts,
        game.quoll.bout_points,
        game.quoll.devil_yields,
        game.quoll.waits,
        game.quoll.den_rests,
        game.quoll.alarms,
        game.quoll.flights,
        game.quoll.reemergences,
        game.quoll.peak_out,
        game.quoll.peak_cohesion,
        game.quoll.mean_fat,
        game.quoll.fat_stored,
        game.quoll.fat_burned,
        game.quoll.joey_hides,
        game.quoll.rank(),
        game.quoll.hud_label(),
    );
    println!(
        "  bandicoot: state={} adults={} out={} foraging={} snuffling={} digging={} feeding={} pit-digging={} carrying={} waiting={} nest-hidden={} fleeing={} shade={} juvenile={} joey={} pouch={} blooming_pits={} pits={} rich_grubs={} grubs={} rich_fungi={} fungi={} predator_cells={} open_nests={} home_nests={} spore_cells={} stamina={} rest={} confidence={} cohesion={} matured={} witnessed={} births={} emergences={} rendezvous={} grub_patches_found={} fungi_found={} litter trips={} pit bouts={} snuffles={} digs={} finds={} empty_digs={} fungi_bouts={} witnessed_bouts={} bout_pts={} predator_yields={} waits={} nest_rests={} alarms={} flights={} reemergences={} peak_out={} peak_cohesion={} fat={} fat_stored={} fat_burned={} joey_hides={} rich_soil={} soil_enrichments={} spore_seedings={} litter_layers={} rank={} hud={:?}",
        game.bandicoot.display_state(),
        game.bandicoot.adults,
        game.bandicoot.out_count,
        game.bandicoot.foraging_count,
        game.bandicoot.snuffling_count,
        game.bandicoot.digging_count,
        game.bandicoot.feeding_count,
        game.bandicoot.pit_digging_count,
        game.bandicoot.carrying_count,
        game.bandicoot.waiting_count,
        game.bandicoot.nest_hidden_count,
        game.bandicoot.fleeing_count,
        game.bandicoot.shade_count,
        game.bandicoot.juveniles,
        game.bandicoot.joeys,
        game.bandicoot.pouch_count,
        game.bandicoot.blooming_pits,
        game.bandicoot.pit_cells,
        game.bandicoot.rich_grubs,
        game.bandicoot.grub_cells,
        game.bandicoot.rich_fungi,
        game.bandicoot.fungi_cells,
        game.bandicoot.predator_cells,
        game.bandicoot.open_nests,
        game.bandicoot.home_nests,
        game.bandicoot.spore_cells,
        game.bandicoot.mean_stamina,
        game.bandicoot.rest_rate,
        game.bandicoot.confidence,
        game.bandicoot.cohesion,
        game.bandicoot.matured,
        game.bandicoot.witnessed,
        game.bandicoot.births,
        game.bandicoot.emergences,
        game.bandicoot.rendezvous,
        game.bandicoot.grub_patches_found,
        game.bandicoot.fungi_found,
        game.bandicoot.litter_trips,
        game.bandicoot.pit_bouts,
        game.bandicoot.snuffles,
        game.bandicoot.digs,
        game.bandicoot.finds,
        game.bandicoot.empty_digs,
        game.bandicoot.fungi_bouts,
        game.bandicoot.witnessed_bouts,
        game.bandicoot.bout_points,
        game.bandicoot.predator_yields,
        game.bandicoot.waits,
        game.bandicoot.nest_rests,
        game.bandicoot.alarms,
        game.bandicoot.flights,
        game.bandicoot.reemergences,
        game.bandicoot.peak_out,
        game.bandicoot.peak_cohesion,
        game.bandicoot.mean_fat,
        game.bandicoot.fat_stored,
        game.bandicoot.fat_burned,
        game.bandicoot.joey_hides,
        game.bandicoot.rich_soil,
        game.bandicoot.soil_enrichments,
        game.bandicoot.spore_seedings,
        game.bandicoot.litter_layers,
        game.bandicoot.rank(),
        game.bandicoot.hud_label(),
    );
    println!(
        "  cricket: state={} adults={} singing={} hushed={} juvenile={} nymph={} egg={} matured={} witnessed={} hatched={} molted={} clutches={} chirps={} hops={} choruses={} listens={} listen_pts={} hushes={} silences={} song_ticks={} peak_adults={} peak_singing={} dolbear={} rank={} hud={:?}",
        game.cricket.display_state(),
        game.cricket.adults,
        game.cricket.singing,
        game.cricket.hushed_count,
        game.cricket.juveniles,
        game.cricket.nymphs,
        game.cricket.eggs,
        game.cricket.matured,
        game.cricket.witnessed,
        game.cricket.born,
        game.cricket.molted,
        game.cricket.clutches,
        game.cricket.chirps,
        game.cricket.steps,
        game.cricket.choruses,
        game.cricket.listens,
        game.cricket.listen_points,
        game.cricket.hushes,
        game.cricket.silences,
        game.cricket.song_ticks,
        game.cricket.peak_adults,
        game.cricket.peak_singing,
        snake_game::game::cricket_dolbear_temp_c(
            game.cricket.temp_milli
        ),
        game.cricket.rank(),
        game.cricket.hud_label(),
    );
    println!(
        "  owl: state={} adults={} hunting={} flushed={} fledgling={} owlet={} egg={} matured={} witnessed={} hatched={} branched={} clutches={} stoops={} hops={} parliaments={} watches={} watch_pts={} flushes={} silences={} shadow_ticks={} peak_adults={} peak_hunting={} prey_noise={} rank={} hud={:?}",
        game.owl.display_state(),
        game.owl.adults,
        game.owl.hunting,
        game.owl.flushed_count,
        game.owl.fledglings,
        game.owl.owlets,
        game.owl.eggs,
        game.owl.matured,
        game.owl.witnessed,
        game.owl.born,
        game.owl.branched,
        game.owl.clutches,
        game.owl.stoops,
        game.owl.steps,
        game.owl.parliaments,
        game.owl.watches,
        game.owl.watch_points,
        game.owl.flushes,
        game.owl.silences,
        game.owl.shadow_ticks,
        game.owl.peak_adults,
        game.owl.peak_hunting,
        snake_game::game::owl_prey_noise(
            game.owl.prey_noise
        ),
        game.owl.rank(),
        game.owl.hud_label(),
    );
    println!(
        "  deer: state={} adults={} grazing={} startled={} yearling={} fawn={} hidden={} matured={} witnessed={} risen={} at_heel={} calvings={} head_ups={} steps={} herds={} companies={} company_pts={} startles={} beddings={} trail_ticks={} peak_adults={} peak_grazing={} owls_overhead={} antlers={} rank={} hud={:?}",
        game.deer.display_state(),
        game.deer.adults,
        game.deer.grazing,
        game.deer.startled_count,
        game.deer.yearlings,
        game.deer.fawns,
        game.deer.hidden_fawns,
        game.deer.matured,
        game.deer.witnessed,
        game.deer.born,
        game.deer.at_heel,
        game.deer.calvings,
        game.deer.head_ups,
        game.deer.steps,
        game.deer.herds,
        game.deer.companies,
        game.deer.company_points,
        game.deer.startles,
        game.deer.beddings,
        game.deer.trail_ticks,
        game.deer.peak_adults,
        game.deer.peak_grazing,
        snake_game::game::deer_owls_overhead(
            game.deer.owls_hunting
        ),
        game.deer.max_antlers,
        game.deer.rank(),
        game.deer.hud_label(),
    );
    println!(
        "  fox: state={} adults={} hunting={} bolted={} youngster={} cub={} earth={} matured={} witnessed={} emerged={} dispersed={} litters={} ear_pricks={} pounces={} catches={} cached={} steps={} skulks={} shadows={} shadow_pts={} bolts={} dennings={} cache_ticks={} peak_adults={} peak_hunting={} deer_grazing={} brush={} rank={} hud={:?}",
        game.fox.display_state(),
        game.fox.adults,
        game.fox.hunting,
        game.fox.bolted_count,
        game.fox.youngsters,
        game.fox.cubs,
        game.fox.earth_cubs,
        game.fox.matured,
        game.fox.witnessed,
        game.fox.emerged,
        game.fox.dispersed,
        game.fox.litters,
        game.fox.ear_pricks,
        game.fox.pounces,
        game.fox.catches,
        game.fox.cached,
        game.fox.steps,
        game.fox.skulks,
        game.fox.shadows,
        game.fox.shadow_points,
        game.fox.bolts,
        game.fox.dennings,
        game.fox.cache_ticks,
        game.fox.peak_adults,
        game.fox.peak_hunting,
        snake_game::game::fox_prey_deer(
            game.fox.deer_grazing
        ),
        game.fox.max_brush,
        game.fox.rank(),
        game.fox.hud_label(),
    );
    println!(
        "  rabbit: state={} adults={} grazing={} frozen={} youngster={} kit={} warren={} matured={} witnessed={} emerged={} dispersed={} litters={} nibbles={} thumps={} freezes={} binkies={} steps={} colonies={} stillnesses={} stillness_pts={} bolts={} undergrounds={} lawn_ticks={} peak_adults={} peak_grazing={} foxes_hunting={} ears={} rank={} hud={:?}",
        game.rabbit.display_state(),
        game.rabbit.adults,
        game.rabbit.grazing,
        game.rabbit.frozen_count,
        game.rabbit.youngsters,
        game.rabbit.kits,
        game.rabbit.warren_kits,
        game.rabbit.matured,
        game.rabbit.witnessed,
        game.rabbit.emerged,
        game.rabbit.dispersed,
        game.rabbit.litters,
        game.rabbit.nibbles,
        game.rabbit.thumps,
        game.rabbit.freezes,
        game.rabbit.binkies,
        game.rabbit.steps,
        game.rabbit.colonies,
        game.rabbit.stillnesses,
        game.rabbit.stillness_points,
        game.rabbit.bolts,
        game.rabbit.undergrounds,
        game.rabbit.lawn_ticks,
        game.rabbit.peak_adults,
        game.rabbit.peak_grazing,
        snake_game::game::rabbit_danger_foxes(
            game.rabbit.foxes_hunting
        ),
        game.rabbit.max_ears,
        game.rabbit.rank(),
        game.rabbit.hud_label(),
    );
    println!(
        "  trophic: state={} balance={} mean={} trend={:+} volatility={} diversity={}/16 active={} levels={:?} keystone={:?} keystone_drop={} hotspots={} peak_hotspots={} harmonies={} harmony_pts={} recoveries={} fragile={} disturbances={} keystone_shifts={} diversity_peak={} rank={} hud={:?}",
        game.trophic.state.name(),
        game.trophic.balance,
        game.trophic.mean_balance(),
        game.trophic.trend,
        game.trophic.volatility,
        game.trophic.diversity,
        game.trophic.active_groups,
        game.trophic.levels,
        game.trophic.keystone.map_or("none", |g| g.name()),
        game.trophic.keystone_drop,
        game.trophic.hotspot_cells,
        game.trophic.peak_hotspot_cells,
        game.trophic.harmonies,
        game.trophic.harmony_points,
        game.trophic.recoveries,
        game.trophic.fragile_episodes,
        game.trophic.disturbances,
        game.trophic.keystone_shifts,
        game.trophic.diversity_peak,
        game.trophic.rank(),
        game.trophic.hud_label(),
    );
    println!(
        "  frost: state={} ice={}/{} coverage={} mean_tenths={} thin={} thick={} cracked={} rime={} holes={} mean_skin={} head={} glide={} best_glide={} momentum={} freeze_overs={} thaws={} creaks={} breakthroughs={} crossings={} crossing_pts={} slide_lags={} peak_ice={} peak_thickness={} rank={} hud={:?}",
        game.frost.state.name(),
        game.frost.ice_cells,
        game.frost.water_cells,
        game.frost.coverage_permille(),
        game.frost.mean_thickness_tenths(),
        game.frost.thin_cells,
        game.frost.thick_cells,
        game.frost.cracked_cells,
        game.frost.rime_cells,
        game.frost.hole_cells,
        game.frost.mean_skin_milli,
        game.frost.head_thickness,
        game.frost.glide_streak,
        game.frost.best_glide,
        game.frost.momentum,
        game.frost.freeze_overs,
        game.frost.thaws,
        game.frost.creaks,
        game.frost.breakthroughs,
        game.frost.crossings,
        game.frost.crossing_points,
        game.frost.slide_lags,
        game.frost.peak_ice_cells,
        game.frost.peak_thickness,
        game.frost.rank(),
        game.frost.hud_label(),
    );
    println!(
        "  beaver: state={} colony={}A/{}Y/{}K dam={}/{} completeness={} mean_tenths={} pond={} wetland={} logs={} trees={} segments={} breaches={} repairs={} alarms={} crossings={} crossing_pts={} witnessed={} stillnesses={} rank={} hud={:?}",
        game.beaver.state.name(),
        game.beaver.adults,
        game.beaver.yearlings,
        game.beaver.kits,
        game.beaver.complete_segments,
        game.beaver.planned_segments,
        game.beaver.completeness_permille(),
        game.beaver.mean_height_tenths(),
        game.beaver.pond_level,
        game.beaver.wetland_cells,
        game.beaver.logs,
        game.beaver.trees_gnawed,
        game.beaver.segments_completed,
        game.beaver.breaches,
        game.beaver.repairs,
        game.beaver.alarms,
        game.beaver.crossings,
        game.beaver.crossing_points,
        game.beaver.witnessed,
        game.beaver.stillnesses,
        game.beaver.rank(),
        game.beaver.hud_label(),
    );
    println!(
        "  aurora: state={} kp={} vis={} lit={} bright={} corona={} reflected={} charge={} witnesses={} crossings={} discharges={} substorms={} peak_lit={} rank={} hud={:?}",
        game.aurora.state.name(),
        game.aurora.kp,
        game.aurora.visibility,
        game.aurora.lit_cells,
        game.aurora.bright_cells,
        game.aurora.corona_cells,
        game.aurora.reflected_cells,
        game.aurora.charge,
        game.aurora.witnesses,
        game.aurora.crossings,
        game.aurora.discharges,
        game.aurora.substorms,
        game.aurora.peak_lit_cells,
        game.aurora.rank(),
        game.aurora.hud_label(),
    );
    println!(
        "  badger: state={} sett=({},{}) holes={} latrines={} clan={} out={} paths={} worms={} nights={} digs={} alarms={} witnesses={} plays={} follows={} tours={} rank={} hud={:?}",
        game.badger.state.tag(),
        game.badger.sett.x,
        game.badger.sett.y,
        game.badger.entrances.len(),
        game.badger.latrines.len(),
        game.badger.clan.len(),
        game.badger.surfaced,
        game.badger.path_cells(),
        game.badger.worms_eaten,
        game.badger.nights_out,
        game.badger.digs,
        game.badger.alarms,
        game.badger.witnesses,
        game.badger.plays,
        game.badger.path_follows,
        game.badger.tours,
        game.badger.rank(),
        game.badger.hud_label(),
    );
    println!(
        "  bat: state={} roost=({},{}) drinks={} colony={} flying={} lanes={} echo={} moths={} nights={} fledges={} alarms={} witnesses={} echo_located={} follows={} tours={} rank={} hud={:?}",
        game.bat.state.tag(),
        game.bat.roost.x,
        game.bat.roost.y,
        game.bat.drinks.len(),
        game.bat.colony.len(),
        game.bat.flying,
        game.bat.lane_cells(),
        game.bat.echo_cells(),
        game.bat.moths_eaten,
        game.bat.nights_out,
        game.bat.fledges,
        game.bat.alarms,
        game.bat.witnesses,
        game.bat.echo_located,
        game.bat.lane_follows,
        game.bat.tours,
        game.bat.rank(),
        game.bat.hud_label(),
    );
    println!(
        "  otter: state={} holt=({},{}) holes={} family={} out={} lanes={} wake={} fish={} dives={} slides={} outings={} weanings={} alarms={} witnesses={} splashed={} follows={} tours={} rank={} hud={:?}",
        game.otter.state.tag(),
        game.otter.holt.x,
        game.otter.holt.y,
        game.otter.holes.len(),
        game.otter.family.len(),
        game.otter.out,
        game.otter.lane_cells(),
        game.otter.wake_cells(),
        game.otter.fish_caught,
        game.otter.dives,
        game.otter.slides,
        game.otter.outings,
        game.otter.weanings,
        game.otter.alarms,
        game.otter.witnesses,
        game.otter.splashed,
        game.otter.lane_follows,
        game.otter.tours,
        game.otter.rank(),
        game.otter.hud_label(),
    );
    println!(
        "  wolf: state={} den=({},{}) posts={} grounds={} pack={} out={} trails={} sign={} hunger={} takedowns={} chases={} choruses={} rival={} outings={} alarms={} chorus_wit={} marked={} trail_runs={} tours={} rank={} hud={:?}",
        game.wolf.state.tag(),
        game.wolf.den.x,
        game.wolf.den.y,
        game.wolf.posts.len(),
        game.wolf.grounds.len(),
        game.wolf.pack.len(),
        game.wolf.out,
        game.wolf.trail_cells(),
        game.wolf.sign_cells(),
        game.wolf.hunger,
        game.wolf.takedowns,
        game.wolf.chases,
        game.wolf.choruses,
        game.wolf.rival_answers,
        game.wolf.outings,
        game.wolf.alarms,
        game.wolf.chorus_witnesses,
        game.wolf.marked,
        game.wolf.trail_runs,
        game.wolf.tours,
        game.wolf.rank(),
        game.wolf.hud_label(),
    );
    println!(
        "  lynx: state={} den=({},{}) lookout=({},{}) posts={} coverts={} home={} out={} circuit={} scrapes={} hunger={} cache={} patrols={} pounces={} kills={} cache_feeds={} raids={} outings={} alarms={} pounce_wit={} play_wit={} scrape_reads={} circuit_runs={} tours={} rank={} hud={:?}",
        game.lynx.state.tag(),
        game.lynx.den.x,
        game.lynx.den.y,
        game.lynx.lookout.x,
        game.lynx.lookout.y,
        game.lynx.posts.len(),
        game.lynx.coverts.len(),
        game.lynx.household.len(),
        game.lynx.out,
        game.lynx.circuit_cells(),
        game.lynx.scrape_cells(),
        game.lynx.hunger,
        game.lynx.cache_amount,
        game.lynx.patrols,
        game.lynx.pounces,
        game.lynx.kills,
        game.lynx.cache_feedings,
        game.lynx.cache_raids,
        game.lynx.outings,
        game.lynx.alarms,
        game.lynx.pounce_witnesses,
        game.lynx.play_witnesses,
        game.lynx.scrape_reads,
        game.lynx.circuit_runs,
        game.lynx.tours,
        game.lynx.rank(),
        game.lynx.hud_label(),
    );
    println!(
        "  bear: state={} den=({},{}) daybed=({},{}) trees={} grounds={} family={} out={} paths={} sign={} fat={} hunger={} patch={} rounds={} strikes={} catches={} fish={} bouts={} displaced={} yields={} emergences={} hibernations={} stirs={} wakes={} alarms={} emergence_wit={} fishing_wit={} play_wit={} sign_reads={} path_runs={} tours={} rank={} hud={:?}",
        game.bear.state.tag(),
        game.bear.den.x,
        game.bear.den.y,
        game.bear.daybed.x,
        game.bear.daybed.y,
        game.bear.rub_trees.len(),
        game.bear.grounds.len(),
        game.bear.family.len(),
        game.bear.out,
        game.bear.path_cells(),
        game.bear.sign_cells(),
        game.bear.fat,
        game.bear.hunger,
        game.bear.patch_amount,
        game.bear.rounds,
        game.bear.strikes,
        game.bear.catches,
        game.bear.fishing_catches,
        game.bear.feedings,
        game.bear.displacements,
        game.bear.pack_yields,
        game.bear.emergences,
        game.bear.hibernations,
        game.bear.stirs,
        game.bear.wake_alarms,
        game.bear.alarms,
        game.bear.emergence_witnesses,
        game.bear.fishing_witnesses,
        game.bear.play_witnesses,
        game.bear.sign_reads,
        game.bear.path_runs,
        game.bear.tours,
        game.bear.rank(),
        game.bear.hud_label(),
    );
    println!(
        "  squirrel: state={} drey=({},{}) perch=({},{}) trees={} family={} out={} routes={} dig={} caches={} stores={} forgotten={} stolen={} sprouted={} saplings={} gathered={} buried={} retrieved={} eaten={} barks={} alarms={} bury_wit={} retrieval_wit={} bark_wit={} sign_reads={} route_runs={} tours={} rank={} hud={:?}",
        game.squirrel.state.tag(),
        game.squirrel.drey.x,
        game.squirrel.drey.y,
        game.squirrel.perch.x,
        game.squirrel.perch.y,
        game.squirrel.trees.len(),
        game.squirrel.family.len(),
        game.squirrel.out,
        game.squirrel.route_cells(),
        game.squirrel.dig_cells(),
        game.squirrel.caches.len(),
        game.squirrel.stores(),
        game.squirrel
            .caches_in(snake_game::game::CacheState::Forgotten),
        game.squirrel.stolen,
        game.squirrel.sprouted,
        game.squirrel.sapling_cells(),
        game.squirrel.gathered,
        game.squirrel.buried,
        game.squirrel.retrieved,
        game.squirrel.eaten,
        game.squirrel.barks,
        game.squirrel.alarms,
        game.squirrel.bury_witnesses,
        game.squirrel.retrieval_witnesses,
        game.squirrel.bark_witnesses,
        game.squirrel.sign_reads,
        game.squirrel.route_runs,
        game.squirrel.tours,
        game.squirrel.rank(),
        game.squirrel.hud_label(),
    );
    println!(
        "  mole: state={} nest=({},{}) larder=({},{}) grounds={} family={} out={} tunnels={} runs={} heave={} hills={} flooded={} stores={} escaped={} drowned={} dug={} raised={} caught={} stored={} meals={} eaten={} dives={} alarms={} hill_wit={} haul_wit={} deep_wit={} sign_reads={} run_follows={} tours={} rank={} hud={:?}",
        game.mole.state.tag(),
        game.mole.nest.x,
        game.mole.nest.y,
        game.mole.larder.x,
        game.mole.larder.y,
        game.mole.grounds.len(),
        game.mole.family.len(),
        game.mole.out,
        game.mole.tunnel_cells(),
        game.mole.run_cells(),
        game.mole.heave_cells(),
        game.mole.hill_cells(),
        game.mole.flooded_cells(),
        game.mole.stores(),
        game.mole
            .worms_in(snake_game::game::WormState::Escaped),
        game.mole.drowned,
        game.mole.dug_cells,
        game.mole.hills_raised,
        game.mole.caught,
        game.mole.stored,
        game.mole.larder_meals,
        game.mole.eaten,
        game.mole.dives,
        game.mole.alarms,
        game.mole.hill_witnesses,
        game.mole.haul_witnesses,
        game.mole.deep_witnesses,
        game.mole.sign_reads,
        game.mole.run_follows,
        game.mole.tours,
        game.mole.rank(),
        game.mole.hud_label(),
    );
    println!(
        "  crane: state={} roost=({},{}) nest=({},{}) grounds={} flock={} present={} air={} fat={} vigilance={} altitude={} wind={} lanes={} feather={} echo={} arrivals={} departures={} dances={} feeds={} bugles={} circles={} rotations={} delays={} alarms={} skein_wit={} dance_wit={} sign_reads={} lane_follows={} tours={} rank={} hud={:?}",
        game.crane.state.tag(),
        game.crane.roost.x,
        game.crane.roost.y,
        game.crane.nest.x,
        game.crane.nest.y,
        game.crane.grounds.len(),
        game.crane.flock.len(),
        game.crane.present,
        game.crane.airborne,
        game.crane.fat,
        game.crane.vigilance,
        game.crane.altitude,
        game.crane.wind_along,
        game.crane.lane_cells(),
        game.crane.feather_cells(),
        game.crane.echo_cells(),
        game.crane.arrivals,
        game.crane.departures,
        game.crane.dances,
        game.crane.feeds,
        game.crane.bugles,
        game.crane.circles,
        game.crane.rotations,
        game.crane.delays,
        game.crane.alarms,
        game.crane.skein_witnesses,
        game.crane.dance_witnesses,
        game.crane.sign_reads,
        game.crane.lane_follows,
        game.crane.tours,
        game.crane.rank(),
        game.crane.hud_label(),
    );
    println!(
        "  weasel: state={} den=({},{}) grounds={} household={}R/{}M/{}K coat={} {}% snow={}% camo={} hunger={} larder={} hunts={} dives={} kills={} escapes={} dances={} marks={} caches={} meals={} shelters={} freezes={} alarms={} dive_wit={} dance_wit={} ermine_wit={} sign_reads={} run_follows={} tours={} rank={} hud={:?}",
        game.weasel.state.tag(),
        game.weasel.den.x,
        game.weasel.den.y,
        game.weasel.grounds.len(),
        game.weasel.household_counts().0,
        game.weasel.household_counts().1,
        game.weasel.household_counts().2,
        game.weasel.coat().name(),
        game.weasel.coat_white,
        game.weasel.snow_cover,
        game.weasel.camo,
        game.weasel.hunger,
        game.weasel.larder,
        game.weasel.hunts,
        game.weasel.dives,
        game.weasel.kills,
        game.weasel.escapes,
        game.weasel.dances,
        game.weasel.marks,
        game.weasel.caches,
        game.weasel.larder_meals,
        game.weasel.shelters,
        game.weasel.freezes,
        game.weasel.alarms,
        game.weasel.dive_witnesses,
        game.weasel.dance_witnesses,
        game.weasel.ermine_witnesses,
        game.weasel.sign_reads,
        game.weasel.run_follows,
        game.weasel.tours,
        game.weasel.rank(),
        game.weasel.hud_label(),
    );
    println!(
        "  boar: state={} nest=({},{}) thicket=({},{}) wallow=({},{}) grounds={} sounder={}S/{}Y/{}P/{}B following={} hunger={} mud_coat={} heat={} bouts={} rooted={} feeds={} wallows={} rubs={} rut={} stands={} charges={} shelters={} alarms={} piglet_wit={} wallow_wit={} charge_wit={} sign_reads={} trail_follows={} tours={} rank={} hud={:?}",
        game.boar.state.tag(),
        game.boar.nest.x,
        game.boar.nest.y,
        game.boar.thicket.x,
        game.boar.thicket.y,
        game.boar.wallow.x,
        game.boar.wallow.y,
        game.boar.grounds.len(),
        game.boar.sounder_counts().0,
        game.boar.sounder_counts().1,
        game.boar.sounder_counts().2,
        game.boar.sounder_counts().3,
        u8::from(game.boar.piglets_following),
        game.boar.hunger,
        game.boar.mud_coat,
        game.boar.heat,
        game.boar.root_bouts,
        game.boar.rooted_cells,
        game.boar.feeds,
        game.boar.wallows,
        game.boar.rubs,
        game.boar.rut_displays,
        game.boar.stands,
        game.boar.charges,
        game.boar.shelters,
        game.boar.alarms,
        game.boar.piglet_witnesses,
        game.boar.wallow_witnesses,
        game.boar.charge_witnesses,
        game.boar.sign_reads,
        game.boar.trail_follows,
        game.boar.tours,
        game.boar.rank(),
        game.boar.hud_label(),
    );
    println!(
        "  ant: state={} mound=({},{}) stations={} pop={} brood={} out={} laden={} trips={} harvests={} honeydew={} seed_store={} protein={} drops={} flights={} alarms={} shelters={} repairs={} column_wit={} aphid_wit={} nuptial_wit={} swarm_wit={} sign_reads={} trail_follows={} tours={} rank={} hud={:?}",
        game.ant.state.tag(),
        game.ant.mound.x,
        game.ant.mound.y,
        game.ant.stations.len(),
        game.ant.population,
        game.ant.brood,
        game.ant.present,
        game.ant.laden_count(),
        game.ant.trips,
        game.ant.harvests,
        game.ant.honeydew,
        game.ant.seed_store,
        game.ant.protein,
        game.ant.seed_drops,
        game.ant.nuptial_flights,
        game.ant.alarms,
        game.ant.shelters,
        game.ant.repairs,
        game.ant.column_witnesses,
        game.ant.aphid_witnesses,
        game.ant.nuptial_witnesses,
        game.ant.swarm_witnesses,
        game.ant.sign_reads,
        game.ant.trail_follows,
        game.ant.tours,
        game.ant.rank(),
        game.ant.hud_label(),
    );
    println!(
        "  heron: state={} nest=({},{}) stations={} chicks={} open={} stalks={} strikes={} catches={} fish={} frog={} misses={} feedings={} courtships={} dispersals={} alarms={} shelters={} ice={} strike_wit={} courtship_wit={} feeding_wit={} sign_reads={} lane_follows={} tours={} rank={} hud={:?}",
        game.heron.state.tag(),
        game.heron.nest.x,
        game.heron.nest.y,
        game.heron.stations.len(),
        game.heron.chicks,
        game.heron.open_stations,
        game.heron.stalks,
        game.heron.strikes,
        game.heron.catches,
        game.heron.fish_catches,
        game.heron.frog_catches,
        game.heron.misses,
        game.heron.feedings,
        game.heron.courtships,
        game.heron.dispersals,
        game.heron.alarms,
        game.heron.shelters,
        game.heron.ice_closures,
        game.heron.strike_witnesses,
        game.heron.courtship_witnesses,
        game.heron.feeding_witnesses,
        game.heron.sign_reads,
        game.heron.lane_follows,
        game.heron.tours,
        game.heron.rank(),
        game.heron.hud_label(),
    );
    println!(
        "  chronicle: beats={} merged={} pruned={} samples={} headline={:?} turning={:?} next={:?} pages={} front_lines={} front_max_width={} rank={}",
        game.chronicle.beats.len(),
        game.chronicle.beats_merged,
        game.chronicle.beats_pruned,
        game.chronicle.samples.len(),
        game.chronicle.headline,
        game.chronicle
            .turning_point()
            .map(|beat| format!("{}@{}t", beat.headline, beat.tick)),
        game.chronicle
            .next_objective
            .as_ref()
            .map(snake_game::game::ChronicleObjective::label),
        game.chronicle
            .page_count(&game.chronicle_detail_lines(), snake_game::game::PAGE_WIDTH),
        game.chronicle_page_lines().len(),
        game.chronicle_page_lines()
            .iter()
            .map(|line| snake_game::game::display_width(line))
            .max()
            .unwrap_or(0),
        game.chronicle.rank(),
    );
    println!(
        "  fx: live={} peak={} spawned={}",
        game.particles.len(),
        game.particles.peak,
        game.particles.spawned_total
    );
    println!(
        "  calm: mode={} offered={} hushed={} ({}%) audio={}/{} popup={}/{} particle={}/{} narration={}/{} peak_intensity={:.1} popup_peak={} critical={}/{} rank={} hud={:?}",
        game.calm.mode.name(),
        game.calm.offered_total(),
        game.calm.hushed_total(),
        game.calm.hushed_percent(),
        game.calm.audio.hushed(),
        game.calm.audio.offered,
        game.calm.popup.hushed(),
        game.calm.popup.offered,
        game.calm.particle.hushed(),
        game.calm.particle.offered,
        game.calm.narration.hushed(),
        game.calm.narration.offered,
        game.calm.peak_intensity,
        game.calm.popup_peak,
        game.calm.critical_offered - game.calm.critical_suppressed,
        game.calm.critical_offered,
        game.calm.rank(),
        game.calm.hud_label(),
    );
    println!(
        "  rivals: entered={} alive={} stolen={} bonus_stolen={} knockouts={} deaths={} bounties={} lead_changes={} hud={:?} standings={:?}",
        game.rivals.entered_total,
        game.rivals.alive_count(),
        game.rivals.food_stolen,
        game.rivals.bonus_stolen,
        game.rivals.knockouts,
        game.rivals.deaths,
        game.rivals.bounties_paid,
        game.rivals.lead_changes,
        game.rivals.hud_label(game.food_eaten_session),
        game.rivals
            .rivals
            .iter()
            .map(|r| format!(
                "{}:{}f/{}pts/len{}",
                r.personality.name(),
                r.food_eaten,
                r.score,
                r.body.len()
            ))
            .collect::<Vec<_>>(),
    );
    println!(
        "  a11y: narration_total={} narration_kept={} latest={:?}",
        game.announcer.total,
        game.announcer.len(),
        game.announcer.latest().map(|a| a.text.as_str()),
    );
    println!(
        "  ghost: tick={} recorded_frames={} splits={} best={:?} overtakes={} last_split={:?} hud={:?}",
        game.ghost.tick,
        game.ghost
            .last_run
            .as_ref()
            .map_or(game.ghost.frames.len(), |r| r.frames.len()),
        game.ghost.splits.len(),
        game.ghost.best.as_ref().map(|b| b.score),
        game.ghost.overtakes,
        game.ghost.last_split,
        game.ghost.hud_label(game.score, game.food_eaten_session),
    );
    game
}

/// Ghost-rival evidence: record a run, then race a second run
/// against it as the stored best and report the race.
fn ghost_race() {
    let mut first = play(GameMode::SinglePlayer, 1, 4000);
    let best = first
        .ghost
        .finish(first.score, first.food_eaten_session)
        .or_else(|| first.ghost.last_run.clone());
    println!(
        "ghost race: recorded best score={:?} food={:?} ticks={:?} frames={:?}",
        best.as_ref().map(|b| b.score),
        best.as_ref().map(|b| b.food),
        best.as_ref().map(|b| b.ticks),
        best.as_ref().map(|b| b.frames.len()),
    );
    let Some(best) = best else { return };
    // Second run, different seed, racing the recorded ghost.
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.mode = GameMode::SinglePlayer;
    game.set_run_seed(2);
    game.reset();
    game.ghost.begin(GameMode::SinglePlayer, 40, 20, Some(best));
    game.auto_pilot = true;
    game.used_bot_this_session = true;
    game.state = GameState::Playing;
    let mut split_events = 0u32;
    for _ in 1..=4000 {
        match game.state {
            GameState::Playing => game.update(),
            GameState::LevelUp => game.state = GameState::Playing,
            _ => break,
        }
        for event in game.drain_audio_events() {
            if matches!(event, snake_game::audio::AudioEvent::GhostSplit { .. }) {
                split_events += 1;
            }
        }
    }
    println!(
        "ghost race: challenger score={} food={} tick={} pace={:?} overtakes={} split_events={} last_split={:?} ghost_body_len={} hud={:?} summary={:?}",
        game.score,
        game.food_eaten_session,
        game.ghost.tick,
        game.ghost.pace(game.score, game.food_eaten_session),
        game.ghost.overtakes,
        split_events,
        game.ghost.last_split,
        game.ghost.ghost_body().len(),
        game.ghost.hud_label(game.score, game.food_eaten_session),
        game.ghost.summary_lines(game.score),
    );
}

/// Accessibility evidence: worst simulated critical-pair distance for
/// authored vs adapted palettes, per vision mode and theme.
fn accessibility_report() {
    use snake_game::accessibility::VisionMode;
    use snake_game::render::ThemePalette;
    for vision in VisionMode::ALL {
        for theme in [Theme::Classic, Theme::Retro, Theme::Neon, Theme::Matrix] {
            let authored = ThemePalette::for_theme(theme);
            let adapted = vision.adapt_palette(authored);
            println!(
                "a11y palette: vision={} theme={theme:?} critical_min authored={:.0} adapted={:.0}",
                vision.name(),
                vision.critical_min_distance(&authored),
                vision.critical_min_distance(&adapted),
            );
        }
    }
}

/// Expedition evidence: autopilot a full Campaign route — choose
/// nodes by reward/danger (Rest/Cache when hurt), take relics by
/// priority, and report the route actually taken.
fn expedition_playtest(max_ticks: u32) {
    use snake_game::game::{ExpeditionInput, ExpeditionNodeKind, ExpeditionRelic};
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.stats.expedition.start_new(42);
    game.open_expedition_map();
    println!("expedition map (seed 42):");
    for line in game.stats.expedition.map_lines() {
        println!("  {line}");
    }
    let mut total_ticks = 0u32;
    let mut route: Vec<String> = Vec::new();
    while game.stats.expedition.active && total_ticks < max_ticks {
        if !game.stats.expedition.pending_relics.is_empty() {
            let priority = [
                ExpeditionRelic::SecondWind,
                ExpeditionRelic::LongTable,
                ExpeditionRelic::EmberHeart,
                ExpeditionRelic::CoinCompass,
            ];
            let choice = priority
                .iter()
                .find_map(|want| {
                    game.stats
                        .expedition
                        .pending_relics
                        .iter()
                        .position(|relic| relic == want)
                })
                .unwrap_or(0);
            game.stats.expedition.relic_selection = choice;
            let relic = game.stats.expedition.pending_relics[choice];
            game.handle_expedition_input(ExpeditionInput::Activate);
            route.push(format!("relic:{}", relic.name()));
            continue;
        }
        let map = game.stats.expedition.map();
        let hurt = game.stats.expedition.carried_lives == 1;
        let chosen = game
            .stats
            .expedition
            .reachable_ids()
            .iter()
            .filter_map(|id| map.node(*id))
            .max_by_key(|node| {
                let mut value = i64::from(node.reward_coins) - i64::from(node.danger) * 12;
                if hurt && matches!(node.kind, ExpeditionNodeKind::Rest | ExpeditionNodeKind::Cache)
                {
                    value += 200;
                }
                if hurt && node.kind == ExpeditionNodeKind::Elite {
                    value -= 200;
                }
                if node.kind == ExpeditionNodeKind::Boss {
                    value += 1000;
                }
                value
            })
            .expect("reachable node")
            .clone();
        game.stats.expedition.selected = Some(chosen.id);
        if !game.start_selected_expedition_node() {
            break;
        }
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        let mut node_ticks = 0u32;
        let mut deaths = 0u32;
        let mut prev_died = false;
        while matches!(game.state, GameState::Playing | GameState::LevelUp)
            && node_ticks < 3000
            && total_ticks < max_ticks
        {
            match game.state {
                GameState::Playing => game.update(),
                GameState::LevelUp => game.state = GameState::Playing,
                _ => break,
            }
            node_ticks += 1;
            total_ticks += 1;
            if game.just_died && !prev_died {
                deaths += 1;
            }
            prev_died = game.just_died;
            let _ = game.drain_audio_events();
        }
        route.push(format!(
            "{}:{} ticks={} food={}/{} score={} lives={} len={} deaths={} rivals={} contracts_done={} state={:?}",
            chosen.kind.name(),
            chosen.name,
            node_ticks,
            game.food_eaten_session,
            chosen.food_goal,
            game.score,
            game.lives,
            game.snake.body.len(),
            deaths,
            game.rivals.rivals.len(),
            game.contracts.completed,
            game.state,
        ));
        if !matches!(game.state, GameState::ExpeditionMap) {
            break;
        }
    }
    println!("expedition route: {}", route.join(" -> "));
    println!(
        "expedition: active={} act={} cleared={} failed={} best_depth={} coins_earned={} total_ticks={} relics={:?} outcome={:?}",
        game.stats.expedition.active,
        game.stats.expedition.act,
        game.stats.expedition.expeditions_completed,
        game.stats.expedition.expeditions_failed,
        game.stats.expedition.best_depth,
        game.stats.expedition.total_coins_earned,
        total_ticks,
        game.stats
            .expedition
            .relics
            .iter()
            .map(|relic| relic.name())
            .collect::<Vec<_>>(),
        game.stats.expedition.last_outcome,
    );
}

/// Replay Theater evidence: record a full autopilot run, then
/// prove the film plays back, jumps between highlights, and
/// round-trips through its share code.
fn replay_playtest() {
    use snake_game::game::{ReplayInput, decode_share_code};
    let mut game = play(GameMode::SinglePlayer, 7, 6000);
    if game.replay.last.is_none() {
        // Tick-capped run: finish the film as run-end would.
        game.replay
            .finish(game.score, game.food_eaten_session, "tick cap", true);
    }
    let Some(recording) = game.replay.last.clone() else {
        println!("replay: no film recorded");
        return;
    };
    let code = game.replay.share_code().unwrap_or_default();
    let round_trip = decode_share_code(&code).is_ok_and(|decoded| decoded == recording);
    game.open_replay_theater(GameState::GameOver);
    let mut jumps = Vec::new();
    for _ in 0..4 {
        let before = game.replay.cursor_index();
        game.handle_replay_input(ReplayInput::NextHighlight);
        if game.replay.cursor_index() == before {
            break;
        }
        jumps.push(game.replay.cursor_index() + 1);
    }
    for _ in 0..30 {
        game.tick_replay();
    }
    println!(
        "replay: frames={} ticks={} score={} food={} highlights={} {:?} wall_snapshots={} share_code_chars={} round_trip={} highlight_jumps={:?} cursor_after_30_ticks={} timeline={}",
        recording.frames.len(),
        recording.ticks,
        recording.score,
        recording.food,
        recording.highlights.len(),
        recording
            .highlights
            .iter()
            .map(|h| format!("{:?}@{}", h.kind, h.tick))
            .collect::<Vec<_>>(),
        recording.wall_snapshots.len(),
        code.len(),
        round_trip,
        jumps,
        game.replay.cursor_index(),
        recording.timeline(game.replay.cursor_index(), 64),
    );
    if let Some(last) = recording.highlights.last() {
        let index = (last.tick as usize).saturating_sub(1);
        println!("replay final highlight board (tick {}):", last.tick);
        for line in recording.board_lines(index) {
            println!("  {line}");
        }
    }
}

/// Seeded-run evidence: the same seed played twice must produce
/// the identical run (fingerprint/score/food), and a different
/// seed must not. Before the seed engine this diverged wildly.
fn determinism_report() {
    let a = play(GameMode::SinglePlayer, 1, 1500);
    let b = play(GameMode::SinglePlayer, 1, 1500);
    let c = play(GameMode::SinglePlayer, 2, 1500);
    println!(
        "determinism: seed1 a fingerprint={} score={} food={} | b fingerprint={} score={} food={} identical={} | seed2 fingerprint={} differs={} code={}",
        a.fingerprint.short(),
        a.score,
        a.food_eaten_session,
        b.fingerprint.short(),
        b.score,
        b.food_eaten_session,
        a.fingerprint == b.fingerprint && a.score == b.score,
        c.fingerprint.short(),
        a.fingerprint != c.fingerprint,
        a.seed_code().encode(),
    );
}

/// Academy evidence: autopilot every lesson in teaching order on
/// its locked seed, exactly as a new player would meet them —
/// buffered turns tapped by hand, the banked offer opened with the
/// same call `V` makes — and report clears, ticks, and stars.
fn academy_playtest() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    for lesson in Lesson::ALL {
        game.start_lesson(lesson);
        game.auto_pilot = true;
        game.used_bot_this_session = true;
        let mut ticks = 0u32;
        while game.academy.is_active() && ticks < 6_000 {
            ticks += 1;
            match game.state {
                GameState::Playing => {
                    if lesson == Lesson::TurnQueue && ticks % 40 == 0 {
                        // Tap two turns inside one tick, as taught.
                        let current = game.snake.direction;
                        let first = match current {
                            Direction::Up | Direction::Down => Direction::Left,
                            Direction::Left | Direction::Right => Direction::Up,
                        };
                        let second = match first {
                            Direction::Left => Direction::Down,
                            _ => Direction::Right,
                        };
                        game.handle_input(first, 1);
                        game.handle_input(second, 1);
                    }
                    if lesson == Lesson::BankedOffers && !game.pending_interrupts.is_empty() {
                        game.open_next_interrupt();
                        continue;
                    }
                    game.update();
                }
                // Offer/level-up screens: look, then come back.
                GameState::MerchantShop | GameState::LevelUp => {
                    game.state = GameState::Playing;
                }
                _ => break,
            }
        }
        println!(
            "academy lesson {}/{} {} cleared={} ticks={} progress={}/{} stars={} result={:?}",
            lesson.index() + 1,
            Lesson::ALL.len(),
            lesson.def().title,
            game.stats.academy.cleared(lesson),
            ticks,
            game.academy.progress,
            lesson.def().target,
            game.stats.academy.stars_for(lesson),
            game.academy.last_result,
        );
    }
    println!(
        "academy: cleared={}/{} stars={}/{} graduated={} coins={}",
        game.stats.academy.cleared_count(),
        Lesson::ALL.len(),
        game.stats.academy.total_stars(),
        Lesson::ALL.len() * 3,
        game.stats.academy.graduated,
        game.stats.coins,
    );
}

/// Framebuffer Engine evidence: present 300 real autopilot
/// frames through the diff presenter at 80x24 and report what
/// the terminal actually receives versus the legacy flood,
/// plus the replay-equivalence check on the emitted stream.
fn framebuffer_report() {
    use snake_game::render::{FrameBuffer, Presenter};
    let mut game = Game::new(40, 20, false, 'o', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.auto_pilot = true;
    game.state = GameState::Playing;
    let mut presenter = Presenter::new();
    let mut stream = Vec::new();
    let mut last_raw = Vec::new();
    let mut worst_emitted = 0usize;
    for tick in 0..300 {
        if tick > 0 {
            game.update();
        }
        last_raw.clear();
        snake_game::ui::draw(&game, &mut last_raw).expect("draw");
        let outcome = presenter
            .present(&last_raw, 80, 24, &mut stream)
            .expect("present");
        worst_emitted = worst_emitted.max(outcome.emitted);
        if game.state != GameState::Playing {
            break;
        }
    }
    let replayed = FrameBuffer::parse(&stream, 80, 24).expect("replay parse");
    let direct = FrameBuffer::parse(&last_raw, 80, 24).expect("direct parse");
    let stats = presenter.stats;
    println!(
        "framebuffer: frames={} raw={} emitted={} saved={}% avg_raw={} avg_emitted={} worst_emitted={} changed_cells={} identical={} full={} fallbacks={} rank={} replay_within_tolerance={}",
        stats.frames,
        stats.raw_bytes,
        stats.emitted_bytes,
        stats.saved_percent(),
        stats.raw_bytes / stats.frames.max(1),
        stats.emitted_bytes / stats.frames.max(1),
        worst_emitted,
        stats.changed_cells,
        stats.identical_frames,
        stats.full_redraws,
        stats.fallbacks,
        stats.rank(),
        (0..24).all(|y| (0..80).all(|x| match (replayed.cell(x, y), direct.cell(x, y)) { (Some(a), Some(b)) => a.visually_equal(b, presenter.tolerance()), _ => false })),
    );
}

/// Scripted-input playtest (Input Engine): a human hand at high
/// tick rates — fast triple-turns and bursts inside single
/// ticks, reversals, then real ticks to apply the queue. Before
/// the engine, a burst of 6 legal presses accepted 2 and ate 4
/// silently; now every press is accounted and previewed.
fn input_playtest() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    // Burst of 6 legal alternating presses inside one tick.
    for dir in [
        Direction::Left,
        Direction::Down,
        Direction::Right,
        Direction::Up,
        Direction::Left,
        Direction::Down,
    ] {
        game.handle_input(dir, 1);
    }
    let preview = snake_game::game::InputEngine::preview(
        game.snake.head(),
        game.snake.direction,
        &game.snake.direction_queue,
        game.width,
        game.height,
        game.wrap_mode,
    );
    println!(
        "input burst: pressed={} accepted={} rejected_full={} queue={:?} preview_cells={} hud={:?}",
        game.input.pressed,
        game.input.accepted,
        game.input.rejected_full,
        game.snake.direction_queue,
        preview.len(),
        game.input
            .hud_label(&game.snake.direction_queue, game.sim_tick),
    );
    // Let real ticks apply the queue; measure press->applied wait.
    for _ in 0..8 {
        game.update();
        if game.state != GameState::Playing {
            break;
        }
    }
    println!(
        "input applied: applied={} expired={} latency_avg={:.1}t latency_max={}t rank={} summary={:?}",
        game.input.applied,
        game.input.expired,
        game.input.mean_latency(),
        game.input.latency_max,
        game.input.rank(),
        game.input.summary_lines(),
    );
}

/// Scripted-shadow playtest (Shadow Engine): stage a wall at
/// dusk, prove the dark side exists and pays, then lurk until
/// Umbral. Before the engine every cell was equally lit forever.
fn shadow_playtest() {
    let mut game = Game::new(40, 20, false, 'x', Theme::Classic, Difficulty::Normal);
    game.set_run_seed(1);
    game.reset();
    game.state = GameState::Playing;
    // A wall column for the low sun to throw a long shadow from.
    for y in 4..16 {
        game.arena.walls.insert(snake_game::snake::Point { x: 24, y });
    }
    // Jump to late afternoon: sun in the west, shadows east.
    game.shadow.cycle_tick = 1250;
    game.update();
    let sun = game.shadow.sun();
    // Find the darkest cell and eat there.
    let (mut darkest, mut darkest_sun) = (game.snake.head(), 255u8);
    for y in 0..game.height {
        for x in 0..game.width {
            let level = game.shadow.sun_at_cell(x, y);
            if level < darkest_sun {
                darkest_sun = level;
                darkest = snake_game::snake::Point { x, y };
            }
        }
    }
    println!(
        "shadow staged: phase={} toward={:?} shadow_len={} strength={} coverage={}% deep_cells={} darkest={:?} sun={} hud={:?}",
        sun.phase.name(),
        sun.toward,
        sun.shadow_length,
        sun.strength,
        game.shadow.coverage_percent(),
        game.shadow.deep_cells,
        darkest,
        darkest_sun,
        game.shadow.hud_label(),
    );
    let feast = game.shadow.note_eat(darkest);
    println!("shadow feast at darkest cell: {feast:?}");
    // Lurk: park the head in deep shade by ticking the engine
    // directly until the meter fills.
    let occluders: std::collections::HashSet<_> = game.arena.walls.clone();
    let mut ticks = 0;
    let mut lurk = darkest;
    while !game.shadow.umbral() && ticks < 400 {
        // Follow the shadow as the sun moves, as a player would.
        if ticks % 20 == 0 {
            let mut best_sun = 255u8;
            for y in 0..game.height {
                for x in 0..game.width {
                    let level = game.shadow.sun_at_cell(x, y);
                    if level < best_sun {
                        best_sun = level;
                        lurk = snake_game::snake::Point { x, y };
                    }
                }
            }
        }
        game.shadow.tick(game.width, game.height, &occluders, lurk);
        ticks += 1;
    }
    let darkest = lurk;
    println!(
        "shadow lurk: ticks_to_umbral={} meter={} umbral_left={} entries={} phase={} hud={:?}",
        ticks,
        game.shadow.shade_meter,
        game.shadow.umbral_ticks,
        game.shadow.umbral_entries,
        game.shadow.sun().phase.name(),
        game.shadow.hud_label(),
    );
    let umbral_feast = game.shadow.note_eat(darkest);
    println!("shadow feast in umbral: {umbral_feast:?} rank={}", game.shadow.rank());
}

/// Scripted-conductor playtest (Conductor Engine): stage the
/// drama the old length/combo/lives formula could not hear —
/// a short snake about to die, a full-band climax, the release
/// after it, and a night — and print what the band does.
/// Before the engine, mean intensity while Doomed was *lower*
/// than while Calm and the hats layer never played in 3 runs.
fn conductor_playtest() {
    use snake_game::audio::{Layers, MusicSequencer};
    use snake_game::game::{
        ConductorEngine, ConductorSignals, Front, MomentumTier, SunPhase,
    };
    let sequencer = MusicSequencer::new(Theme::Classic, 0x5EED);
    let mut engine = ConductorEngine::default();
    let calm = ConductorSignals::default();
    let doomed = ConductorSignals {
        danger_severity: 4,
        danger_score: 1.0,
        lives: 1,
        ..calm
    };
    let dramatic = ConductorSignals {
        snake_len: 60,
        combo: 18,
        lives: 1,
        danger_severity: 2,
        danger_score: 0.5,
        momentum_tier: MomentumTier::Overdrive,
        sprinting: true,
        umbral: true,
        front: Front::Storm,
        hunt_chase: true,
        boss_present: true,
        arena_phase: 6,
        ..calm
    };
    let night = ConductorSignals {
        sun_phase: SunPhase::Night,
        head_sun: 25,
        ..calm
    };
    for (label, signals, ticks) in [
        ("calm opening", calm, 120),
        ("doomed, short snake", doomed, 60),
        ("survived -> release", calm, 130),
        ("full drama", dramatic, 300),
        ("night falls", night, 400),
    ] {
        for _ in 0..ticks {
            engine.tick(&signals);
        }
        let arrangement = engine.arrangement();
        let notes = sequencer.bar_notes_arranged(0, &arrangement);
        println!(
            "conductor staged {label}: section={} int={:.2} tension={:.2} bright={:.2} cause={} layers={} notes/bar={} hud={:?}",
            engine.section.name(),
            engine.intensity,
            engine.tension,
            engine.brightness,
            engine.cause.name(),
            Layers::for_arrangement(&arrangement).names(),
            notes.len(),
            engine.hud_label(),
        );
    }
    println!(
        "conductor staged summary: transitions={} climax={} dread={} releases={} visited={} peak={:.2} form={:?} summary={:?}",
        engine.transitions,
        engine.climax_entries,
        engine.dread_entries,
        engine.releases,
        engine.sections_visited(),
        engine.peak_intensity(),
        engine.section_ticks_total,
        engine.summary_lines(),
    );
}

fn serpent_playtest() {
    use std::collections::VecDeque;
    use snake_game::game::{MomentumTier, Posture, SerpentEngine, SerpentSignals};
    use snake_game::snake::{Direction, Point};
    // A staged S-curve body: before the Serpent Engine this
    // rendered as one repeated skin glyph plus a chevron head.
    let snake: VecDeque<Point> = [
        (14, 5), (13, 5), (12, 5), (11, 5), (11, 6), (11, 7), (12, 7), (13, 7),
        (14, 7), (15, 7), (15, 8), (15, 9), (14, 9), (13, 9), (12, 9),
    ]
    .iter()
    .map(|&(x, y)| Point { x, y })
    .collect();
    let mut engine = SerpentEngine::default();
    let calm = SerpentSignals::default();
    let stages: [(&str, SerpentSignals, bool, u32); 7] = [
        ("basking noon", SerpentSignals { head_sun: 240, ..calm }, false, 60),
        ("meal lands", calm, true, 12),
        ("sprint", SerpentSignals { sprinting: true, tier: MomentumTier::Overdrive, ..calm }, false, 60),
        ("cornered", SerpentSignals { danger_severity: 4, danger_score: 1.0, ..calm }, false, 80),
        ("escaped, exhausted", SerpentSignals { exhausted: true, ..calm }, false, 60),
        ("umbral", SerpentSignals { umbral: true, head_sun: 20, ..calm }, false, 60),
        ("cruise home", calm, false, 60),
    ];
    for (label, signals, ate, ticks) in stages {
        for tick in 0..ticks {
            engine.tick(&signals, ate && tick == 0);
        }
        let body: String = (1..snake.len())
            .map(|i| engine.body_glyph(&snake, i))
            .collect();
        println!(
            "serpent staged {label}: posture={} head={} tongue_out={} rattling={} flicks={} body={body}",
            engine.posture.name(),
            engine.posture.head_glyph(Direction::Right),
            engine.tongue_out(),
            engine.rattling,
            engine.flicks,
        );
        let _ = Posture::Cruise;
    }
    println!(
        "serpent staged summary: transitions={} alert={} flicks={} rattle_entries={} rattle_ticks={} form={:?} summary={:?}",
        engine.transitions,
        engine.alert_entries,
        engine.flicks,
        engine.rattle_entries,
        engine.rattle_ticks,
        engine.ticks_total,
        engine.summary_lines(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged chronicle scenario, printed in full")]
fn chronicle_playtest() {
    use snake_game::game::{ChronicleEngine, ChronicleSignals, PAGE_WIDTH};
    // Staged seed-1-shaped run: before the Chronicle Engine this
    // ended as ~35 summary lines starting mid-board and running
    // past the bottom of the 40x20 board, several wider than it.
    let mut engine = ChronicleEngine::default();
    let base = ChronicleSignals {
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    };
    let stages = [
        ChronicleSignals { tick: 0, ..base },
        ChronicleSignals {
            tick: 90,
            score: 320,
            food: 4,
            best_chain: 7,
            length: 9,
            ..base
        },
        ChronicleSignals {
            tick: 240,
            score: 980,
            food: 8,
            best_chain: 13,
            length: 13,
            danger_severity: 4,
            grazes: 6,
            graze_streak: 6,
            golden: 3,
            enclosures: 12,
            territory_peak_permille: 640,
            ..base
        },
        ChronicleSignals {
            tick: 330,
            score: 1_150,
            food: 9,
            best_chain: 13,
            length: 8,
            deaths: 1,
            lives: 2,
            hearts: 1,
            ..base
        },
        ChronicleSignals {
            tick: 520,
            score: 1_540,
            food: 11,
            best_chain: 15,
            length: 11,
            deaths: 2,
            lives: 1,
            contracts_done: 3,
            trailblazers: 9,
            hunt_caught: 2,
            shadow_feasts: 4,
            umbral_entries: 1,
            climaxes: 2,
            rattles: 3,
            ..base
        },
    ];
    for stage in stages {
        engine.observe(&stage);
    }
    let finale = ChronicleSignals {
        tick: 679,
        score: 1_720,
        food: 12,
        best_chain: 15,
        longest_gap: 230,
        length: 11,
        deaths: 3,
        lives: 0,
        contracts_done: 3,
        golden: 4,
        hearts: 1,
        trailblazers: 11,
        enclosures: 29,
        territory_peak_permille: 740,
        hunt_caught: 2,
        shadow_feasts: 5,
        umbral_entries: 1,
        climaxes: 2,
        rattles: 3,
        ..base
    };
    engine.finalize(&finale, "You Died!", 'D');
    let details = vec!["subsystem summary line that used to run past the board".to_string(); 35];
    println!(
        "chronicle staged: beats={} merged={} samples={} headline={:?} turning={:?} next={:?} pages={} (old wall: {} lines from mid-board)",
        engine.beats.len(),
        engine.beats_merged,
        engine.samples.len(),
        engine.headline,
        engine
            .turning_point()
            .map(|beat| format!("{}@{}t", beat.headline, beat.tick)),
        engine
            .next_objective
            .as_ref()
            .map(snake_game::game::ChronicleObjective::label),
        engine.page_count(&details, PAGE_WIDTH),
        details.len(),
    );
    for line in engine.page_lines(&details, PAGE_WIDTH) {
        println!("chronicle front | {line}");
    }
    // The objective is carried into the next run and completes live.
    engine.reset_for_run();
    let started = engine.observe(&ChronicleSignals {
        tick: 0,
        length: 5,
        lives: 3,
        ..ChronicleSignals::default()
    });
    let fed = engine.observe(&ChronicleSignals {
        tick: 300,
        food: 17,
        length: 12,
        lives: 3,
        ..ChronicleSignals::default()
    });
    println!(
        "chronicle objective: started_events={} completed={} done_events={}",
        started.len(),
        engine.objective_completed,
        fed.len(),
    );
}


fn scent_playtest() {
    use std::collections::HashSet;
    use snake_game::game::{
        HuntEngine, Prey, PreySpecies, ScentChannel, ScentEngine, ScentSource,
    };
    use snake_game::snake::{Direction, Point};
    // Staged board: food east, prey north-east, poison south, a
    // wall with a gap between the snake and dinner, Gale blowing
    // east. Before the Scent Engine the tongue flicked at nothing
    // and prey sensed by radius alone.
    let mut engine = ScentEngine::default();
    let blocked: HashSet<Point> = (2..18)
        .filter(|y| *y != 10)
        .map(|y| Point { x: 24, y })
        .collect();
    let sources = [
        ScentSource {
            point: Point { x: 34, y: 10 },
            channel: ScentChannel::Food,
            amount: 230,
        },
        ScentSource {
            point: Point { x: 36, y: 3 },
            channel: ScentChannel::Prey,
            amount: 205,
        },
        ScentSource {
            point: Point { x: 10, y: 17 },
            channel: ScentChannel::Danger,
            amount: 230,
        },
        ScentSource {
            point: Point { x: 8, y: 4 },
            channel: ScentChannel::Rival,
            amount: 150,
        },
    ];
    for _ in 0..200 {
        engine.tick(
            40,
            20,
            &blocked,
            &sources,
            Point { x: 14, y: 10 },
            Some((Direction::Right, 2)),
            978,
            false,
        );
    }
    let west = engine.sample_at(Point { x: 22, y: 10 });
    println!(
        "scent staged west of wall: sample={} dir={:?} str={} grad={} coverage={}% peak={} hud={:?}",
        west.channel.name(),
        west.direction,
        west.strength,
        west.gradient,
        engine.coverage_percent(),
        engine.peak_strength,
        engine.hud_label(),
    );
    // Walk the gradient through the gap to the food.
    for x in 25..=34 {
        engine.tick(
            40,
            20,
            &blocked,
            &sources,
            Point { x, y: 10 },
            Some((Direction::Right, 2)),
            978,
            x % 6 == 0,
        );
    }
    let bonus = engine.note_arrival(ScentChannel::Food);
    println!(
        "scent staged tracked: followed={} against={} best={} sniffs={} bonus={:?} summary={:?}",
        engine.followed_steps,
        engine.against_steps,
        engine.best_track,
        engine.sniffs,
        bonus,
        engine.summary_lines(),
    );
    // Prey smell the predator beyond sight radius.
    let mut hunt = HuntEngine::default();
    hunt.prey = vec![Prey::new(Point { x: 22, y: 10 }, PreySpecies::Mouse)];
    hunt.seeded = true;
    hunt.tick_with_scent(
        40,
        20,
        &HashSet::new(),
        &[Point { x: 10, y: 10 }],
        Point { x: 10, y: 10 },
        Some(&|_| 200),
    );
    println!(
        "scent staged prey: mood={} at distance 12 (beyond sense radius) on smell alone",
        hunt.prey[0].mood().name(),
    );
}

fn terrain_playtest() {
    use snake_game::game::TerrainEngine;
    use snake_game::snake::Point;
    // Staged landscape from seed 42: report the relief, then walk
    // the head from the highest summit down the steepest descent
    // and eat at the bottom. Before the Terrain Engine every cell
    // cost the same and this walk was meaningless.
    let mut engine = TerrainEngine::default();
    engine.reset(42, 40, 20);
    let (lo, hi) = engine.relief();
    // ASCII heightmap so the landscape itself is evidence.
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let level = engine.level_at(Point { x, y });
                char::from_digit(u32::from(level), 10).unwrap_or('?')
            })
            .collect();
        println!("terrain map | {row}");
    }
    println!(
        "terrain staged: relief={lo}..{hi} mean={:.2} summits={} hud={:?}",
        engine.mean_level(),
        engine.summit_count(),
        engine.hud_label(),
    );
    // Greedy descent from the highest cell.
    let mut head = Point { x: 20, y: 10 };
    let mut best = 0u8;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let level = engine.level_at(Point { x, y });
            if level > best {
                best = level;
                head = Point { x, y };
            }
        }
    }
    let start = head;
    let mut events = engine.on_head(head, false);
    let mut visited = std::collections::HashSet::new();
    visited.insert(head);
    for _ in 0..40 {
        let here = engine.level_at(head);
        let next = [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .map(|(dx, dy)| Point {
                x: u16::try_from(i32::from(head.x) + dx).unwrap_or(head.x),
                y: u16::try_from(i32::from(head.y) + dy).unwrap_or(head.y),
            })
            .filter(|p| !visited.contains(p))
            .min_by_key(|p| engine.level_at(*p));
        match next {
            // Descend, or traverse a flat toward lower ground:
            // flat steps keep the gravity streak alive.
            Some(next) if engine.level_at(next) <= here => {
                head = next;
                visited.insert(head);
                events = engine.on_head(head, false);
                if engine.level_at(head) <= 1 {
                    break;
                }
            },
            _ => break,
        }
    }
    let eat_events = engine.on_head(head, true);
    println!(
        "terrain staged descent: from {:?} lvl {} to {:?} lvl {} drop_streak={} best_drop={} summit_events={:?} eat_events={:?} summary={:?}",
        start,
        best,
        head,
        engine.level_at(head),
        engine.descent_streak,
        engine.best_descent,
        events,
        eat_events,
        engine.summary_lines(),
    );
}

fn water_playtest() {
    use snake_game::game::{TerrainEngine, WaterEngine, Weather};
    use snake_game::snake::Point;
    // Staged drainage from seed 42's landscape: print the river
    // map, then ride the longest downstream run and eat at the
    // end. Before the Water Engine this landscape was dry and
    // the ride did not exist.
    let mut terrain = TerrainEngine::default();
    terrain.reset(42, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(42, 40, 20, &terrain.levels);
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let point = Point { x, y };
                if water.is_spring(point) {
                    'S'
                } else {
                    let depth = water.depth_at(point);
                    if depth > 0 {
                        WaterEngine::glyph(
                            depth,
                            water.flow_at(point),
                        )
                    } else {
                        char::from_digit(
                            u32::from(terrain.level_at(point)),
                            10,
                        )
                        .unwrap_or('?')
                    }
                }
            })
            .collect();
        println!("water map | {row}");
    }
    println!(
        "water staged: coverage={}% wet={} deepest={} springs={} hud={:?}",
        water.coverage_percent(),
        water.wet_cells(),
        water.deepest(),
        water.springs.len(),
        water.hud_label(),
    );
    // Ride downstream from the highest spring, following flow.
    let start = water
        .springs
        .iter()
        .max_by_key(|spring| terrain.level_at(**spring))
        .copied()
        .unwrap_or(Point { x: 20, y: 10 });
    let mut head = start;
    let mut events = water.on_head(head, false, Weather::Clear);
    for _ in 0..60 {
        let Some(flow) = water.flow_at(head) else {
            break;
        };
        let next = match flow {
            snake_game::snake::Direction::Up => Point {
                x: head.x,
                y: head.y.saturating_sub(1),
            },
            snake_game::snake::Direction::Right => Point {
                x: head.x + 1,
                y: head.y,
            },
            snake_game::snake::Direction::Down => Point {
                x: head.x,
                y: head.y + 1,
            },
            snake_game::snake::Direction::Left => Point {
                x: head.x.saturating_sub(1),
                y: head.y,
            },
        };
        if next.x == 0 || next.y == 0 || next.x >= 39 || next.y >= 19 {
            break;
        }
        head = next;
        events = water.on_head(head, false, Weather::Clear);
    }
    let eat_events = water.on_head(head, true, Weather::Clear);
    println!(
        "water staged ride: from {:?} to {:?} depth={} with={} best_surge={} springs_claimed={} ride_events={:?} eat_events={:?} summary={:?}",
        start,
        head,
        water.head_depth,
        water.with_steps,
        water.best_surge,
        water.springs_claimed,
        events,
        eat_events,
        water.summary_lines(),
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "one staged scenario: map, ambush, rustle, planting"
)]
fn flora_playtest() {
    use snake_game::game::{
        FloraEngine, TerrainEngine, WaterEngine, Weather,
    };
    use snake_game::snake::Point;
    // Staged meadow from seed 42's landscape and drainage:
    // print the vegetation map, then stage the three verbs —
    // a hidden approach paying the ambush, a sprint rustling
    // the cover away, and a trampled trail with seeds planted
    // along it. Before the Flora Engine this board was bare.
    let mut terrain = TerrainEngine::default();
    terrain.reset(42, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(42, 40, 20, &terrain.levels);
    let mut flora = FloraEngine::default();
    flora.reset(42, 40, 20, &terrain.levels, &water.depth);
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let point = Point { x, y };
                let density = flora.density_at(point);
                if density > 0 {
                    flora.kind_at(point).glyph(density, false)
                } else if water.depth_at(point) > 0 {
                    '~'
                } else {
                    char::from_digit(
                        u32::from(terrain.level_at(point)),
                        10,
                    )
                    .unwrap_or('?')
                }
            })
            .collect();
        println!("flora map | {row}");
    }
    println!(
        "flora staged: coverage={}% cover={}% vegetated={} cover_cells={} densest={:?} hud={:?}",
        flora.coverage_percent(),
        flora.cover_percent(),
        flora.vegetated_cells(),
        flora.cover_cells(),
        flora.densest_cell(),
        flora.hud_label(),
    );
    // Stage a thicket row and walk it slowly, then eat.
    let mut staged = FloraEngine::default();
    staged.reset(7, 40, 20, &terrain.levels, &water.depth);
    staged.density.fill(0);
    staged.flat.fill(0);
    staged.moisture.fill(6);
    for x in 5..25usize {
        let idx = 10 * 40 + x;
        staged.density[idx] = 8;
        staged.capacity[idx] = 9;
        staged.kind[idx] = 3; // brush
    }
    let mut events = Vec::new();
    for x in 5..17u16 {
        events = staged.on_head(
            Point { x, y: 10 },
            false,
            false,
            Weather::Clear,
        );
    }
    let ambush_events = staged.on_head(
        Point { x: 17, y: 10 },
        true,
        false,
        Weather::Clear,
    );
    println!(
        "flora staged ambush: concealed={} best_conceal={} ambushes={} ambush_pts={} seeds_carried={} tramples={} trail_flat={} walk_events={:?} eat_events={:?}",
        staged.concealed,
        staged.best_conceal,
        staged.ambushes,
        staged.ambush_points,
        staged.seeds_carried,
        staged.tramples,
        staged.is_flattened(Point { x: 10, y: 10 }),
        events,
        ambush_events,
    );
    // Sprint back through the thicket: rustle, no hiding.
    let mut rustle_events = Vec::new();
    for x in (8..17u16).rev() {
        rustle_events = staged.on_head(
            Point { x, y: 10 },
            false,
            true,
            Weather::Clear,
        );
    }
    println!(
        "flora staged rustle: rustles={} rustle_steps={} concealed={} streak={} events={:?}",
        staged.rustles,
        staged.rustle_steps,
        staged.concealed,
        staged.conceal_streak,
        rustle_events,
    );
    // Leave the thicket carrying seeds; sparse damp ground
    // along the path takes them.
    staged.seeds_carried = 6;
    let mut plant_events = Vec::new();
    for x in 25..38u16 {
        plant_events = staged.on_head(
            Point { x, y: 10 },
            false,
            false,
            Weather::Rain,
        );
    }
    println!(
        "flora staged planting: planted={} seeds_left={} grown={} summary={:?} last_events={:?}",
        staged.seeds_planted,
        staged.seeds_carried,
        staged.grown,
        staged.summary_lines(),
        plant_events,
    );
}





#[expect(clippy::too_many_arguments, reason = "landscape snapshots")]
fn pollen_fields<'a>(
    density: &'a [u8],
    kind: &'a [u8],
    moisture: &'a [u8],
    depth: &'a [u8],
    flame: &'a [u8],
    smoke: &'a [u8],
    wind_vx: &'a [i8],
    wind_vy: &'a [i8],
) -> snake_game::game::PollenFields<'a> {
    snake_game::game::PollenFields {
        density,
        kind,
        moisture,
        depth,
        flame,
        smoke,
        wind_vx,
        wind_vy,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "staged colony: bloom, bees, honey, swarm, rain"
)]

#[expect(
    clippy::too_many_lines,
    reason = "staged flock: forage, alarm, chorus, owl, murmuration, rain"
)]
fn tide_playtest() {
    use snake_game::game::{Front, TideEngine, TideFields};
    use snake_game::snake::Point;
    // Staged shore: a river down x=5, shallows beside
    // it, ground rising away. Spring high water
    // floods the low bank, the ebb lays its wrack
    // line, low water exposes the flat and leaves
    // gifts, and the returning flood takes the rest.
    // Before the Tide Engine the moon was scenery.
    let mut depth = vec![0u8; 40 * 20];
    let mut ground = vec![0u8; 40 * 20];
    let mut moisture = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            let idx = y * 40 + x;
            let dist = x.abs_diff(5);
            depth[idx] = match x {
                5 => 3,
                6 | 7 => 1,
                _ => 0,
            };
            ground[idx] = u8::try_from(dist.min(9)).unwrap_or(9);
            moisture[idx] = if dist <= 3 { 8 } else { 2 };
        }
    }
    let density = vec![3u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = TideFields {
        depth: &depth,
        ground: &ground,
        moisture: &moisture,
        density: &density,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut tide = TideEngine::default();
    tide.reset(42, 40, 20);
    tide.ensure(42, 40, 20);
    tide.set_clock(0);
    for _ in 0..300 {
        tide.on_tick(far, Front::Clear, &fields);
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| tide.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("tide map | {row}");
    }
    println!(
        "tide staged spring high: moon={} level={} flooded={} peak_flooded={} high={} spring={} state={} hud={:?}",
        tide.moon.name(),
        tide.level_milli,
        tide.flooded_cells,
        tide.peak_flooded,
        tide.high_waters,
        tide.spring_tides,
        tide.display_state(),
        tide.hud_label(),
    );
    assert!(tide.flooded_cells > 0);
    assert!(tide.spring_tides >= 1);
    for _ in 0..300 {
        tide.on_tick(far, Front::Clear, &fields);
    }
    println!(
        "tide staged low: level={} mudflat={} peak_mudflat={} pools={} wrack={} low={} gifts_waiting={} gifts_spawned={} state={}",
        tide.level_milli,
        tide.mudflat_cells,
        tide.peak_mudflat,
        tide.pool_cells,
        tide.wrack_cells,
        tide.low_waters,
        tide.gifts.len(),
        tide.gifts_spawned,
        tide.display_state(),
    );
    assert!(tide.low_waters >= 1);
    assert!(tide.peak_mudflat > 0);
    if let Some(gift) = tide.gifts.first().copied() {
        for _ in 0..5 {
            tide.on_tick(gift.pos, Front::Clear, &fields);
            if tide.gifts_collected >= 1 {
                break;
            }
        }
    }
    println!(
        "tide staged gift: collected={} points={} rank={}",
        tide.gifts_collected,
        tide.gift_points,
        tide.rank(),
    );
    for _ in 0..600 {
        tide.on_tick(far, Front::Storm, &fields);
    }
    println!(
        "tide staged storm cycle: level={} surges={} washed={} high={} low={} state={} rank={}",
        tide.level_milli,
        tide.surges,
        tide.gifts_washed,
        tide.high_waters,
        tide.low_waters,
        tide.display_state(),
        tide.rank(),
    );
}

fn firefly_playtest() {
    use snake_game::game::{
        FireflyEngine, FireflyFields, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged display: damp flora in still air
    // launching a dusk emergence, flashes organising
    // into synchrony, a patient head catching its
    // lantern, a sprint scattering the rest dark,
    // and dawn calling everyone home. Before the
    // Firefly Engine the night was busy and
    // completely dark.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(3 + ((i % 40) * 3 + (i / 40) * 5) % 6)
                .unwrap_or(3)
        })
        .collect();
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(4 + ((i % 40) * 7 + (i / 40) * 13) % 6)
                .unwrap_or(4)
        })
        .collect();
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let shelter: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(4 + ((i % 40) * 5 + (i / 40) * 3) % 6)
                .unwrap_or(4)
        })
        .collect();
    let dew = vec![6u8; 40 * 20];
    let fog = vec![0u8; 40 * 20];
    let ambient = vec![16_000i32; 40 * 20];
    let far = Point { x: 39, y: 19 };
    let mut firefly = FireflyEngine::default();
    firefly.reset(42, 40, 20);
    firefly.ensure(42, 40, 20);
    let fields = FireflyFields {
        density: &density,
        moisture: &moisture,
        depth: &depth,
        flame: &flame,
        shelter: &shelter,
        dew: &dew,
        fog: &fog,
        ambient_milli: &ambient,
    };
    for _ in 0..900 {
        firefly.on_tick(
            far,
            false,
            false,
            SunPhase::Night,
            Front::Clear,
            None,
            &fields,
        );
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| firefly.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("firefly map | {row}");
    }
    println!(
        "firefly staged night: flying={} peak={} flashing={} sync={}% peak_sync={}% glow_cells={} habitat={} emergences={} synchronies={} state={} hud={:?}",
        firefly.flying,
        firefly.peak_flying,
        firefly.flashing,
        firefly.synchrony_permille / 10,
        firefly.peak_synchrony / 10,
        firefly.glow_cells,
        firefly.habitat_cells,
        firefly.emergences,
        firefly.synchronies,
        firefly.display_state(),
        firefly.hud_label(),
    );
    assert!(firefly.flying >= 6);
    assert!(firefly.emergences >= 1);
    // Patient head: step onto a flashing fly.
    for _ in 0..200 {
        let target = firefly
            .flies
            .iter()
            .find(|fly| fly.flashing())
            .map(|fly| fly.pos);
        let Some(point) = target else { break };
        firefly.on_tick(
            point,
            false,
            false,
            SunPhase::Night,
            Front::Clear,
            None,
            &fields,
        );
        if firefly.caught >= 1 {
            break;
        }
    }
    println!(
        "firefly staged catch: caught={} lantern={} lantern_lits={} state={}",
        firefly.caught,
        firefly.lantern_ticks,
        firefly.lantern_lits,
        firefly.display_state(),
    );
    assert!(firefly.caught >= 1);
    assert!(firefly.lantern_ticks > 0);
    // Sprint through the display: lights out.
    if let Some(point) = firefly.flies.first().map(|fly| fly.pos) {
        for _ in 0..5 {
            firefly.on_tick(
                point,
                true,
                false,
                SunPhase::Night,
                Front::Clear,
                None,
                &fields,
            );
        }
    }
    println!(
        "firefly staged scatter: scatters={} scattered={} flashing={}",
        firefly.scatters,
        firefly.scattered_flies,
        firefly.flashing,
    );
    // Dawn: everyone home, lantern still carried.
    for _ in 0..300 {
        firefly.on_tick(
            far,
            false,
            false,
            SunPhase::Dawn,
            Front::Clear,
            None,
            &fields,
        );
    }
    println!(
        "firefly staged dawn: flying={} lights_outs={} lantern={} rank={} state={}",
        firefly.flying,
        firefly.lights_outs,
        firefly.lantern_ticks,
        firefly.rank(),
        firefly.display_state(),
    );
    assert_eq!(firefly.flying, 0);
}

fn dew_playtest() {
    use snake_game::game::{DewEngine, DewFields, Front, SunPhase};
    use snake_game::snake::Point;
    // Staged morning: damp grass in still hollows
    // beading dew overnight, fog pooling, a pearl on
    // the web, frost whitening a cold snap and
    // melting back, and the sun burning it all off.
    // Before the Dew Engine the air did nothing
    // overnight and dawn had no address.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 3 + (i / 40) * 5) % 7)
                .unwrap_or(2)
        })
        .collect();
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(4 + ((i % 40) * 7 + (i / 40) * 13) % 6)
                .unwrap_or(4)
        })
        .collect();
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let shelter: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(3 + ((i % 40) * 5 + (i / 40) * 3) % 7)
                .unwrap_or(3)
        })
        .collect();
    let level: Vec<u8> = (0..40 * 20)
        .map(|i| u8::try_from((i % 40) / 6).unwrap_or(0))
        .collect();
    let mut ambient = vec![10_000i32; 40 * 20];
    let far = Point { x: 39, y: 19 };
    let mut dew = DewEngine::default();
    dew.reset(42, 40, 20);
    dew.ensure(42, 40, 20);
    {
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        for _ in 0..600 {
            dew.on_tick(far, false, SunPhase::Night, Front::Clear, &fields);
        }
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| dew.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("dew map | {row}");
    }
    println!(
        "dew staged night: heavy={} peak={} fog={} pearls_ready={} dewfalls={} state={} hud={:?}",
        dew.heavy_cells,
        dew.peak_heavy,
        dew.fog_cells,
        dew.pearls_ready,
        dew.dewfalls,
        dew.morning_state(),
        dew.hud_label(),
    );
    assert!(dew.heavy_cells >= 24);
    assert!(dew.dewfalls >= 1);
    // Dawn: run the head over a beaded web.
    let pearl = (1..19u16)
        .flat_map(|y| (1..39u16).map(move |x| Point { x, y }))
        .find(|&point| dew.pearl_at(point));
    if let Some(point) = pearl {
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        dew.on_tick(point, false, SunPhase::Dawn, Front::Clear, &fields);
    }
    println!(
        "dew staged dawn: pearls={} drinks={} state={}",
        dew.pearls,
        dew.drinks,
        dew.morning_state(),
    );
    // Cold snap: the same meadow whitens.
    ambient = vec![-4_000i32; 40 * 20];
    {
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        for _ in 0..600 {
            dew.on_tick(far, false, SunPhase::Night, Front::Frost, &fields);
        }
    }
    println!(
        "dew staged frost: frost={} hoarfrosts={} state={}",
        dew.frost_cells,
        dew.hoarfrosts,
        dew.morning_state(),
    );
    assert!(dew.frost_cells >= 24);
    // Warm dawn melts it back; day burns the rest off.
    ambient = vec![9_000i32; 40 * 20];
    {
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        for _ in 0..400 {
            dew.on_tick(far, false, SunPhase::Dawn, Front::Clear, &fields);
        }
    }
    println!(
        "dew staged melt: melts={} heavy={} frost={} state={}",
        dew.melts,
        dew.heavy_cells,
        dew.frost_cells,
        dew.morning_state(),
    );
    ambient = vec![24_000i32; 40 * 20];
    {
        let fields = DewFields {
            density: &density,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            shelter: &shelter,
            level: &level,
            ambient_milli: &ambient,
        };
        for _ in 0..600 {
            dew.on_tick(far, false, SunPhase::Day, Front::Clear, &fields);
        }
    }
    println!(
        "dew staged burnoff: burn_offs={} heavy={} state={} rank={}",
        dew.burn_offs,
        dew.heavy_cells,
        dew.morning_state(),
        dew.rank(),
    );
    assert!(dew.heavy_cells < 24);
}

fn burrow_playtest() {
    use snake_game::game::{
        BurrowEngine, BurrowFields, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged tenants: damp grass/brush soil with
    // fertility and web standing, moles digging a
    // tunnel network and raising molehills, rain
    // bringing the worm feast up, a sprinting head
    // drumming a mole home, shelter in the tunnels,
    // and floodwater collapsing the low system.
    // Before the Burrow Engine the soil was inert
    // and a torpid snake had no refuge.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 3 + (i / 40) * 5) % 7)
                .unwrap_or(2)
        })
        .collect();
    let kind: Vec<u8> = (0..40 * 20)
        .map(|i| match (i % 40 + i / 40) % 4 {
            0 => 1,
            1 => 3,
            2 => 1,
            _ => 4,
        })
        .collect();
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(3 + ((i % 40) * 7 + (i / 40) * 13) % 5)
                .unwrap_or(3)
        })
        .collect();
    let mut depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fertility = vec![5u8; 40 * 20];
    let hyphae = vec![4u8; 40 * 20];
    let level: Vec<u8> = (0..40 * 20)
        .map(|i| u8::try_from((i % 40) / 6).unwrap_or(0))
        .collect();
    let far = Point { x: 39, y: 19 };
    let mut burrow = BurrowEngine::default();
    burrow.reset(42, 40, 20);
    burrow.ensure(42, 40, 20);
    {
        let fields = BurrowFields {
            density: &density,
            kind: &kind,
            moisture: &moisture,
            depth: &depth,
            flame: &flame,
            fertility: &fertility,
            hyphae: &hyphae,
            level: &level,
        };
        for _ in 0..4000 {
            burrow.on_tick(
                far,
                false,
                false,
                SunPhase::Dusk,
                Front::Clear,
                &fields,
            );
        }
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                burrow.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("burrow map | {row}");
    }
    println!(
        "burrow staged dig: systems={} moles={} tunnels={} dug={} mounds={} mole_meals={} state={} hud={:?}",
        burrow.system_count(),
        burrow.moles.len(),
        burrow.tunnel_cells(),
        burrow.tunnels_dug,
        burrow.mounds_raised,
        burrow.mole_meals,
        burrow.colony_state(),
        burrow.hud_label(),
    );
    assert!(burrow.system_count() >= 1);
    assert!(burrow.tunnels_dug > 0);
    assert!(burrow.mounds_raised > 0);
    let fields = BurrowFields {
        density: &density,
        kind: &kind,
        moisture: &moisture,
        depth: &depth,
        flame: &flame,
        fertility: &fertility,
        hyphae: &hyphae,
        level: &level,
    };
    // Rain: the worm feast surfaces and the head eats.
    let feast = Point { x: 20, y: 10 };
    for _ in 0..60 {
        burrow.on_tick(
            feast,
            false,
            false,
            SunPhase::Day,
            Front::Rain,
            &fields,
        );
    }
    println!(
        "burrow staged rain: worms_up={} surface={} peak={} eaten={} state={}",
        burrow.worms_up,
        burrow.surface_worms,
        burrow.peak_surface_worms,
        burrow.worms_eaten,
        burrow.colony_state(),
    );
    assert!(burrow.worms_up);
    assert!(burrow.surface_worms >= 8);
    // Sprint near a mole: vibration drums it home.
    let mole_pos = burrow.moles[0].pos;
    let drum = Point {
        x: mole_pos.x.saturating_add(6).min(38),
        y: mole_pos.y,
    };
    for _ in 0..30 {
        burrow.on_tick(
            drum,
            false,
            true,
            SunPhase::Dusk,
            Front::Clear,
            &fields,
        );
    }
    println!(
        "burrow staged drum: fled={} state={}",
        burrow.fled,
        burrow.colony_state(),
    );
    assert!(burrow.fled > 0);
    // Shelter: park the head on an entrance.
    let home = burrow.moles[0].home;
    for _ in 0..60 {
        burrow.on_tick(
            home,
            false,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
    }
    println!(
        "burrow staged shelter: sheltered={} ticks={} entries={}",
        burrow.head_sheltered,
        burrow.shelter_ticks,
        burrow.shelter_entries,
    );
    assert!(burrow.head_sheltered);
    assert!(burrow.shelter_ticks >= 60);
    // Flood the low ground: tunnels collapse.
    for (idx, cell) in depth.iter_mut().enumerate() {
        if idx % 40 < 30 {
            *cell = 5;
        }
    }
    let fields = BurrowFields {
        density: &density,
        kind: &kind,
        moisture: &moisture,
        depth: &depth,
        flame: &flame,
        fertility: &fertility,
        hyphae: &hyphae,
        level: &level,
    };
    for _ in 0..400 {
        burrow.on_tick(
            far,
            false,
            false,
            SunPhase::Dusk,
            Front::Storm,
            &fields,
        );
    }
    println!(
        "burrow staged flood: flooded={} relocated={} systems={} moles={} rank={}",
        burrow.flooded,
        burrow.relocated,
        burrow.system_count(),
        burrow.moles.len(),
        burrow.rank(),
    );
}

fn aviary_playtest() {
    use snake_game::game::{
        AviaryEngine, AviaryFields, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged flock: patchy canopy/brush/grass with
    // ripe fruit standing, a full day of foraging and
    // seed dispersal, an alarm flush, dawn chorus,
    // the night owl, a leaf-fall murmuration, and
    // rain grounding the flock. Before the Aviary
    // Engine the fruit hung for the snake alone and
    // dawn broke in silence.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 3 + (i / 40) * 5) % 8)
                .unwrap_or(2)
        })
        .collect();
    let kind: Vec<u8> = (0..40 * 20)
        .map(|i| match (i % 40 + i / 40) % 4 {
            0 => 4,
            1 => 3,
            2 => 1,
            _ => 5,
        })
        .collect();
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 7 + (i / 40) * 13) % 6)
                .unwrap_or(2)
        })
        .collect();
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let smoke = vec![0u8; 40 * 20];
    let wind_vx = vec![0i8; 40 * 20];
    let wind_vy = vec![0i8; 40 * 20];
    let fruit: Vec<u8> = (0..40 * 20)
        .map(|i| {
            if (i % 40 * 3 + i / 40) % 5 == 0 {
                8
            } else {
                0
            }
        })
        .collect();
    let fields = AviaryFields {
        density: &density,
        kind: &kind,
        moisture: &moisture,
        depth: &depth,
        flame: &flame,
        smoke: &smoke,
        wind_vx: &wind_vx,
        wind_vy: &wind_vy,
        fruit: &fruit,
    };
    let far = Point { x: 39, y: 19 };
    let mut flock = AviaryEngine::default();
    flock.reset(42, 40, 20);
    flock.ensure(42, 40, 20);
    for _ in 0..4000 {
        flock.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Clear,
            None,
            &fields,
        );
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| flock.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("aviary map | {row}");
    }
    println!(
        "aviary staged day: roosts={} flock={} flights={} meals={} fruit_eaten={} seed_meals={} seeds_dropped={} peak_flying={} state={} hud={:?}",
        flock.roost_count(),
        flock.birds.len(),
        flock.flights,
        flock.meals,
        flock.fruit_eaten,
        flock.seed_meals,
        flock.seeds_dropped,
        flock.peak_flying,
        flock.flock_state(),
        flock.hud_label(),
    );
    assert!(flock.roost_count() >= 1);
    assert!(flock.meals > 0);
    assert!(flock.seeds_dropped > 0);
    // Walk the head at a perched bird: alarm.
    let perch = flock
        .birds
        .iter()
        .find(|bird| {
            bird.state
                == snake_game::game::BirdState::Perched
        })
        .map(|bird| bird.pos)
        .unwrap_or(flock.birds[0].home);
    for _ in 0..30 {
        flock.on_tick(
            perch,
            false,
            SunPhase::Day,
            Front::Clear,
            None,
            &fields,
        );
    }
    println!(
        "aviary staged alarm: flushes={} alarms={} state={}",
        flock.flushes,
        flock.alarms,
        flock.flock_state(),
    );
    assert!(flock.alarms > 0);
    // Dawn chorus, then the owl's night.
    for _ in 0..4 {
        flock.on_tick(
            far,
            false,
            SunPhase::Dawn,
            Front::Bloom,
            None,
            &fields,
        );
    }
    println!(
        "aviary staged dawn: choruses={} fledged={} flock={}",
        flock.choruses,
        flock.fledged,
        flock.birds.len(),
    );
    assert!(flock.choruses > 0);
    for _ in 0..800 {
        flock.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Clear,
            Some(Point { x: 30, y: 10 }),
            &fields,
        );
    }
    println!(
        "aviary staged night: owl_strikes={} state={} rank={}",
        flock.owl_strikes,
        flock.flock_state(),
        flock.rank(),
    );
    assert!(flock.owl_strikes > 0);
    // Leaf-fall murmuration, then rain grounding.
    for _ in 0..300 {
        flock.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::LeafFall,
            None,
            &fields,
        );
    }
    println!(
        "aviary staged murmuration: murmurations={} peak_flying={} state={}",
        flock.murmurations,
        flock.peak_flying,
        flock.flock_state(),
    );
    assert!(flock.murmurations > 0);
    for _ in 0..600 {
        flock.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Rain,
            None,
            &fields,
        );
    }
    let meals = flock.meals;
    for _ in 0..600 {
        flock.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Rain,
            None,
            &fields,
        );
    }
    println!(
        "aviary staged rain: meals={} grounded={} state={}",
        flock.meals,
        flock.grounded_steps,
        flock.flock_state(),
    );
    assert_eq!(flock.meals, meals);
}

fn pollinator_playtest() {
    use snake_game::game::{Front, PollinatorEngine};
    use snake_game::snake::Point;
    // Staged colony: brush meadow under a Bloom front,
    // founder hives launching bees that cross-pollinate
    // fruit and bank honey; then a robbery and the
    // swarm, a smoke-calm robbery, and rain grounding
    // the workforce. Before the Pollinator Engine the
    // Bloom front bloomed nothing at all.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 3 + (i / 40) * 5) % 8)
                .unwrap_or(2)
        })
        .collect();
    let kind = vec![3u8; 40 * 20];
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| {
            u8::try_from(2 + ((i % 40) * 7 + (i / 40) * 13) % 6)
                .unwrap_or(2)
        })
        .collect();
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let mut smoke = vec![0u8; 40 * 20];
    let wind_vx = vec![0i8; 40 * 20];
    let wind_vy = vec![0i8; 40 * 20];
    let mut colony = PollinatorEngine::default();
    colony.reset(42, 40, 20);
    colony.ensure(42, 40, 20);
    for _ in 0..1500 {
        colony.on_tick(
            Point { x: 2, y: 2 },
            Front::Bloom,
            1,
            &pollen_fields(&density, &kind, &moisture, &depth, &flame, &smoke, &wind_vx, &wind_vy),
        );
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| colony.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("pollinator map | {row}");
    }
    println!(
        "pollinator staged bloom: hives={} bees={} bloom={} peak_bloom={} visits={} pollinated={} fruit_set={} fruit={} deposits={} honey_banked={} honey_total={} superblooms={} hud={:?}",
        colony.hive_count(),
        colony.bees.len(),
        colony.bloom_cells(),
        colony.peak_bloom_cells,
        colony.flower_visits,
        colony.pollinated,
        colony.fruit_set,
        colony.fruit_cells(),
        colony.nectar_deposits,
        colony.honey_banked,
        colony.honey_total(),
        colony.superblooms,
        colony.hud_label(),
    );
    assert!(colony.hive_count() >= 1);
    assert!(colony.pollinated > 0);
    // Rob the richest hive and take the swarm.
    let hive = (0..20u16)
        .flat_map(|y| (0..40u16).map(move |x| Point { x, y }))
        .max_by_key(|p| colony.honey_at(*p))
        .expect("a hive stands");
    let honey_before = colony.honey_at(hive);
    if honey_before < 4 {
        let idx = usize::from(hive.y) * 40 + usize::from(hive.x);
        colony.honey[idx] = 6;
    }
    let events = colony.on_tick(hive, Front::Clear, 1, &pollen_fields(&density, &kind, &moisture, &depth, &flame, &smoke, &wind_vx, &wind_vy));
    println!(
        "pollinator staged robbery: hive={hive:?} honey_was={} events={events:?} aggro={}",
        colony.honey_at(hive),
        colony.aggro_ticks,
    );
    assert_eq!(colony.honey_harvests, 1);
    assert!(colony.aggro_ticks > 0);
    for _ in 0..300 {
        colony.on_tick(
            Point {
                x: hive.x.saturating_add(2).min(39),
                y: hive.y,
            },
            Front::Clear,
            1,
            &pollen_fields(&density, &kind, &moisture, &depth, &flame, &smoke, &wind_vx, &wind_vy),
        );
    }
    println!(
        "pollinator staged swarm: stings={} aggro={} rank={}",
        colony.stings,
        colony.aggro_ticks,
        colony.rank(),
    );
    assert!(colony.stings > 0);
    // Smoke keeps the next robbery calm.
    let idx = usize::from(hive.y) * 40 + usize::from(hive.x);
    colony.honey[idx] = 6;
    colony.fruit[idx] = 0;
    colony.aggro_ticks = 0;
    smoke[idx] = 6;
    colony.on_tick(hive, Front::Clear, 1, &pollen_fields(&density, &kind, &moisture, &depth, &flame, &smoke, &wind_vx, &wind_vy));
    println!(
        "pollinator staged smoke robbery: calm={} aggro={}",
        colony.calm_harvests, colony.aggro_ticks,
    );
    assert_eq!(colony.calm_harvests, 1);
    assert_eq!(colony.aggro_ticks, 0);
    // Rain grounds the workforce at home.
    smoke[idx] = 0;
    let visits = colony.flower_visits;
    for _ in 0..400 {
        colony.on_tick(
            Point { x: 2, y: 2 },
            Front::Rain,
            1,
            &pollen_fields(&density, &kind, &moisture, &depth, &flame, &smoke, &wind_vx, &wind_vy),
        );
    }
    println!(
        "pollinator staged rain: visits={} grounded={} bees_home={}/{}",
        colony.flower_visits,
        colony.grounded_steps,
        colony
            .bees
            .iter()
            .filter(|bee| bee.pos == bee.home)
            .count(),
        colony.bees.len(),
    );
    assert_eq!(colony.flower_visits, visits);
}

#[expect(clippy::too_many_lines, reason = "staged web: rain, harvest, plant, flame")]
fn mycelium_playtest() {
    use snake_game::game::{Front, MyceliumEngine};
    use snake_game::snake::Point;
    // Staged web: damp fertile brush under rain, founder
    // colonies fruiting into a flush, a cap harvested for
    // spores, spores planted on bare damp ground, and the
    // same web sterilized by flame. Before the Mycelium
    // Engine rain over rich soil grew nothing at all.
    // Patchy ground: damp fertile pockets in dry thin
    // soil, so colonies form where the land allows.
    let density: Vec<u8> = (0..40 * 20)
        .map(|i| u8::try_from(((i % 40) * 3 + (i / 40) * 5) % 8).unwrap_or(0))
        .collect();
    let moisture: Vec<u8> = (0..40 * 20)
        .map(|i| u8::try_from(((i % 40) * 7 + (i / 40) * 13) % 7).unwrap_or(0))
        .collect();
    let fertility: Vec<u8> = (0..40 * 20)
        .map(|i| u8::try_from(((i % 40) + (i / 40)) % 5).unwrap_or(0))
        .collect();
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let scar = vec![0u16; 40 * 20];
    let mut web = MyceliumEngine::default();
    web.reset(42, 40, 20);
    web.ensure(42, 40, 20);
    for _ in 0..480 {
        web.on_tick(
            Point { x: 2, y: 2 },
            Front::Rain,
            1,
            &density,
            &moisture,
            &fertility,
            &depth,
            &flame,
            &scar,
        );
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| web.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("mycelium map | {row}");
    }
    println!(
        "mycelium staged rain: colonies={} web={} mature={} coverage={}% caps={} peak_caps={} flushes={} spread={} fed={} hud={:?}",
        web.colonies_seeded,
        web.web_cells(),
        web.mature_cells(),
        web.coverage_percent(),
        web.fruiting_cells(),
        web.peak_fruiting,
        web.flushes,
        web.spread_cells,
        web.fed_cells.len(),
        web.hud_label(),
    );
    assert!(web.fruiting_cells() >= 10);
    // Harvest the ripest cap, then plant its spores.
    let cap = (0..20u16)
        .flat_map(|y| (0..40u16).map(move |x| Point { x, y }))
        .max_by_key(|p| web.fruit_at(*p))
        .expect("a cap stands");
    let events = web.on_tick(
        cap,
        Front::Rain,
        1,
        &density,
        &moisture,
        &fertility,
        &depth,
        &flame,
        &scar,
    );
    println!(
        "mycelium staged harvest: cap={cap:?} events={events:?} harvests={} pts={} spores={}",
        web.harvests, web.harvest_points, web.spores_carried,
    );
    assert!(web.harvests >= 1);
    assert!(web.spores_carried > 0);
    let bare = (0..20u16)
        .flat_map(|y| (0..40u16).map(move |x| Point { x, y }))
        .find(|p| {
            web.hyphae_at(*p) == 0
                && moisture[usize::from(p.y) * 40
                    + usize::from(p.x)]
                    >= 5
        })
        .expect("bare damp ground exists");
    web.on_tick(
        bare,
        Front::Clear,
        1,
        &density,
        &moisture,
        &fertility,
        &depth,
        &flame,
        &scar,
    );
    println!(
        "mycelium staged planting: at={bare:?} planted={} hyphae={}",
        web.colonies_planted,
        web.hyphae_at(bare),
    );
    assert_eq!(web.colonies_planted, 1);
    // Flame sterilizes what it crosses.
    web.spores_carried = 0;
    let mut burning = flame.clone();
    for cell in &mut burning {
        *cell = 7;
    }
    for _ in 0..24 {
        web.on_tick(
            Point { x: 2, y: 2 },
            Front::Clear,
            1,
            &density,
            &moisture,
            &fertility,
            &depth,
            &burning,
            &scar,
        );
    }
    println!(
        "mycelium staged flame: web={} sterilized={} rank={}",
        web.web_cells(),
        web.sterilized,
        web.rank(),
    );
    assert_eq!(web.web_cells(), 0);
}

fn fire_playtest() {
    use snake_game::game::{FireEngine, Front};
    use snake_game::snake::Point;
    // Staged burn: dry brush in a heatwave with an east
    // wind, one ignition, and the fire front, smoke drift,
    // and scar read off the map. Then the same ignition
    // under rain, a river firebreak, and a smoke-screen
    // ember eat. Before the Fire Engine dense dry brush
    // was permanent cover and nothing could ever catch.
    let mut density = vec![9u8; 40 * 20];
    let moisture = vec![0u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let ambient = vec![36_000i32; 40 * 20];
    let vx = vec![6i8; 40 * 20];
    let vy = vec![0i8; 40 * 20];
    let mut fire = FireEngine::default();
    fire.reset(42, 40, 20);
    fire.ensure(42, 40, 20);
    fire.ignite(Point { x: 8, y: 10 }, 7);
    for _ in 0..160 {
        fire.on_tick(
            Point { x: 2, y: 2 },
            Front::Heatwave,
            1,
            &ambient,
            &density,
            &moisture,
            &depth,
            &vx,
            &vy,
            false,
            false,
        );
        // Fuel the flame ate comes off the flora, exactly
        // as the game lands it.
        for point in std::mem::take(&mut fire.burned_cells) {
            let idx = usize::from(point.y) * 40
                + usize::from(point.x);
            density[idx] = density[idx].saturating_sub(1);
        }
    }
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| fire.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("fire map | {row}");
    }
    println!(
        "fire staged heatwave-eastwind: flames={} smoke_cells={} scar={} burned={} peak={} ignitions={} hud={:?}",
        fire.burning_cells(),
        fire.smoke_cells(),
        fire.scar_cells(),
        fire.cells_burned,
        fire.peak_flames,
        fire.ignitions,
        fire.hud_label(),
    );
    assert!(fire.burning_cells() + fire.cells_burned > 12);
    // Rain fights its own fire: same ignition, doused.
    let mut rained = FireEngine::default();
    rained.reset(42, 40, 20);
    rained.ensure(42, 40, 20);
    rained.ignite(Point { x: 20, y: 10 }, 6);
    let damp = vec![6u8; 40 * 20];
    let mild = vec![20_000i32; 40 * 20];
    let calm = vec![0i8; 40 * 20];
    for _ in 0..160 {
        rained.on_tick(
            Point { x: 2, y: 2 },
            Front::Rain,
            2,
            &mild,
            &density,
            &damp,
            &depth,
            &calm,
            &calm,
            false,
            false,
        );
    }
    println!(
        "fire staged rain: flames={} doused={} scar={} ash_cells={}",
        rained.burning_cells(),
        rained.doused,
        rained.scar_cells(),
        rained.ash_cells.len(),
    );
    assert_eq!(rained.flame_at(Point { x: 20, y: 10 }), 0);
    // River firebreak: a water column the burn cannot cross.
    let mut river = FireEngine::default();
    river.reset(42, 40, 20);
    river.ensure(42, 40, 20);
    let mut river_depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        river_depth[y * 40 + 25] = 2;
    }
    river.ignite(Point { x: 20, y: 10 }, 7);
    for _ in 0..480 {
        river.on_tick(
            Point { x: 2, y: 2 },
            Front::Clear,
            1,
            &ambient,
            &density,
            &moisture,
            &river_depth,
            &vx,
            &vy,
            false,
            false,
        );
    }
    let east_burned = (25..40u16)
        .map(|x| {
            u32::from(river.flame_at(Point { x, y: 10 }) > 0)
                + u32::from(river.scar_at(Point { x, y: 10 }) > 0)
        })
        .sum::<u32>();
    println!(
        "fire staged river: east_burned={east_burned} burned={} scar={}",
        river.cells_burned,
        river.scar_cells(),
    );
    assert_eq!(east_burned, 0);
    // Ember eat from inside the smoke screen.
    fire.head_smoke = 8;
    let ember = fire.note_eat();
    println!("fire staged ember: eat={ember:?} rank={}", fire.rank());
    assert!(ember.is_some());
}

fn decay_playtest() {
    use snake_game::game::{DecayEngine, Front, RotStage};
    use snake_game::snake::Point;
    // Staged rot: seed 42 litter under flora, a carcass in
    // warm rain brush rotting to humus, the same carcass
    // preserved by frost, stench at the ripe peak, and a
    // harvest eaten off the enriched soil. Before the
    // Decay Engine every meal and kill vanished clean.
    let density = vec![8u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let mut decay = DecayEngine::default();
    decay.reset(42, 40, 20);
    decay.ensure(42, 40, 20, &density, &depth, &moisture);
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                decay
                    .glyph_at(Point { x, y })
                    .unwrap_or(' ')
            })
            .collect();
        println!("decay map | {row}");
    }
    println!(
        "decay staged litter: remains={} mean_fert_x10={} rich={} ripe={} hud={:?}",
        decay.total_remains(),
        decay.mean_fertility_x10(),
        decay.rich_cells(),
        decay.ripe_cells(),
        decay.hud_label(),
    );
    // Warm rain brush: carcass -> ripe stench -> humus.
    let ambient = vec![26_000i32; 40 * 20];
    let damp = vec![1u8; 40 * 20];
    decay.deposit(Point { x: 20, y: 10 }, 44);
    let mut peak_stench = 0;
    for _ in 0..120 {
        decay.on_tick(
            Point { x: 20, y: 10 },
            Front::Rain,
            2,
            &ambient,
            &density,
            &damp,
            false,
        );
        peak_stench = peak_stench.max(decay.head_stench);
    }
    let mid_stage = decay.stage_at(Point { x: 20, y: 10 });
    for _ in 0..800 {
        decay.on_tick(
            Point { x: 20, y: 10 },
            Front::Rain,
            2,
            &ambient,
            &density,
            &damp,
            false,
        );
    }
    let harvest = decay.note_eat(Point { x: 20, y: 10 });
    println!(
        "decay staged carcass warm-rain: mid_stage={} peak_stench={} end_stage={} remains={} fertility={} rotted={} harvest={:?} rank={}",
        mid_stage.name(),
        peak_stench,
        decay.stage_at(Point { x: 20, y: 10 }).name(),
        decay.remains_at(Point { x: 20, y: 10 }),
        decay.fertility_at(Point { x: 20, y: 10 }),
        decay.rotted_mass,
        harvest,
        decay.rank(),
    );
    assert_eq!(
        decay.stage_at(Point { x: 20, y: 10 }),
        RotStage::Humus
    );
    // Frost preserves: same carcass, cold bare ground.
    let mut frozen = DecayEngine::default();
    frozen.reset(42, 40, 20);
    let zeros = vec![0u8; 40 * 20];
    frozen.ensure(42, 40, 20, &zeros, &zeros, &zeros);
    frozen.deposit(Point { x: 20, y: 10 }, 44);
    let cold = vec![-6_000i32; 40 * 20];
    for _ in 0..1040 {
        frozen.on_tick(
            Point { x: 20, y: 10 },
            Front::Frost,
            1,
            &cold,
            &zeros,
            &zeros,
            false,
        );
    }
    println!(
        "decay staged carcass frost: remains={} stage={} fertility_made={}",
        frozen.remains_at(Point { x: 20, y: 10 }),
        frozen.stage_at(Point { x: 20, y: 10 }).name(),
        frozen.fertility_made,
    );
}

fn echo_playtest() {
    use snake_game::game::{EchoEngine, Front};
    use snake_game::snake::Point;
    // Staged acoustics: print the heard map for a sprint
    // through brush on a clear day, then stage the verbs —
    // the same sprint under a storm, a quiet cruise stalk
    // paying the silent bonus, and wind carrying the sound.
    // Before the Echo Engine prey fled by distance alone.
    let mut echo = EchoEngine::default();
    echo.reset(42, 40, 20);
    let zeros = vec![0u8; 40 * 20];
    let calm = vec![0i8; 40 * 20];
    echo.shape(Front::Clear, 1, &zeros, &zeros, &calm, &calm);
    echo.on_tick(
        Point { x: 20, y: 10 },
        true,
        true,
        6,
        0,
        false,
        0,
        24,
        false,
        0,
    );
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let heard = echo.heard_at(Point { x, y });
                match heard {
                    30..=i32::MAX => '◉',
                    16..=29 => '○',
                    6..=15 => '·',
                    _ => ' ',
                }
            })
            .collect();
        println!("echo map | {row}");
    }
    println!(
        "echo staged sprint-brush clear: effective={} zone={} heard={} hud={:?}",
        echo.effective,
        echo.zone.name(),
        echo.audible_radius(),
        echo.hud_label(),
    );
    // Same sprint, storm cover.
    let mut storm = EchoEngine::default();
    storm.reset(42, 40, 20);
    storm.shape(Front::Storm, 3, &zeros, &zeros, &calm, &calm);
    storm.on_tick(
        Point { x: 20, y: 10 },
        true,
        true,
        6,
        0,
        false,
        0,
        24,
        false,
        6,
    );
    println!(
        "echo staged sprint-brush storm: effective={} zone={} heard={}",
        storm.effective,
        storm.zone.name(),
        storm.audible_radius(),
    );
    // Quiet cruise stalk in rain, then the catch.
    let mut stalk = EchoEngine::default();
    stalk.reset(42, 40, 20);
    stalk.shape(Front::Rain, 2, &zeros, &zeros, &calm, &calm);
    for _ in 0..150 {
        stalk.on_tick(
            Point { x: 20, y: 10 },
            false,
            true,
            0,
            0,
            false,
            0,
            24,
            false,
            2,
        );
    }
    let catch = stalk.note_catch();
    println!(
        "echo staged stalk: effective={} zone={} best_quiet={} quiet_runs={} silent_catch={:?} summary={:?}",
        stalk.effective,
        stalk.zone.name(),
        stalk.best_quiet_streak,
        stalk.quiet_runs,
        catch,
        stalk.summary_lines(),
    );
    // Wind carry: east wind, listeners east and west.
    let mut windy = EchoEngine::default();
    windy.reset(42, 40, 20);
    let east = vec![6i8; 40 * 20];
    windy.shape(Front::Clear, 1, &zeros, &zeros, &east, &calm);
    windy.on_tick(
        Point { x: 20, y: 10 },
        true,
        true,
        0,
        0,
        false,
        0,
        24,
        false,
        0,
    );
    println!(
        "echo staged wind: downwind_heard={} upwind_heard={} (8 cells each way)",
        windy.heard_at(Point { x: 28, y: 10 }),
        windy.heard_at(Point { x: 12, y: 10 }),
    );
}

fn thermal_playtest() {
    use snake_game::game::{
        FloraEngine, Front, Season, TerrainEngine,
        ThermalEngine, WaterEngine,
    };
    use snake_game::snake::Point;
    // Staged heat from seed 42's landscape under a summer
    // Heatwave: print the ambient map, then stage the verbs
    // — basking a cold body warm, swimming a hot body cool,
    // and a warm streak paying on eating. Before the Thermal
    // Engine the snake had no temperature at all.
    let mut terrain = TerrainEngine::default();
    terrain.reset(42, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(42, 40, 20, &terrain.levels);
    let mut flora = FloraEngine::default();
    flora.reset(42, 40, 20, &terrain.levels, &water.depth);
    let mut thermal = ThermalEngine::default();
    thermal.reset(
        42,
        40,
        20,
        &terrain.levels,
        &flora.density,
        &water.depth,
    );
    thermal.shape(
        Season::Summer,
        Front::Heatwave,
        2,
        &terrain.levels,
        &flora.density,
        &water.depth,
        false,
        &[],
        &[],
    );
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let milli = thermal.ambient_at(Point { x, y });
                match milli {
                    i32::MIN..=0 => '❄',
                    1..=10_000 => '·',
                    10_001..=19_999 => 'c',
                    20_000..=32_000 => 'w',
                    32_001..=38_000 => 'H',
                    _ => '♨',
                }
            })
            .collect();
        println!("thermal map | {row}");
    }
    println!(
        "thermal staged: warm_board={}% mean_ambient={} warmest={:?} {} coldest={:?} {} hud={:?}",
        thermal.warm_percent(),
        thermal.mean_ambient_milli() / 1000,
        thermal.warmest_cell(),
        thermal
            .warmest_cell()
            .map_or(0, |p| thermal.ambient_at(p) / 1000),
        thermal.coldest_cell(),
        thermal
            .coldest_cell()
            .map_or(0, |p| thermal.ambient_at(p) / 1000),
        thermal.hud_label(),
    );
    // Bask a cold body in strong sun.
    let mut basking = ThermalEngine::default();
    basking.body_milli = 15_000;
    let mut bask_events = Vec::new();
    for _ in 0..120 {
        bask_events =
            basking.on_body(31_000, 31_000, 255, 0, false, 8, false);
    }
    println!(
        "thermal staged bask: body={} zone={} best_bask={} runs={} warm_ups={} events={:?}",
        basking.body_degrees(),
        basking.zone.name(),
        basking.best_bask_streak,
        basking.basking_runs,
        basking.warm_ups,
        bask_events,
    );
    // Swim an overheating body cool, then eat warm.
    let mut swimmer = ThermalEngine::default();
    swimmer.body_milli = 41_000;
    swimmer.zone = snake_game::game::ThermalZone::Overheating;
    let mut swim_events = Vec::new();
    for _ in 0..90 {
        swim_events =
            swimmer.on_body(14_000, 14_000, 80, 3, false, 8, false);
    }
    for _ in 0..90 {
        swimmer.on_body(27_000, 27_000, 200, 0, false, 8, false);
    }
    let eat_events =
        swimmer.on_body(27_000, 27_000, 200, 0, false, 8, true);
    println!(
        "thermal staged swim: body={} zone={} cool_offs={} warm_streak={} sweet={} sweet_pts={} swim_events={:?} eat_events={:?} summary={:?}",
        swimmer.body_degrees(),
        swimmer.zone.name(),
        swimmer.cool_offs,
        swimmer.warm_streak,
        swimmer.sweet_bonuses,
        swimmer.sweet_points,
        swim_events,
        eat_events,
        swimmer.summary_lines(),
    );
    // Frost night: a warm body left out goes torpid.
    let mut frozen = ThermalEngine::default();
    frozen.body_milli = 26_000;
    let mut frost_events = Vec::new();
    for _ in 0..300 {
        frost_events =
            frozen.on_body(-4_000, -4_000, 0, 0, false, 8, false);
    }
    println!(
        "thermal staged frost: body={} zone={} torpid_warn={} zones={:?} events={:?}",
        frozen.body_degrees(),
        frozen.zone.name(),
        frozen.torpid_warnings,
        frozen.zone_ticks,
        frost_events,
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "one staged scenario: map, approach, tailwind, prey"
)]
fn wind_playtest() {
    use snake_game::game::{
        COMPASS_ARROWS, FloraEngine, Front, TerrainEngine,
        WaterEngine, WindEngine,
    };
    use snake_game::snake::{Direction, Point};
    // Staged air from seed 42's landscape and meadow under a
    // Gale: print the airflow map, then stage the verbs — a
    // wind-in-face approach paying the downwind bonus, a
    // tailwind run, and prey winding the snake. Before the
    // Wind Engine this board's air was still outside Gale.
    let mut terrain = TerrainEngine::default();
    terrain.reset(42, 40, 20);
    let mut water = WaterEngine::default();
    water.reset(42, 40, 20, &terrain.levels);
    let mut flora = FloraEngine::default();
    flora.reset(42, 40, 20, &terrain.levels, &water.depth);
    let mut wind = WindEngine::default();
    wind.reset(42, 40, 20, &terrain.levels, &flora.density);
    wind.shape(
        Front::Gale,
        2,
        Direction::Right,
        &terrain.levels,
        &flora.density,
    );
    for y in 0..20u16 {
        let row: String = (0..40u16)
            .map(|x| {
                let point = Point { x, y };
                let speed = wind.speed_at(point);
                if speed >= 4 {
                    let (vx, vy) = wind.vector_at(point);
                    COMPASS_ARROWS[usize::from(
                        snake_game::game::compass_of_vector(vx, vy)
                            % 8,
                    )]
                } else if speed > 0 {
                    char::from_digit(u32::from(speed), 10)
                        .unwrap_or('?')
                } else {
                    '.'
                }
            })
            .collect();
        println!("wind map | {row}");
    }
    println!(
        "wind staged: compass={} base={} shelter={}% exposed={} mean_air={}.{} windiest={:?} hud={:?}",
        wind.compass,
        wind.base_speed,
        wind.shelter_percent(),
        wind.exposed_cells(),
        wind.mean_speed_x10() / 10,
        wind.mean_speed_x10() % 10,
        wind.windiest_cell(),
        wind.hud_label(),
    );
    // Stage a uniform east gale and walk west into its face.
    let mut staged = WindEngine::default();
    staged.reset(7, 40, 20, &terrain.levels, &flora.density);
    staged.vx.fill(7);
    staged.vy.fill(0);
    staged.compass = 0;
    staged.base_speed = 9;
    for x in (10..20u16).rev() {
        staged.on_head(Point { x, y: 10 }, Direction::Left, false);
    }
    let eat_events =
        staged.on_head(Point { x: 9, y: 10 }, Direction::Left, true);
    println!(
        "wind staged downwind: best_downwind={} bonuses={} bonus_pts={} headwind_ticks={} eat_events={:?}",
        staged.best_downwind,
        staged.downwind_bonuses,
        staged.downwind_points,
        staged.headwind_ticks,
        eat_events,
    );
    // Turn and ride it back east.
    let mut run_events = Vec::new();
    for x in 10..26u16 {
        run_events = staged.on_head(
            Point { x, y: 10 },
            Direction::Right,
            false,
        );
    }
    println!(
        "wind staged tailwind: best_tailwind={} runs={} tailwind_ticks={} prey_winds_east={} prey_winds_west={} summary={:?} last_events={:?}",
        staged.best_tailwind,
        staged.tailwind_runs,
        staged.tailwind_ticks,
        staged.prey_winds_snake(
            Point { x: 10, y: 10 },
            Point { x: 15, y: 10 }
        ),
        staged.prey_winds_snake(
            Point { x: 10, y: 10 },
            Point { x: 5, y: 10 }
        ),
        staged.summary_lines(),
        run_events,
    );
}

fn butterfly_playtest() {
    use snake_game::game::{
        ButterflyEngine, ButterflyFields, Front, Species, Stage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged meadow: dense moist flora, strong bloom
    // in the west. Founders of every stage seed from
    // the habitat, adults nectar and shed dust, a
    // chrysalis emerges beside the head, quiet
    // company earns an escort, sprinting scatters,
    // and night roosts the population. Before the
    // Butterfly Engine the day had no wings at all.
    let mut bloom = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            bloom[y * 40 + x] = if x < 20 { 8 } else { 2 };
        }
    }
    let density = vec![7u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let depth = vec![0u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let shelter = vec![6u8; 40 * 20];
    let vx = vec![0i8; 40 * 20];
    let vy = vec![0i8; 40 * 20];
    let fields = ButterflyFields {
        density: &density,
        moisture: &moisture,
        bloom: &bloom,
        depth: &depth,
        flame: &flame,
        shelter: &shelter,
        vx: &vx,
        vy: &vy,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = ButterflyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..600 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("butterfly map | {row}");
    }
    println!(
        "butterfly staged day: state={} adults={} flying={} nectaring={} chrysalis={} caterpillar={} egg={} nectar_stops={} dust_cells={} kaleidoscopes={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.flying,
        engine.nectaring,
        engine.chrysalises,
        engine.caterpillars,
        engine.eggs,
        engine.nectar_stops,
        engine.dust_cells,
        engine.kaleidoscopes,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.nectar_stops > 0);
    // Witnessed emergence beside the head.
    engine.add(
        Point { x: 10, y: 10 },
        Species::Monarch,
        Stage::Chrysalis,
    );
    for _ in 0..4_000 {
        engine.on_tick(
            Point { x: 11, y: 10 },
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "butterfly staged emergence: emerged={} witnessed={} hatched={} pupated={}",
        engine.emergences,
        engine.witnessed,
        engine.hatched,
        engine.pupated,
    );
    assert!(engine.witnessed > 0);
    // Quiet company earns an escort; sprinting
    // scatters; night roosts.
    for _ in 0..600 {
        let near = engine
            .population
            .iter()
            .find(|b| b.stage == Stage::Adult)
            .map(|b| b.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
        if engine.escort_joins > 0 {
            break;
        }
    }
    for _ in 0..900 {
        let escort_pos = engine
            .population
            .iter()
            .find(|b| b.escort)
            .map(|b| b.pos)
            .unwrap_or(far);
        engine.on_tick(
            escort_pos,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
        if engine.escort_nectars > 0 {
            break;
        }
    }
    println!(
        "butterfly staged escort: joins={} nectars={} points={} escorted={} rank={}",
        engine.escort_joins,
        engine.escort_nectars,
        engine.escort_points,
        engine.escorted,
        engine.rank(),
    );
    assert!(engine.escort_joins > 0);
    let adult_pos = engine
        .population
        .iter()
        .find(|b| b.stage == Stage::Adult)
        .map(|b| b.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Clear,
            &fields,
        );
    }
    println!(
        "butterfly staged scatter/roost: scatters={} scattered={} roosts={} state={} flying={} rank={}",
        engine.scatters,
        engine.scattered,
        engine.roosts,
        engine.display_state(),
        engine.flying,
        engine.rank(),
    );
    assert!(engine.scatters > 0);
    assert_eq!(engine.flying, 0);
}

fn frog_playtest() {
    use snake_game::game::{
        Front, FrogEngine, FrogFields, FrogSpecies, FrogStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged pond: shallows in the west, a damp bank,
    // dry meadow beyond. Founders of every stage seed
    // from the shore, the rainy-night chorus answers
    // itself around the pond, quiet company completes
    // a duet, sprinting plops the bank silent, and
    // frost silences what is left. Before the Frog
    // Engine the shore never answered back.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 14 {
                2
            } else if x < 17 {
                1
            } else {
                0
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let bloom = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = FrogFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        bloom: &bloom,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = FrogEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("frog map | {row}");
    }
    println!(
        "frog staged chorus: state={} adults={} calling={} hidden={} froglet={} tadpole={} spawn={} calls={} answers={} choruses={} peak_calling={} ripple_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.calling,
        engine.hidden,
        engine.froglets,
        engine.tadpoles,
        engine.spawn,
        engine.calls,
        engine.answers,
        engine.choruses,
        engine.peak_calling,
        engine.ripple_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.calls > 0);
    assert!(engine.answers > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 15, y: 10 },
        FrogSpecies::MarshFrog,
        FrogStage::Froglet,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|f| f.species == FrogSpecies::MarshFrog)
            .map(|f| f.pos)
            .unwrap_or(Point { x: 16, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "frog staged maturation: matured={} witnessed={} hatched={} legged={}",
        engine.matured, engine.witnessed, engine.hatched,
        engine.legged,
    );
    assert!(engine.witnessed > 0);
    // Quiet company completes a duet.
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|f| f.stage == FrogStage::Adult)
            .map(|f| f.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
        if engine.duets > 0 {
            break;
        }
    }
    println!(
        "frog staged duet: duets={} points={} choruses={} rank={}",
        engine.duets,
        engine.duet_points,
        engine.choruses,
        engine.rank(),
    );
    assert!(engine.duets > 0);
    // Sprinting plops; frost silences.
    let adult_pos = engine
        .population
        .iter()
        .find(|f| f.stage == FrogStage::Adult)
        .map(|f| f.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "frog staged plop/silence: plops={} plopped={} silences={} state={} calling={} rank={}",
        engine.plops,
        engine.plopped,
        engine.silences,
        engine.display_state(),
        engine.calling,
        engine.rank(),
    );
    assert!(engine.plops > 0);
    assert_eq!(engine.calling, 0);
}

fn dragonfly_playtest() {
    use snake_game::game::{
        Front, DragonflyEngine, DragonflyFields, DragonflySpecies, DragonflyStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged pond: shallows in the west, a damp bank,
    // dry meadow beyond. Founders of every stage seed
    // from the patrol ground, the warm-day patrol
    // gathers over the pond, quiet company rides a
    // draft, sprinting scatters the bank, and frost
    // grounds what is left. Before the Dragonfly
    // Engine the air over the water was empty.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 14 {
                2
            } else if x < 17 {
                1
            } else {
                0
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let bloom = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = DragonflyFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        bloom: &bloom,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = DragonflyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("dragonfly map | {row}");
    }
    println!(
        "dragonfly staged patrol: state={} adults={} hawking={} perched={} emergent={} nymph={} egg={} flights={} joins={} squadrons={} peak_hawking={} wake_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.hawking,
        engine.perched,
        engine.emergents,
        engine.nymphs,
        engine.eggs,
        engine.flights,
        engine.joins,
        engine.squadrons,
        engine.peak_hawking,
        engine.wake_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.flights > 0);
    assert!(engine.joins > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 15, y: 10 },
        DragonflySpecies::GoldenRinged,
        DragonflyStage::Emergent,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|f| f.species == DragonflySpecies::GoldenRinged)
            .map(|f| f.pos)
            .unwrap_or(Point { x: 16, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "dragonfly staged maturation: matured={} witnessed={} hatched={} climbed_out={}",
        engine.matured, engine.witnessed, engine.hatched,
        engine.climbed_out,
    );
    assert!(engine.witnessed > 0);
    // Quiet company rides a draft.
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|f| f.stage == DragonflyStage::Adult)
            .map(|f| f.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
        if engine.drafts > 0 {
            break;
        }
    }
    println!(
        "dragonfly staged draft: drafts={} points={} squadrons={} rank={}",
        engine.drafts,
        engine.draft_points,
        engine.squadrons,
        engine.rank(),
    );
    assert!(engine.drafts > 0);
    // Sprinting flushes; frost groundings.
    let adult_pos = engine
        .population
        .iter()
        .find(|f| f.stage == DragonflyStage::Adult)
        .map(|f| f.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Day,
            Front::Clear,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "dragonfly staged scatter/grounding: flushes={} flushed={} groundings={} state={} hawking={} rank={}",
        engine.flushes,
        engine.flushed,
        engine.groundings,
        engine.display_state(),
        engine.hawking,
        engine.rank(),
    );
    assert!(engine.flushes > 0);
    assert_eq!(engine.display_state(), "grounded");
}


fn snail_playtest() {
    use snake_game::game::{
        Front, SnailEngine, SnailFields, SnailSpecies, SnailStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged damp meadow: a pond in the west, wet
    // flora beyond. Founders of every stage seed
    // from the grazing ground, the rainy-night
    // parade grazes into a procession, quiet
    // company keeps a pace, sprinting startles
    // shells shut, and frost seals what is left.
    // Before the Snail Engine nothing loved the
    // rain and nothing moved slowly on purpose.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = SnailFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = SnailEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("snail map | {row}");
    }
    println!(
        "snail staged parade: state={} adults={} grazing={} sealed={} juvenile={} hatchling={} egg={} grazes={} steps={} processions={} peak_grazing={} trail_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.grazing,
        engine.sealed_count,
        engine.juveniles,
        engine.hatchlings,
        engine.eggs,
        engine.grazes,
        engine.steps,
        engine.processions,
        engine.peak_grazing,
        engine.trail_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.grazing > 0);
    assert!(engine.processions > 0);
    assert!(engine.trail_cells > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        SnailSpecies::Roman,
        SnailStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == SnailSpecies::Roman)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "snail staged maturation: matured={} witnessed={} hatched={} shelled={}",
        engine.matured, engine.witnessed, engine.hatched,
        engine.shelled,
    );
    assert!(engine.witnessed > 0);
    // Quiet company keeps a pace.
    let paces_before = engine.paces;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == SnailStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
        if engine.paces > paces_before {
            break;
        }
    }
    println!(
        "snail staged pace: paces={} points={} processions={} rank={}",
        engine.paces,
        engine.pace_points,
        engine.processions,
        engine.rank(),
    );
    assert!(engine.paces > 0);
    // Sprinting startles; frost seals.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == SnailStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::Rain,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "snail staged retreat/sealing: retreats={} retreated={} sealings={} state={} grazing={} rank={}",
        engine.retreats,
        engine.retreated,
        engine.sealings,
        engine.display_state(),
        engine.grazing,
        engine.rank(),
    );
    assert!(engine.retreats > 0);
    assert_eq!(engine.display_state(), "sealed");
}


fn raccoon_playtest() {
    use snake_game::game::{
        Front, RaccoonEngine, RaccoonFields, RaccoonSpecies,
        RaccoonStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged shore: a pond in the west with a shallow
    // rim, dense flora beyond. Founders of every
    // stage seed from the shore flora, the leaf-fall
    // night gaze prowls and washes at the water's
    // edge, a bonus dish gets raided and intercepted,
    // quiet company shadows the bandit, sprinting
    // scatters raccoons up trees, frost brings torpor.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                0..=6 => 3,
                7 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = RaccoonFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = RaccoonEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            None,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("raccoon map | {row}");
    }
    println!(
        "raccoon staged prowl: state={} adults={} out={} washing={} raiding={} juvenile={} kit={} den={} forages={} steps={} gazes={} washes={} peak_out={} peak_washing={} paw_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.washing_count,
        engine.carrying_count,
        engine.juveniles,
        engine.kits,
        engine.dens,
        engine.forages,
        engine.steps,
        engine.gazes,
        engine.washes,
        engine.peak_foraging,
        engine.peak_washing,
        engine.paw_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.gazes > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        RaccoonSpecies::CozumelPygmy,
        RaccoonStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == RaccoonSpecies::CozumelPygmy)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            None,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "raccoon staged maturation: matured={} witnessed={} born={} weaned={}",
        engine.matured, engine.witnessed, engine.born,
        engine.weaned,
    );
    assert!(engine.witnessed > 0);
    // The raid: a bonus dish beside an adult, far
    // from the head, is stolen; closing on the
    // carrier intercepts and recovers it.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RaccoonStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..300 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            Some(adult_pos),
        );
        if engine.raids > 0 {
            break;
        }
    }
    println!(
        "raccoon staged raid: raids={} carrying={} state={}",
        engine.raids,
        engine.carrying_count,
        engine.display_state(),
    );
    assert!(engine.raids > 0);
    for _ in 0..300 {
        let carrier = engine
            .population
            .iter()
            .find(|s| s.carrying)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            carrier,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            None,
        );
        if engine.intercepts > 0 {
            break;
        }
    }
    println!(
        "raccoon staged intercept: intercepts={} carrying={} washes={} raid_washed={}",
        engine.intercepts, engine.carrying_count,
        engine.washes, engine.raid_washed,
    );
    assert!(engine.intercepts > 0);
    // Quiet company shadows the bandit.
    let shadows_before = engine.shadows;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == RaccoonStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            None,
        );
        if engine.shadows > shadows_before {
            break;
        }
    }
    println!(
        "raccoon staged shadow: shadows={} points={} gazes={} washes={} rank={}",
        engine.shadows,
        engine.shadow_points,
        engine.gazes,
        engine.washes,
        engine.rank(),
    );
    assert!(engine.shadows > 0);
    // Sprinting scatters up trees; frost brings torpor.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RaccoonStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
            None,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Frost,
            &fields,
            None,
        );
    }
    println!(
        "raccoon staged scatter/torpor: scatters={} climbed_up={} torpors={} state={} out={} rank={}",
        engine.scatters,
        engine.climbed_up,
        engine.torpors,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.scatters > 0);
    assert_eq!(engine.display_state(), "torpor");
}

fn skunk_playtest() {
    use snake_game::game::{
        Front, SkunkEngine, SkunkFields, SkunkSpecies, SkunkStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged meadow: a pond in the west, damp dense
    // flora beyond. Founders of every stage seed
    // from the meadow flora, the leaf-fall dusk
    // surfeit ambles and digs grubs, kits trail the
    // adults, sprinting past stamps a warning that
    // can be respected or provoked into a spray,
    // respectful company escorts, frost dens them
    // down together.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                0..=6 => 3,
                7 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = SkunkFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = SkunkEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("skunk map | {row}");
    }
    println!(
        "skunk staged surfeit: state={} adults={} out={} digging={} stamped={} juvenile={} kit={} den={} forages={} steps={} surfeits={} digs={} peak_out={} peak_digging={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.digging_count,
        engine.stamped_count,
        engine.juveniles,
        engine.kits,
        engine.dens,
        engine.forages,
        engine.steps,
        engine.surfeits,
        engine.digs,
        engine.peak_foraging,
        engine.peak_digging,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.surfeits > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        SkunkSpecies::PygmySpotted,
        SkunkStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == SkunkSpecies::PygmySpotted)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "skunk staged maturation: matured={} witnessed={} born={} weaned={}",
        engine.matured, engine.witnessed, engine.born,
        engine.weaned,
    );
    assert!(engine.witnessed > 0);
    // The stamp, respected: sprint past an adult,
    // then back off and let the warning expire.
    let adult = engine
        .population
        .iter()
        .filter(|s| s.stage == SkunkStage::Adult)
        .min_by_key(|s| s.age)
        .map(|s| s.pos)
        .unwrap_or(Point { x: 20, y: 10 });
    for _ in 0..5 {
        engine.on_tick(
            adult,
            true,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "skunk staged stamp: stamps={} stamped={} state={}",
        engine.stamps, engine.stamped_count,
        engine.display_state(),
    );
    assert!(engine.stamped_count > 0);
    for _ in 0..200 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "skunk staged respect: respects={} respect_pts={} sprays={}",
        engine.respects, engine.respect_points, engine.sprays,
    );
    assert!(engine.respects > 0);
    assert_eq!(engine.sprays, 0);
    // The stamp, provoked: keep sprinting in close
    // and the musk flies; routing through it is
    // counted.
    let adult = engine
        .population
        .iter()
        .find(|s| {
            s.stage == SkunkStage::Adult
                && s.spray_cooldown == 0
        })
        .map(|s| s.pos)
        .unwrap_or(Point { x: 20, y: 10 });
    for _ in 0..30 {
        let pos = engine
            .population
            .iter()
            .find(|s| s.stage == SkunkStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(adult);
        engine.on_tick(
            pos,
            true,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if engine.sprays > 0 {
            break;
        }
    }
    println!(
        "skunk staged spray: sprays={} musk_cells={} head_musk={} state={}",
        engine.sprays, engine.musk_cells, engine.head_musk,
        engine.display_state(),
    );
    assert!(engine.sprays > 0);
    assert!(engine.musk_cells > 0);
    // Escort: respectful company three to five
    // cells from a foraging adult.
    for _ in 0..3_000 {
        let target = engine
            .population
            .iter()
            .find(|s| {
                s.stage == SkunkStage::Adult && s.stamped == 0
            })
            .map(|s| Point {
                x: s.pos.x.saturating_add(4).min(38),
                y: s.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if engine.escorts > 0 {
            break;
        }
    }
    println!(
        "skunk staged escort: escorts={} points={} surfeits={} digs={} rank={}",
        engine.escorts, engine.escort_points,
        engine.surfeits, engine.digs, engine.rank(),
    );
    assert!(engine.escorts > 0);
    // Frost: communal torpor.
    for _ in 0..50 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "skunk staged torpor: torpors={} state={} out={} rank={}",
        engine.torpors,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.torpors > 0);
}

fn opossum_playtest() {
    use snake_game::game::{
        Front, OpossumEngine, OpossumFields, OpossumSpecies,
        OpossumStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged thicket: a pond in the west, dense
    // flora beyond. Founders of every stage seed
    // from the flora, the leaf-fall night passel
    // ambles and snuffles fallen fruit, joeys ride
    // in the pouch, sprinting close startles an
    // adult into playing dead, crowding extends
    // the stupor, a quiet vigil pays on revival,
    // sprinting through pays nothing, tails hang
    // from branches, frost sinks them into torpor.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                0..=6 => 3,
                7 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = OpossumFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = OpossumEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("opossum map | {row}");
    }
    println!(
        "opossum staged passel: state={} adults={} out={} playing_dead={} hanging={} snuffling={} juvenile={} joey={} den={} forages={} steps={} passels={} snuffles={} hangs={} peak_out={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.feigning_count,
        engine.hanging_count,
        engine.snuffling_count,
        engine.juveniles,
        engine.joeys,
        engine.dens,
        engine.forages,
        engine.steps,
        engine.passels,
        engine.snuffles,
        engine.hangs,
        engine.peak_foraging,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging + engine.hanging_count > 0);
    assert!(engine.passels > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        OpossumSpecies::Water,
        OpossumStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|o| o.species == OpossumSpecies::Water)
            .map(|o| o.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "opossum staged maturation: matured={} witnessed={} born={} weaned={}",
        engine.matured, engine.witnessed, engine.born,
        engine.weaned,
    );
    assert!(engine.witnessed > 0);
    // Thanatosis: sprint at an adult and it
    // collapses; crowd the "corpse" and the
    // stupor holds; keep a quiet vigil three to
    // five cells away and revival pays.
    let adult = engine
        .population
        .iter()
        .filter(|o| o.stage == OpossumStage::Adult)
        .min_by_key(|o| o.age)
        .map(|o| o.pos)
        .unwrap_or(Point { x: 20, y: 10 });
    for _ in 0..5 {
        engine.on_tick(
            adult,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "opossum staged feign: feigns={} startled={} playing_dead={} state={}",
        engine.feigns, engine.startled,
        engine.feigning_count, engine.display_state(),
    );
    assert!(engine.feigning_count > 0);
    let revivals_before = engine.revivals;
    for _ in 0..300 {
        let pos = engine
            .population
            .iter()
            .find(|o| o.feigning > 0)
            .map(|o| o.pos)
            .unwrap_or(adult);
        engine.on_tick(
            pos,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "opossum staged crowd: playing_dead={} revivals={} (crowding extends the stupor)",
        engine.feigning_count, engine.revivals,
    );
    assert!(engine.feigning_count > 0);
    assert_eq!(engine.revivals, revivals_before);
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.feigning > 0)
            .map(|o| Point {
                // Vigil from whichever side has room:
                // four cells clear, never crowding.
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.vigils > 0 {
            break;
        }
    }
    println!(
        "opossum staged vigil: vigils={} vigil_pts={} revivals={} rank={}",
        engine.vigils, engine.vigil_points,
        engine.revivals, engine.rank(),
    );
    assert!(engine.vigils > 0);
    assert!(engine.revivals > revivals_before);
    // Sprinting through a "corpse" pays nothing.
    let vigils_before = engine.vigils;
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == OpossumStage::Adult
                    && o.revive_cooldown == 0
            })
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.feigning_count > 0 {
            break;
        }
    }
    for _ in 0..60 {
        let pos = engine
            .population
            .iter()
            .find(|o| o.feigning > 0)
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    for _ in 0..400 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "opossum staged sprint-through: vigils={} revivals={} playing_dead={}",
        engine.vigils, engine.revivals,
        engine.feigning_count,
    );
    assert_eq!(engine.vigils, vigils_before);
    // Tail-hanging at night, dropped by a sprinter
    // underneath.
    for _ in 0..3_000 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.hanging_count > 0 {
            break;
        }
    }
    println!(
        "opossum staged hang: hangs={} hanging={} state={}",
        engine.hangs, engine.hanging_count,
        engine.display_state(),
    );
    assert!(engine.hangs > 0);
    if let Some(pos) = engine
        .population
        .iter()
        .find(|o| o.hanging > 0)
        .map(|o| o.pos)
    {
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "opossum staged drop: drops={} hanging={}",
        engine.drops, engine.hanging_count,
    );
    assert!(engine.drops > 0);
    // Frost: torpor.
    for _ in 0..50 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "opossum staged torpor: torpors={} state={} out={} rank={}",
        engine.torpors,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.torpors > 0);
}

fn porcupine_playtest() {
    use snake_game::game::{
        Front, PorcupineEngine, PorcupineFields,
        PorcupineSpecies, PorcupineStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged night woods: a pond in the west,
    // dense flora beyond. Founders of every
    // stage seed from the flora, the leaf-fall
    // night prickle lumbers and gnaws bark,
    // porcupettes stay by the log, sprinting
    // close raises quills tail-first, crowding
    // past the grace window sheds them, a quiet
    // wait at respectful distance pays respect
    // when they lower, keeping company pays an
    // escort, sprinting through pays nothing,
    // frost sinks them into torpor.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                0..=6 => 3,
                7 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = PorcupineFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = PorcupineEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("porcupine map | {row}");
    }
    println!(
        "porcupine staged prickle: state={} adults={} out={} bristled={} gnawing={} juvenile={} pup={} den={} forages={} steps={} prickles={} gnaws={} peak_out={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.bristled_count,
        engine.gnawing_count,
        engine.juveniles,
        engine.porcupettes,
        engine.dens,
        engine.forages,
        engine.steps,
        engine.prickles,
        engine.gnaws,
        engine.peak_foraging,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.prickles > 0);
    // Witnessed maturation beside the head, on
    // a fresh engine: the staged prickle above
    // is already at the adult cap, so a juvenile
    // added there queues behind the resident
    // juveniles and may never mature in window.
    let mut maturing = PorcupineEngine::default();
    maturing.reset(42, 40, 20);
    maturing.ensure(42, 40, 20);
    for _ in 0..60 {
        maturing.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    maturing.add(
        Point { x: 20, y: 10 },
        PorcupineSpecies::Philippine,
        PorcupineStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = maturing
            .population
            .iter()
            .find(|o| {
                o.species == PorcupineSpecies::Philippine
                    && o.stage == PorcupineStage::Juvenile
            })
            .map(|o| o.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        maturing.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if maturing.witnessed > 0 {
            break;
        }
    }
    println!(
        "porcupine staged maturation: matured={} witnessed={} born={} weaned={}",
        maturing.matured, maturing.witnessed, maturing.born,
        maturing.weaned,
    );
    assert!(maturing.witnessed > 0);
    // Escort: keep quiet company four cells
    // from an out adult until it pays. Follow
    // whichever adult is out and unbristled,
    // from whichever side has room.
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PorcupineStage::Adult && o.bristled == 0
            })
            .map(|o| Point {
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.escorts > 0 {
            break;
        }
    }
    println!(
        "porcupine staged escort: escorts={} escort_pts={} state={}",
        engine.escorts, engine.escort_points,
        engine.display_state(),
    );
    assert!(engine.escorts > 0);
    // Bristle: sprint at an adult and it raises
    // quills instead of fleeing; keep crowding
    // past the grace window and quills shed;
    // sprinting through pays no respect.
    let respects_before = engine.respects;
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PorcupineStage::Adult
                    && o.regrow_cooldown == 0
            })
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.bristled_count > 0 {
            break;
        }
    }
    println!(
        "porcupine staged bristle: bristles={} startled={} bristled={} state={}",
        engine.bristles, engine.startled,
        engine.bristled_count, engine.display_state(),
    );
    assert!(engine.bristled_count > 0);
    for _ in 0..120 {
        let pos = engine
            .population
            .iter()
            .find(|o| o.bristled > 0)
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.sheds > 0 {
            break;
        }
    }
    println!(
        "porcupine staged shed: sheds={} quill_cells={} respects={} (crowding past the grace window sheds quills, pays nothing)",
        engine.sheds, engine.quill_cells, engine.respects,
    );
    assert!(engine.sheds > 0);
    assert_eq!(engine.respects, respects_before);
    // Respect: bristle another adult, then wait
    // quietly four cells away until the quills
    // lower and manners pay.
    for _ in 0..4_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PorcupineStage::Adult
                    && o.regrow_cooldown == 0
                    && o.bristled == 0
            })
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.bristled_count > 0 {
            break;
        }
    }
    assert!(engine.bristled_count > 0);
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.bristled > 0)
            .map(|o| Point {
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.respects > respects_before {
            break;
        }
    }
    println!(
        "porcupine staged respect: respects={} respect_pts={} lowerings={} rank={}",
        engine.respects, engine.respect_points,
        engine.lowerings, engine.rank(),
    );
    assert!(engine.respects > respects_before);
    // Bark gnawing leaves gnawed cells behind.
    for _ in 0..4_000 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.gnaws > 0 && engine.track_cells > 0 {
            break;
        }
    }
    println!(
        "porcupine staged gnaw: gnaws={} gnawing={} track_cells={} state={}",
        engine.gnaws, engine.gnawing_count,
        engine.track_cells, engine.display_state(),
    );
    assert!(engine.gnaws > 0);
    // Frost: torpor.
    for _ in 0..50 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "porcupine staged torpor: torpors={} state={} out={} rank={}",
        engine.torpors,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.torpors > 0);
}

#[expect(clippy::too_many_lines, reason = "staged night-ground scenario, printed in full")]
fn pangolin_playtest() {
    use snake_game::game::{
        Front, PangolinEngine, PangolinFields, PangolinSpecies,
        PangolinStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged night ground: vegetated everywhere.
    // Founders of every stage seed with their
    // mounds, a pup rides the tail base, an
    // upwind approach is scented and curls the
    // ball while a downwind approach at two
    // cells is barely noticed, guarding the
    // curl from downwind pays, crowding it pays
    // nothing, tongue-feeding depletes a mound,
    // and frost forces burrow torpor.
    let depth = vec![0u8; 40 * 20];
    let density = vec![6u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = PangolinFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let night = |engine: &mut PangolinEngine,
                 head: Point,
                 sprinting: bool,
                 wind: (i8, i8),
                 ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(
                head,
                sprinting,
                SunPhase::Night,
                Front::LeafFall,
                wind,
                &fields,
            );
        }
    };
    let mut engine = PangolinEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    night(&mut engine, far, false, (0, 0), 900);
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("pangolin map | {row}");
    }
    println!(
        "pangolin staged night: state={} adults={} out={} feeding={} curled={} juvenile={} pup={} riding={} forages={} steps={} meetings={} feeds={} flicks={} depletions={} mound_cells={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.feeding_count,
        engine.curled_count,
        engine.juveniles,
        engine.pups,
        engine.riding_count,
        engine.forages,
        engine.steps,
        engine.meetings,
        engine.feeds,
        engine.tongue_flicks,
        engine.mound_depletions,
        engine.mound_cells,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.meetings > 0);
    assert!(engine.mound_cells > 0);
    // A pup rides at its mother's tail base.
    let mut family = PangolinEngine::default();
    family.reset(7, 40, 20);
    family.ensure(7, 40, 20);
    family.add(
        Point { x: 15, y: 10 },
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    family.add(
        Point { x: 15, y: 15 },
        PangolinSpecies::Sunda,
        PangolinStage::Pup,
    );
    night(&mut family, far, false, (0, 0), 10);
    println!(
        "pangolin staged pup: riding={} pup_pos={:?} mother_pos={:?}",
        family.riding_count,
        family.population[1].pos,
        family.population[0].pos,
    );
    assert_eq!(family.riding_count, 1);
    // Smell over eyesight: upwind at four cells
    // curls by scent; downwind at two is safe.
    let mut scented = PangolinEngine::default();
    scented.reset(7, 40, 20);
    scented.ensure(7, 40, 20);
    scented.add(
        Point { x: 14, y: 10 },
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    night(
        &mut scented,
        Point { x: 10, y: 10 },
        false,
        (6, 0),
        3,
    );
    println!(
        "pangolin staged scent: curled={} scent_curls={} state={}",
        scented.curled_count,
        scented.scent_curls,
        scented.display_state(),
    );
    assert_eq!(scented.curled_count, 1);
    assert!(scented.scent_curls >= 1);
    let mut downwind = PangolinEngine::default();
    downwind.reset(7, 40, 20);
    downwind.ensure(7, 40, 20);
    downwind.add(
        Point { x: 12, y: 10 },
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    night(
        &mut downwind,
        Point { x: 10, y: 10 },
        false,
        (-6, 0),
        3,
    );
    println!(
        "pangolin staged downwind: curled={} (two cells, barely noticed)",
        downwind.curled_count,
    );
    assert_eq!(downwind.curled_count, 0);
    // Guarding the curl from downwind pays.
    let mut guard = PangolinEngine::default();
    guard.reset(7, 40, 20);
    guard.ensure(7, 40, 20);
    guard.add(
        Point { x: 10, y: 10 },
        PangolinSpecies::Pale,
        PangolinStage::Adult,
    );
    night(&mut guard, Point { x: 11, y: 10 }, false, (0, 0), 1);
    night(&mut guard, Point { x: 13, y: 10 }, false, (0, 0), 200);
    println!(
        "pangolin staged guard: guards={} guard_pts={} uncurls={} rank={}",
        guard.guards,
        guard.guard_points,
        guard.uncurls,
        guard.rank(),
    );
    assert_eq!(guard.guards, 1);
    assert!(guard.guard_points > 0);
    // Crowding the ball pays nothing.
    let mut poked = PangolinEngine::default();
    poked.reset(7, 40, 20);
    poked.ensure(7, 40, 20);
    poked.add(
        Point { x: 10, y: 10 },
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    night(&mut poked, Point { x: 11, y: 10 }, false, (0, 0), 1);
    night(&mut poked, Point { x: 13, y: 10 }, false, (0, 0), 20);
    night(&mut poked, Point { x: 11, y: 10 }, false, (0, 0), 5);
    night(&mut poked, far, false, (0, 0), 200);
    println!(
        "pangolin staged poked: guards={} uncurls={} (crowding pays nothing)",
        poked.guards, poked.uncurls,
    );
    assert_eq!(poked.guards, 0);
    assert_eq!(poked.uncurls, 1);
    // Tongue-feeding depletes the mound.
    let mut feeding = PangolinEngine::default();
    feeding.reset(7, 40, 20);
    feeding.ensure(7, 40, 20);
    feeding.add(
        Point { x: 10, y: 10 },
        PangolinSpecies::Sunda,
        PangolinStage::Adult,
    );
    feeding.add_mound(Point { x: 10, y: 10 }, 4);
    night(&mut feeding, far, false, (0, 0), 600);
    println!(
        "pangolin staged feeding: feeds={} flicks={} depletions={} mound_left={}",
        feeding.feeds,
        feeding.tongue_flicks,
        feeding.mound_depletions,
        feeding.mound_at(Point { x: 10, y: 10 }),
    );
    assert!(feeding.feeds > 0);
    assert!(feeding.mound_depletions > 0);
    // Frost forces burrow torpor, recovery long.
    let mut torpor = PangolinEngine::default();
    torpor.reset(42, 40, 20);
    torpor.ensure(42, 40, 20);
    night(&mut torpor, far, false, (0, 0), 100);
    for _ in 0..10 {
        torpor.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            (0, 0),
            &fields,
        );
    }
    night(&mut torpor, far, false, (0, 0), 10);
    println!(
        "pangolin staged torpor: torpors={} state={} activity={} rank={}",
        torpor.torpors,
        torpor.display_state(),
        torpor.activity,
        torpor.rank(),
    );
    assert!(torpor.torpors > 0);
    assert!(torpor.activity <= 100);
}

#[expect(clippy::too_many_lines, reason = "staged creek scenario, printed in full")]
fn platypus_playtest() {
    use snake_game::game::{
        Front, PlatypusEngine, PlatypusFields, PlatypusSpecies,
        PlatypusStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged creek: a shallow channel down the
    // middle, moist vegetated banks beyond.
    // Founders of every stage seed along the
    // creek, the leaf-fall dusk gathering dives
    // and chews, eggs hatch one or two puggles,
    // standing still earns an electroreception
    // reading, sprinting splash-flees it to the
    // burrow for nothing, crowding a breeding
    // male through his spur telegraph earns the
    // jab, keeping company pays an escort, and
    // frost forces cold-water torpor.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                9..=12 => 2,
                8 | 13 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = PlatypusFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = PlatypusEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("platypus map | {row}");
    }
    println!(
        "platypus staged creek: state={} adults={} out={} diving={} chewing={} juvenile={} puggle={} nest={} forages={} steps={} creek={} dives={} chews={} peak_out={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.diving_count,
        engine.chewing_count,
        engine.juveniles,
        engine.puggles,
        engine.nests,
        engine.forages,
        engine.steps,
        engine.creek_calls,
        engine.dives,
        engine.chews,
        engine.peak_foraging,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.creek_calls > 0);
    assert!(engine.dives > 0);
    // Eggs hatch one or two puggles, never
    // quadruplets.
    let mut nesting = PlatypusEngine::default();
    nesting.reset(42, 40, 20);
    nesting.ensure(42, 40, 20);
    nesting.add(
        Point { x: 15, y: 10 },
        PlatypusSpecies::Chestnut,
        PlatypusStage::Eggs,
    );
    nesting.population[0].age = 599;
    for _ in 0..5 {
        nesting.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "platypus staged hatching: hatched={} puggles={} (one or two, never quadruplets)",
        nesting.hatched, nesting.puggles,
    );
    assert!((1..=2).contains(&nesting.hatched));
    assert!((1..=2).contains(&nesting.puggles));
    // Electroreception: stand quietly still
    // three cells from a diving adult and the
    // reading pays; the pouch fills meanwhile.
    let mut reading = PlatypusEngine::default();
    reading.reset(42, 40, 20);
    reading.ensure(42, 40, 20);
    reading.add_sexed(
        Point { x: 10, y: 10 },
        PlatypusSpecies::Golden,
        PlatypusStage::Adult,
        false,
    );
    reading.population[0].diving = 300;
    let still = Point { x: 13, y: 10 };
    for _ in 0..120 {
        reading.on_tick(
            still,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if reading.readings > 0 {
            break;
        }
    }
    println!(
        "platypus staged reading: readings={} reading_pts={} pouch={} state={} rank={}",
        reading.readings,
        reading.reading_points,
        reading.population[0].pouch,
        reading.display_state(),
        reading.rank(),
    );
    assert!(reading.readings > 0);
    assert!(reading.reading_points > 0);
    // Moving resets the reading: pace back and
    // forth beside a diving adult and nothing
    // is read.
    let mut pacing = PlatypusEngine::default();
    pacing.reset(42, 40, 20);
    pacing.ensure(42, 40, 20);
    pacing.add_sexed(
        Point { x: 10, y: 10 },
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
        false,
    );
    pacing.population[0].diving = 600;
    for tick in 0..200 {
        let head = if tick % 2 == 0 {
            Point { x: 13, y: 10 }
        } else {
            Point { x: 14, y: 10 }
        };
        pacing.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "platypus staged pacing: readings={} (moving resets the field)",
        pacing.readings,
    );
    assert_eq!(pacing.readings, 0);
    // Sprinting close splash-flees a female to
    // the burrow and pays nothing.
    let mut fleeing = PlatypusEngine::default();
    fleeing.reset(42, 40, 20);
    fleeing.ensure(42, 40, 20);
    fleeing.add_sexed(
        Point { x: 10, y: 10 },
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
        false,
    );
    fleeing.on_tick(
        Point { x: 12, y: 10 },
        true,
        SunPhase::Dusk,
        Front::LeafFall,
        &fields,
    );
    let fled = fleeing.fleeing_count;
    for _ in 0..80 {
        fleeing.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "platypus staged splash-flee: fleeing={} splash_flees={} burrowed={} hidden={} readings={} (sprinting through pays nothing)",
        fled,
        fleeing.splash_flees,
        fleeing.burrowed,
        fleeing.hidden_count,
        fleeing.readings,
    );
    assert!(fled > 0);
    assert!(fleeing.burrowed > 0);
    assert_eq!(fleeing.readings, 0);
    // The spur: crowd a breeding male and he
    // telegraphs instead of fleeing; keep
    // crowding and the jab lands. Backing off
    // in time lowers it.
    let mut spur = PlatypusEngine::default();
    spur.reset(42, 40, 20);
    spur.ensure(42, 40, 20);
    spur.add(
        Point { x: 10, y: 10 },
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
    );
    assert!(spur.breeding_season());
    for _ in 0..40 {
        spur.on_tick(
            Point { x: 11, y: 10 },
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if spur.jabs > 0 {
            break;
        }
    }
    println!(
        "platypus staged spur: telegraphs={} jabs={} state={}",
        spur.telegraphs,
        spur.jabs,
        spur.display_state(),
    );
    assert!(spur.telegraphs > 0);
    assert!(spur.jabs > 0);
    let mut backed_off = PlatypusEngine::default();
    backed_off.reset(42, 40, 20);
    backed_off.ensure(42, 40, 20);
    backed_off.add(
        Point { x: 10, y: 10 },
        PlatypusSpecies::Chestnut,
        PlatypusStage::Adult,
    );
    for _ in 0..5 {
        backed_off.on_tick(
            Point { x: 11, y: 10 },
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    for _ in 0..60 {
        backed_off.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "platypus staged back-off: telegraphs={} jabs={} (backing off lowers the spur)",
        backed_off.telegraphs, backed_off.jabs,
    );
    assert!(backed_off.telegraphs > 0);
    assert_eq!(backed_off.jabs, 0);
    // Escort: keep quiet company four cells
    // from an out adult along the bank.
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == PlatypusStage::Adult
                    && o.hidden == 0
                    && o.fleeing == 0
            })
            .map(|o| Point {
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
        if engine.escorts > 0 {
            break;
        }
    }
    println!(
        "platypus staged escort: escorts={} escort_pts={} state={}",
        engine.escorts,
        engine.escort_points,
        engine.display_state(),
    );
    assert!(engine.escorts > 0);
    // Frost torpor and the long recovery.
    let mut cold = PlatypusEngine::default();
    cold.reset(42, 40, 20);
    cold.ensure(42, 40, 20);
    for _ in 0..60 {
        cold.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    for _ in 0..30 {
        cold.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "platypus staged torpor: torpors={} state={} out={} recovery={}",
        cold.torpors,
        cold.display_state(),
        cold.foraging,
        cold.torpor_recovery,
    );
    assert!(cold.torpor_recovery > 0);
    for _ in 0..120 {
        cold.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "platypus staged recovery: torpor_recovery={} activity={} out={} state={} rank={}",
        cold.torpor_recovery,
        cold.activity,
        cold.foraging,
        cold.display_state(),
        cold.rank(),
    );
    assert!(cold.activity <= 100);
}

fn armadillo_playtest() {
    use snake_game::game::{
        Front, ArmadilloEngine, ArmadilloFields,
        ArmadilloSpecies, ArmadilloStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged night ground: a pond in the west,
    // moist cover beyond. Founders of every
    // stage seed from the digging ground, the
    // leaf-fall night roll shuffles and digs,
    // quadruplet pups stay by the burrow,
    // sprinting close makes an adult leap
    // straight up, crowding through the grace
    // window rolls it shut, a quiet wait at
    // respectful distance pays respect when it
    // unrolls, keeping company pays an escort,
    // sprinting through pays nothing, frost
    // forces deep torpor with long recovery.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = match x {
                0..=6 => 3,
                7 => 1,
                _ => 0,
            };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = ArmadilloFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = ArmadilloEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("armadillo map | {row}");
    }
    println!(
        "armadillo staged roll: state={} adults={} out={} rolled={} digging={} juvenile={} pup={} den={} forages={} steps={} rolls={} digs={} peak_out={} track_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.rolled_count,
        engine.digging_count,
        engine.juveniles,
        engine.pups,
        engine.dens,
        engine.forages,
        engine.steps,
        engine.rolls,
        engine.digs,
        engine.peak_foraging,
        engine.track_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.rolls > 0);
    // Witnessed maturation beside the head, on
    // a fresh engine: the staged roll above
    // is already at the adult cap, so a juvenile
    // added there queues behind the resident
    // juveniles and may never mature in window.
    let mut maturing = ArmadilloEngine::default();
    maturing.reset(42, 40, 20);
    maturing.ensure(42, 40, 20);
    for _ in 0..60 {
        maturing.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    maturing.add(
        Point { x: 20, y: 10 },
        ArmadilloSpecies::PinkFairy,
        ArmadilloStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = maturing
            .population
            .iter()
            .find(|o| {
                o.species == ArmadilloSpecies::PinkFairy
                    && o.stage == ArmadilloStage::Juvenile
            })
            .map(|o| o.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        maturing.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if maturing.witnessed > 0 {
            break;
        }
    }
    println!(
        "armadillo staged maturation: matured={} witnessed={} born={} weaned={}",
        maturing.matured, maturing.witnessed, maturing.born,
        maturing.weaned,
    );
    assert!(maturing.witnessed > 0);
    // Escort: keep quiet company four cells
    // from an out adult until it pays. Follow
    // whichever adult is out and unrolled,
    // from whichever side has room.
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == ArmadilloStage::Adult && o.rolled == 0
            })
            .map(|o| Point {
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.escorts > 0 {
            break;
        }
    }
    println!(
        "armadillo staged escort: escorts={} escort_pts={} state={}",
        engine.escorts, engine.escort_points,
        engine.display_state(),
    );
    assert!(engine.escorts > 0);
    // Leap: sprint at an adult and it leaps
    // straight up instead of fleeing; keep
    // crowding through the grace window and it
    // rolls shut; sprinting through pays no
    // respect.
    let respects_before = engine.respects;
    for _ in 0..2_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == ArmadilloStage::Adult
                    && o.startle_cooldown == 0
            })
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.leaping_count > 0 {
            break;
        }
    }
    println!(
        "armadillo staged leap: leaps={} startled={} leaping={} state={}",
        engine.leaps, engine.startled,
        engine.leaping_count, engine.display_state(),
    );
    assert!(engine.leaping_count > 0);
    for _ in 0..120 {
        let pos = engine
            .population
            .iter()
            .find(|o| o.leaping > 0 || o.rolled > 0)
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            pos,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.rolls_closed > 0 {
            break;
        }
    }
    println!(
        "armadillo staged rolled shut: rolls_closed={} rolled={} burrow_cells={} respects={} (crowding through the grace window rolls it shut, pays nothing)",
        engine.rolls_closed, engine.rolled_count, engine.burrow_cells, engine.respects,
    );
    assert!(engine.rolls_closed > 0);
    assert_eq!(engine.respects, respects_before);
    // Respect: leap-and-roll another adult by
    // crowding through its grace window, then
    // wait quietly four cells away until it
    // unrolls and manners pay.
    for _ in 0..4_000 {
        let target = engine
            .population
            .iter()
            .find(|o| {
                o.stage == ArmadilloStage::Adult
                    && o.startle_cooldown == 0
                    && o.rolled == 0
            })
            .map(|o| o.pos)
            .unwrap_or(far);
        engine.on_tick(
            target,
            true,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.rolled_count > 0 {
            break;
        }
    }
    assert!(engine.rolled_count > 0);
    for _ in 0..600 {
        let target = engine
            .population
            .iter()
            .find(|o| o.rolled > 0)
            .map(|o| Point {
                x: if o.pos.x > 20 {
                    o.pos.x.saturating_sub(4).max(1)
                } else {
                    o.pos.x.saturating_add(4).min(38)
                },
                y: o.pos.y,
            })
            .unwrap_or(far);
        engine.on_tick(
            target,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.respects > respects_before {
            break;
        }
    }
    println!(
        "armadillo staged respect: respects={} respect_pts={} unrollings={} rank={}",
        engine.respects, engine.respect_points,
        engine.unrollings, engine.rank(),
    );
    assert!(engine.respects > respects_before);
    // Bark digging leaves diged cells behind.
    for _ in 0..4_000 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
        if engine.digs > 0 && engine.track_cells > 0 {
            break;
        }
    }
    println!(
        "armadillo staged dig: digs={} digging={} burrow_cells={} track_cells={} state={}",
        engine.digs, engine.digging_count, engine.burrow_cells,
        engine.track_cells, engine.display_state(),
    );
    assert!(engine.digs > 0);
    // Frost: torpor.
    for _ in 0..50 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Frost,
            &fields,
        );
    }
    println!(
        "armadillo staged torpor: torpors={} state={} out={} rank={}",
        engine.torpors,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.torpors > 0);
    // Recovery outlasts the frost: a kind night
    // right after still finds them in deep
    // burrows, activity suppressed.
    for _ in 0..50 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::LeafFall,
            &fields,
        );
    }
    println!(
        "armadillo staged recovery: torpor_recovery={} activity={} out={} state={}",
        engine.torpor_recovery, engine.activity,
        engine.foraging, engine.display_state(),
    );
    assert!(engine.torpor_recovery > 0);
    assert!(engine.activity < 300);
}


fn hedgehog_playtest() {
    use snake_game::game::{
        Front, HedgehogEngine, HedgehogFields, HedgehogSpecies,
        HedgehogStage, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged leaf-litter meadow: a pond in the west, dense
    // flora beyond. Founders of every stage seed
    // from the foraging ground, the leaf-fall night
    // ramble forages into a snuffle, quiet
    // company keeps a amble, sprinting startles
    // spines shut, and frost seals what is left.
    // Before the Hedgehog Engine nothing loved the
    // rain and nothing moved slowly on purpose.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![7u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let worm = vec![6u8; 40 * 20];
    let fields = HedgehogFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
        worm: &worm,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = HedgehogEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Season::Autumn,
            Front::LeafFall,
            &[],
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("hedgehog map | {row}");
    }
    println!(
        "hedgehog staged ramble: state={} adults={} foraging={} curled={} juvenile={} hoglet={} nest={} forages={} steps={} snuffles={} peak_foraging={} rustle_cells={} habitat={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.foraging,
        engine.curled_count,
        engine.juveniles,
        engine.hoglets,
        engine.nests,
        engine.forages,
        engine.steps,
        engine.snuffles,
        engine.peak_foraging,
        engine.rustle_cells,
        engine.habitat_cells,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.foraging > 0);
    assert!(engine.snuffles > 0);
    assert!(engine.rustle_cells > 0);
    // Witnessed maturation beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        HedgehogSpecies::Brandts,
        HedgehogStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == HedgehogSpecies::Brandts)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Season::Autumn,
            Front::LeafFall,
            &[],
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "hedgehog staged maturation: matured={} witnessed={} born={} spined={}",
        engine.matured, engine.witnessed, engine.born,
        engine.spined,
    );
    assert!(engine.witnessed > 0);
    // Quiet company keeps a amble.
    let ambles_before = engine.ambles;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == HedgehogStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Season::Autumn,
            Front::LeafFall,
            &[],
            &fields,
        );
        if engine.ambles > ambles_before {
            break;
        }
    }
    println!(
        "hedgehog staged amble: ambles={} points={} snuffles={} rank={}",
        engine.ambles,
        engine.amble_points,
        engine.snuffles,
        engine.rank(),
    );
    assert!(engine.ambles > 0);
    // Sprinting startles; frost seals.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == HedgehogStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Season::Autumn,
            Front::LeafFall,
            &[],
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Frost,
            &[],
            &fields,
        );
    }
    println!(
        "hedgehog staged curl/sealing: curls={} curled_up={} hibernations={} state={} foraging={} rank={}",
        engine.curls,
        engine.curled_up,
        engine.hibernations,
        engine.display_state(),
        engine.foraging,
        engine.rank(),
    );
    assert!(engine.curls > 0);
    assert_eq!(engine.display_state(), "hibernating");

    // Resident layer: the hedgerow household over a
    // full year — spring mate and courtship, summer
    // hoglet train, autumn fattening and dispersal,
    // winter hibernation with a mild wake, verbs.
    let mut hog = HedgehogEngine::default();
    hog.reset(42, 40, 20);
    hog.ensure(42, 40, 20);
    let tick = |hog: &mut HedgehogEngine,
                ticks: u32,
                head: Point,
                phase: SunPhase,
                season: Season,
                front: Front,
                threats: &[Point]| {
        for _ in 0..ticks {
            hog.on_tick(
                head, false, phase, season, front, threats,
                &fields,
            );
        }
    };
    tick(&mut hog, 10, far, SunPhase::Dusk, Season::Spring,
         Front::Clear, &[]);
    assert!(hog.founded);
    assert_eq!(hog.grounds.len(), 6);
    for kind in 0..6u8 {
        assert_eq!(hog.grounds_of_kind(kind), 1);
    }
    println!(
        "hedgehog resident founded: nest=({},{}) day=({},{}) grounds={:?} kinds={:?} fat={}",
        hog.nest_site.x, hog.nest_site.y, hog.day_nest.x,
        hog.day_nest.y, hog.grounds, hog.ground_kinds, hog.fat,
    );
    // Spring nights: courtship + foraging round.
    for _ in 0..40 {
        tick(&mut hog, 50, far, SunPhase::Dawn, Season::Spring,
             Front::Clear, &[]);
        tick(&mut hog, 200, far, SunPhase::Night, Season::Spring,
             Front::Rain, &[]);
    }
    println!(
        "hedgehog resident spring: state={} catches={} slug={} worm={} anointings={} courtships={} fat={} visits={}",
        hog.resident_state.tag(), hog.resident_catches,
        hog.slug_catches, hog.worm_catches, hog.anointings,
        hog.courtships, hog.fat, hog.ground_visits,
    );
    assert!(hog.resident_catches > 0);
    assert!(hog.anointings > 0);
    // Summer: hoglet train, witnessed from the ring.
    tick(&mut hog, 5, far, SunPhase::Night, Season::Summer,
         Front::Clear, &[]);
    assert_eq!(hog.hoglet_count(), 3);
    for _ in 0..3_000 {
        let pos = hog.resident_pos();
        let head = Point {
            x: pos.x.saturating_add(5).min(38),
            y: pos.y,
        };
        hog.on_tick(head, false, SunPhase::Night, Season::Summer,
                    Front::Clear, &[], &fields);
        if hog.train_witnesses > 0 {
            break;
        }
    }
    println!(
        "hedgehog resident summer: hoglets={} trains={} train_wit={} catches={} fat={}",
        hog.hoglet_count(), hog.hoglet_trains,
        hog.train_witnesses, hog.resident_catches, hog.fat,
    );
    assert!(hog.hoglet_trains > 0);
    // Autumn fattening, then winter hibernation.
    tick(&mut hog, 4_000, far, SunPhase::Night, Season::Autumn,
         Front::LeafFall, &[]);
    let autumn_fat = hog.fat;
    tick(&mut hog, 3_000, far, SunPhase::Night, Season::Winter,
         Front::Snowfall, &[]);
    println!(
        "hedgehog resident autumn/winter: autumn_fat={} winter_fat={} state={} dispersals={} open={}",
        autumn_fat, hog.fat, hog.resident_state.tag(),
        hog.dispersals, hog.open_grounds,
    );
    assert!(hog.dispersals > 0);
    // Mild winter wake + storm shelter + curl defence.
    tick(&mut hog, 2_500, far, SunPhase::Night, Season::Winter,
         Front::Clear, &[]);
    tick(&mut hog, 300, far, SunPhase::Night, Season::Spring,
         Front::Storm, &[]);
    let pos = hog.resident_pos();
    let threat = [Point { x: pos.x.saturating_add(2), y: pos.y }];
    let watch = Point {
        x: pos.x.saturating_add(6).min(38),
        y: pos.y,
    };
    tick(&mut hog, 5, watch, SunPhase::Night, Season::Spring,
         Front::Clear, &threat);
    println!(
        "hedgehog resident wake/storm/curl: wakes={} shelters={} emergences={} curl_def={} curl_wit={} state={} fat={} rank={} hud={:?}",
        hog.hibernation_wakes, hog.shelters, hog.emergences,
        hog.curl_defences, hog.curl_witnesses,
        hog.resident_state.tag(), hog.fat, hog.rank(),
        hog.hud_label(),
    );
    assert!(hog.shelters > 0);
    assert!(hog.curl_defences > 0);
    // Verbs: sign read, run follow, ground tour.
    let sign_cell = Point { x: 20, y: 10 };
    hog.set_sign(sign_cell, 9);
    tick(&mut hog, 40, sign_cell, SunPhase::Night,
         Season::Spring, Front::Clear, &[]);
    for x in 10..22u16 {
        hog.set_run(Point { x, y: 15 }, 8);
    }
    for x in 10..22u16 {
        hog.on_tick(Point { x, y: 15 }, false, SunPhase::Night,
                    Season::Spring, Front::Clear, &[], &fields);
    }
    hog.on_tick(Point { x: 22, y: 16 }, false, SunPhase::Night,
                Season::Spring, Front::Clear, &[], &fields);
    let grounds = hog.grounds.clone();
    for ground in grounds {
        hog.on_tick(ground, false, SunPhase::Night,
                    Season::Spring, Front::Clear, &[], &fields);
    }
    println!(
        "hedgehog resident verbs: sign_reads={} run_follows={} run_pts={} tours={} rank={}",
        hog.sign_reads, hog.run_follows, hog.run_points,
        hog.tours, hog.rank(),
    );
    assert!(hog.sign_reads > 0);
    assert!(hog.run_follows > 0);
    assert!(hog.tours > 0);
}

fn cricket_playtest() {
    use snake_game::game::{
        CricketEngine, CricketFields, CricketSpecies, CricketStage,
        Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged warm-grass meadow: a pond in the west,
    // dry flora beyond. Founders of every stage seed
    // from the singing ground, the heatwave-night
    // chorus sings, quiet company listens, sprinting
    // hushes the song, and frost silences what is
    // left. Before the Cricket Engine nothing sang
    // at dusk and nothing hushed when rushed.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![4u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = CricketFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = CricketEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| engine.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("cricket map | {row}");
    }
    println!(
        "cricket staged chorus: state={} adults={} singing={} hushed={} juvenile={} nymph={} egg={} chirps={} hops={} choruses={} peak_singing={} song_cells={} habitat={} chirps_per_minute={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.singing,
        engine.hushed_count,
        engine.juveniles,
        engine.nymphs,
        engine.eggs,
        engine.chirps,
        engine.steps,
        engine.choruses,
        engine.peak_singing,
        engine.song_cells,
        engine.habitat_cells,
        engine.chirps_per_minute,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.singing > 0);
    assert!(engine.choruses > 0);
    assert!(engine.song_cells > 0);
    // Witnessed first song beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        CricketSpecies::Jerusalem,
        CricketStage::Juvenile,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == CricketSpecies::Jerusalem)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "cricket staged maturation: matured={} witnessed={} hatched={} molted={}",
        engine.matured, engine.witnessed, engine.born,
        engine.molted,
    );
    assert!(engine.witnessed > 0);
    // Quiet company listens.
    let listens_before = engine.listens;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == CricketStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields,
        );
        if engine.listens > listens_before {
            break;
        }
    }
    println!(
        "cricket staged listen: listens={} points={} choruses={} rank={}",
        engine.listens,
        engine.listen_points,
        engine.choruses,
        engine.rank(),
    );
    assert!(engine.listens > 0);
    // Sprinting hushes; frost silences.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == CricketStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::Heatwave,
            26_000,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Frost,
            -2_000,
            &fields,
        );
    }
    println!(
        "cricket staged hush/silence: hushes={} hushed_up={} silences={} state={} singing={} rank={}",
        engine.hushes,
        engine.hushed_up,
        engine.silences,
        engine.display_state(),
        engine.singing,
        engine.rank(),
    );
    assert!(engine.hushes > 0);
    assert_eq!(engine.display_state(), "silent");
}



#[expect(
    clippy::too_many_lines,
    reason = "staged beaver scenario, printed in full"
)]
fn beaver_playtest() {
    use snake_game::game::{
        BeaverEngine, BeaverFields, Front,
    };
    use snake_game::snake::Point;
    // Staged pond: a 24x8 sheet of depth-2 water
    // with flora on every bank. The colony founds
    // a lodge, gnaws, hauls, and raises its dam
    // segment by segment; the pond rises and the
    // low banks flood; a storm surge breaches the
    // line and the colony repairs it; then a dry
    // bridge crossing and a tail-slap. Before the
    // Beaver Engine this water was scenery that
    // nothing on the board could change.
    let (w, h) = (40usize, 20usize);
    let mut depth = vec![0u8; w * h];
    for y in 6..14 {
        for x in 8..32 {
            depth[y * w + x] = 2;
        }
    }
    let flora = vec![6u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![5u8; w * h];
    let fields = BeaverFields {
        depth: &depth,
        flora: &flora,
        flame: &flame,
        level: &level,
    };
    let mut engine = BeaverEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let shore = Point { x: 2, y: 2 };
    for _ in 0..900 {
        engine.on_tick(
            shore, false, Front::Clear, 1, 0, &[], fields,
        );
    }
    for y in 4..16u16 {
        let row: String = (5..35u16)
            .map(|x| {
                let point = Point { x, y };
                let dam = engine.dam_at(point);
                if engine.is_lodge(point) {
                    'L'
                } else if dam > 0 {
                    char::from_digit(u32::from(dam), 10)
                        .unwrap_or('#')
                } else if engine.wetland_at(point) >= 2 {
                    '~'
                } else if depth[usize::from(y) * w
                    + usize::from(x)]
                    > 0
                {
                    '.'
                } else {
                    ' '
                }
            })
            .collect();
        println!("beaver map | {row}");
    }
    println!(
        "beaver staged build: state={} lodge={:?} colony={}A/{}Y/{}K dam={}/{} completeness={} mean_tenths={} pond={} wetland={} trees={} logs_hauled={} segments={} dam_completions={} hud={:?}",
        engine.state.name(),
        engine.lodge,
        engine.adults,
        engine.yearlings,
        engine.kits,
        engine.complete_segments,
        engine.planned_segments,
        engine.completeness_permille(),
        engine.mean_height_tenths(),
        engine.pond_level,
        engine.wetland_cells,
        engine.trees_gnawed,
        engine.logs_hauled,
        engine.segments_completed,
        engine.dam_completions,
        engine.hud_label(),
    );
    assert!(engine.founded);
    assert_eq!(
        engine.complete_segments, engine.planned_segments
    );
    assert!(engine.pond_level >= 4);
    assert!(engine.wetland_cells > 0);
    // Storm surge: pressure tears the weakest
    // complete segment down into a breach.
    for _ in 0..200 {
        engine.on_tick(
            shore, false, Front::Storm, 3, 0, &[], fields,
        );
    }
    println!(
        "beaver staged breach: pressure={} breaches={} dam={}/{} pond={} state={}",
        engine.pressure,
        engine.breaches,
        engine.complete_segments,
        engine.planned_segments,
        engine.pond_level,
        engine.state.name(),
    );
    assert!(engine.breaches >= 1);
    // Calm weather: repair jumps the queue and
    // the line stands complete again.
    for _ in 0..400 {
        engine.on_tick(
            shore, false, Front::Clear, 1, 0, &[], fields,
        );
    }
    println!(
        "beaver staged repair: repairs={} dam={}/{} pond={} wetland={} state={}",
        engine.repairs,
        engine.complete_segments,
        engine.planned_segments,
        engine.pond_level,
        engine.wetland_cells,
        engine.state.name(),
    );
    assert!(engine.repairs >= 1);
    assert_eq!(
        engine.complete_segments, engine.planned_segments
    );
    // Stillness in the ring beyond the alarm.
    let lodge = engine.lodge;
    let quiet = if lodge.x < 20 {
        Point { x: lodge.x + 5, y: lodge.y }
    } else {
        Point { x: lodge.x - 5, y: lodge.y }
    };
    for _ in 0..60 {
        engine.on_tick(
            quiet, false, Front::Clear, 1, 0, &[], fields,
        );
    }
    println!(
        "beaver staged stillness: stillnesses={} stillness_pts={} alarms={}",
        engine.stillnesses,
        engine.stillness_points,
        engine.alarms,
    );
    assert!(engine.stillnesses >= 1);
    // Dry bridge crossing along the completed dam.
    let plan = engine.plan.clone();
    for point in plan {
        engine.on_tick(
            point, false, Front::Clear, 1, 0, &[], fields,
        );
    }
    engine.on_tick(
        shore, false, Front::Clear, 1, 0, &[], fields,
    );
    println!(
        "beaver staged crossing: crossings={} crossing_pts={} witnessed={} witness_pts={}",
        engine.crossings,
        engine.crossing_points,
        engine.witnessed,
        engine.witness_points,
    );
    assert!(engine.crossings >= 1);
    // Tail-slap: the head at the lodge dives the
    // colony and building pauses.
    engine.on_tick(
        lodge, false, Front::Clear, 1, 0, &[], fields,
    );
    println!(
        "beaver staged alarm: alarms={} hidden={} state={} rank={}",
        engine.alarms,
        engine.is_hidden(),
        engine.state.name(),
        engine.rank(),
    );
    assert!(engine.alarms >= 1);
    assert!(engine.is_hidden());
}

#[expect(
    clippy::too_many_lines,
    reason = "staged frost scenario, printed in full"
)]
fn frost_playtest() {
    use snake_game::game::{
        Front, FrostEngine, FrostFields, Season,
    };
    use snake_game::snake::{Direction, Point};
    // Staged pond: a 24x8 sheet of depth-2 water
    // under a winter frost front, then a glide
    // crossing with a lagged turn, a sprinting
    // heavyweight on thin ice, the hole refreezing,
    // and a summer heatwave thaw. Before the Frost
    // Engine this pond was swimmable in every
    // season and turns never lagged anywhere.
    let (w, h) = (40usize, 20usize);
    let mut depth = vec![0u8; w * h];
    for y in 6..14 {
        for x in 8..32 {
            depth[y * w + x] = 2;
        }
    }
    let sun = vec![90u8; w * h];
    let dew_frost = vec![3u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![5u8; w * h];
    let fields = FrostFields {
        depth: &depth,
        sun: &sun,
        dew_frost: &dew_frost,
        flame: &flame,
        level: &level,
    };
    let mut engine = FrostEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let shore = Point { x: 2, y: 2 };
    for _ in 0..160 {
        engine.on_tick(
            shore,
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            fields,
        );
    }
    for y in 5..15u16 {
        let row: String = (6..34u16)
            .map(|x| {
                let t = engine.thickness_at(Point { x, y });
                if t > 0 {
                    char::from_digit(u32::from(t), 10)
                        .unwrap_or('#')
                } else if engine.rime_at(Point { x, y }) >= 2 {
                    '*'
                } else {
                    '.'
                }
            })
            .collect();
        println!("frost map | {row}");
    }
    println!(
        "frost staged freeze: state={} ice={}/{} coverage={} mean_tenths={} thin={} thick={} rime={} mean_skin={} freeze_overs={} hud={:?}",
        engine.state.name(),
        engine.ice_cells,
        engine.water_cells,
        engine.coverage_permille(),
        engine.mean_thickness_tenths(),
        engine.thin_cells,
        engine.thick_cells,
        engine.rime_cells,
        engine.mean_skin_milli,
        engine.freeze_overs,
        engine.hud_label(),
    );
    assert!(engine.ice_cells >= 150);
    assert_eq!(engine.freeze_overs, 1);
    // Glide crossing, west shore to east shore,
    // with the first turn at speed lagged.
    let mut lagged = false;
    for x in 8..=32u16 {
        let head = Point { x, y: 10 };
        engine.on_tick(
            head,
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            fields,
        );
        if x == 14 {
            lagged = engine.try_slide_lag(
                head,
                Direction::Right,
                Direction::Up,
            );
            assert!(!engine.try_slide_lag(
                head,
                Direction::Right,
                Direction::Up,
            ));
        }
    }
    println!(
        "frost staged crossing: lagged={} slide_lags={} crossings={} crossing_pts={} best_glide={} breakthroughs={}",
        lagged,
        engine.slide_lags,
        engine.crossings,
        engine.crossing_points,
        engine.best_glide,
        engine.breakthroughs,
    );
    assert!(lagged);
    assert_eq!(engine.crossings, 1);
    assert_eq!(engine.breakthroughs, 0);
    // Thin ice, sprinting heavyweight: creak, then
    // through.
    let thin = Point { x: 20, y: 7 };
    engine.set_ice(thin, 2);
    for _ in 0..4 {
        engine.on_tick(
            thin,
            Direction::Right,
            true,
            40,
            Season::Winter,
            Front::Frost,
            2,
            fields,
        );
    }
    println!(
        "frost staged breakthrough: creaks={} breakthroughs={} hole={} thickness={}",
        engine.creaks,
        engine.breakthroughs,
        engine.hole_at(thin),
        engine.thickness_at(thin),
    );
    assert_eq!(engine.breakthroughs, 1);
    assert!(engine.hole_at(thin));
    // The hole refreezes until it bears again.
    for _ in 0..260 {
        engine.on_tick(
            shore,
            Direction::Right,
            false,
            12,
            Season::Winter,
            Front::Frost,
            2,
            fields,
        );
    }
    println!(
        "frost staged refreeze: refreezes={} hole={} thickness={} state={}",
        engine.refreezes,
        engine.hole_at(thin),
        engine.thickness_at(thin),
        engine.state.name(),
    );
    assert!(engine.refreezes >= 1);
    assert!(!engine.hole_at(thin));
    // Summer heatwave: the pond gives the ice back.
    let hot_sun = vec![255u8; w * h];
    let no_dew = vec![0u8; w * h];
    let hot_fields = FrostFields {
        depth: &depth,
        sun: &hot_sun,
        dew_frost: &no_dew,
        flame: &flame,
        level: &level,
    };
    for _ in 0..220 {
        engine.on_tick(
            shore,
            Direction::Right,
            false,
            12,
            Season::Summer,
            Front::Heatwave,
            3,
            hot_fields,
        );
    }
    println!(
        "frost staged thaw: state={} ice={} peak_ice={} thaws={} mean_skin={} rank={}",
        engine.state.name(),
        engine.ice_cells,
        engine.peak_ice_cells,
        engine.thaws,
        engine.mean_skin_milli,
        engine.rank(),
    );
    assert!(engine.thaws >= 1);
    assert!(engine.ice_cells * 2 < engine.peak_ice_cells);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged trophic scenario, printed in full"
)]
fn trophic_playtest() {
    use snake_game::game::{
        TrophicCensus, TrophicEngine, TrophicGroup,
        TrophicLevel, TrophicSighting,
    };
    use snake_game::snake::Point;
    // Staged web: a whole meadow census (every
    // group present, pyramid near its ideals) with
    // every level meeting at one hotspot, then a
    // felled flora, a thin fragile web, and the
    // recovery. Before the Trophic Engine the
    // sixteen living subsystems each reported
    // alone and the web they form was invisible.
    let meadow = |flora: u32| {
        let mut census = TrophicCensus::default();
        let rows = [
            (TrophicGroup::Flora, flora, flora / 2),
            (TrophicGroup::Pollinator, 6, 6),
            (TrophicGroup::Butterfly, 5, 4),
            (TrophicGroup::Cricket, 6, 3),
            (TrophicGroup::Snail, 6, 2),
            (TrophicGroup::Rabbit, 6, 5),
            (TrophicGroup::Deer, 5, 2),
            (TrophicGroup::Frog, 5, 2),
            (TrophicGroup::Dragonfly, 6, 2),
            (TrophicGroup::Hedgehog, 5, 1),
            (TrophicGroup::Aviary, 6, 3),
            (TrophicGroup::Firefly, 4, 0),
            (TrophicGroup::Fox, 4, 1),
            (TrophicGroup::Owl, 4, 0),
            (TrophicGroup::Mycelium, 12, 3),
            (TrophicGroup::Decay, 8, 2),
        ];
        for (group, abundance, activity) in rows {
            census.abundance[group.index()] = abundance;
            census.activity[group.index()] = activity;
        }
        census
    };
    let meeting: Vec<TrophicSighting> = TrophicLevel::ALL
        .into_iter()
        .flat_map(|level| {
            (0..6u16).map(move |i| TrophicSighting {
                pos: Point {
                    x: 14 + i * 2,
                    y: 8 + (i % 3),
                },
                level,
            })
        })
        .collect();
    let far = Point { x: 39, y: 19 };
    let mut engine = TrophicEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..400 {
        engine.on_tick(far, false, meadow(80), &meeting);
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("trophic map | {row}");
    }
    println!(
        "trophic staged web: state={} balance={} mean={} trend={:+} diversity={}/16 active={} levels={:?} keystone={:?} drop={} hotspots={} harmonies={} harmony_pts={} hud={:?}",
        engine.state.name(),
        engine.balance,
        engine.mean_balance(),
        engine.trend,
        engine.diversity,
        engine.active_groups,
        engine.levels,
        engine.keystone.map_or("none", |g| g.name()),
        engine.keystone_drop,
        engine.hotspot_cells,
        engine.harmonies,
        engine.harmony_points,
        engine.hud_label(),
    );
    assert_eq!(engine.state.name(), "thriving");
    assert!(engine.harmonies >= 1);
    assert!(engine.hotspot_cells > 0);
    assert_eq!(engine.keystone, Some(TrophicGroup::Flora));
    // Sprinting through the meeting scatters it.
    let hotspot = Point { x: 16, y: 9 };
    for _ in 0..5 {
        engine.on_tick(hotspot, true, meadow(80), &meeting);
    }
    println!(
        "trophic staged disturbance: disturbances={} head_hotspot={}",
        engine.disturbances, engine.head_hotspot,
    );
    assert!(engine.disturbances >= 1);
    // Fell the flora: the keystone changes hands.
    for _ in 0..5 {
        engine.on_tick(far, false, meadow(0), &meeting);
    }
    println!(
        "trophic staged felled: state={} balance={} keystone={:?} shifts={}",
        engine.state.name(),
        engine.balance,
        engine.keystone.map_or("none", |g| g.name()),
        engine.keystone_shifts,
    );
    assert_ne!(engine.keystone, Some(TrophicGroup::Flora));
    assert!(engine.keystone_shifts >= 1);
    // A thin web warns fragile, then recovers.
    let mut thin = TrophicCensus::default();
    thin.abundance[TrophicGroup::Flora.index()] = 80;
    thin.activity[TrophicGroup::Flora.index()] = 10;
    thin.abundance[TrophicGroup::Rabbit.index()] = 6;
    thin.abundance[TrophicGroup::Deer.index()] = 5;
    thin.abundance[TrophicGroup::Cricket.index()] = 6;
    thin.abundance[TrophicGroup::Snail.index()] = 6;
    for _ in 0..400 {
        engine.on_tick(far, false, thin, &[]);
    }
    for _ in 0..10 {
        engine.on_tick(far, false, meadow(80), &meeting);
    }
    println!(
        "trophic staged fragile/recovery: fragile={} recoveries={} state={} balance={} rank={}",
        engine.fragile_episodes,
        engine.recoveries,
        engine.state.name(),
        engine.balance,
        engine.rank(),
    );
    assert_eq!(engine.fragile_episodes, 1);
    assert_eq!(engine.recoveries, 1);
}

fn rabbit_playtest() {
    use snake_game::game::{
        Front, RabbitEngine, RabbitFields, RabbitSpecies,
        RabbitStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged grazing turf: a pond in the west,
    // flora beyond, no foxes at first. Founders
    // of every stage seed from the turf, the
    // clear-dawn colony grazes and binkies, quiet
    // stillness is allowed, a full skulk hunting
    // brings thumps and freezes, sprinting bolts
    // the colony, and a storm sends everyone
    // underground. Before the Rabbit Engine the
    // foxes hunted nothing.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![4u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = RabbitFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = RabbitEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| engine.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("rabbit map | {row}");
    }
    println!(
        "rabbit staged colony: state={} adults={} grazing={} frozen={} youngster={} kit={} warren={} nibbles={} thumps={} binkies={} steps={} colonies={} peak_grazing={} lawn_cells={} habitat={} alarm={} ears={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.grazing,
        engine.frozen_count,
        engine.youngsters,
        engine.kits,
        engine.warren_kits,
        engine.nibbles,
        engine.thumps,
        engine.binkies,
        engine.steps,
        engine.colonies,
        engine.peak_grazing,
        engine.lawn_cells,
        engine.habitat_cells,
        engine.alarm_permille,
        engine.max_ears,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.grazing > 0);
    assert!(engine.colonies > 0);
    assert!(engine.binkies > 0);
    assert!(engine.lawn_cells > 0);
    // Witnessed joining beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        RabbitSpecies::Volcano,
        RabbitStage::Youngster,
    );
    for _ in 0..9_000 {
        let near = engine
            .population
            .iter()
            .find(|s| {
                s.species == RabbitSpecies::Volcano
                    && s.stage == RabbitStage::Youngster
            })
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "rabbit staged maturation: matured={} witnessed={} emerged={} dispersed={} ears={}",
        engine.matured, engine.witnessed, engine.emerged,
        engine.dispersed, engine.max_ears,
    );
    assert!(engine.witnessed > 0);
    // Quiet stillness is allowed.
    let stillnesses_before = engine.stillnesses;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == RabbitStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
        if engine.stillnesses > stillnesses_before {
            break;
        }
    }
    println!(
        "rabbit staged stillness: stillnesses={} points={} colonies={} rank={}",
        engine.stillnesses,
        engine.stillness_points,
        engine.colonies,
        engine.rank(),
    );
    assert!(engine.stillnesses > 0);
    // A full skulk hunting brings thumps and
    // freezes.
    let thumps_before = engine.thumps;
    for _ in 0..300 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Clear,
            6,
            &fields,
        );
    }
    println!(
        "rabbit staged alarm: alarm={} thumps={} freezes={} grazing={}",
        engine.alarm_permille, engine.thumps, engine.freezes,
        engine.grazing,
    );
    assert_eq!(engine.alarm_permille, 960);
    assert!(engine.thumps > thumps_before);
    assert!(engine.freezes > 0);
    // Sprinting bolts; storm sends everyone
    // underground.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == RabbitStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Storm,
            0,
            &fields,
        );
    }
    println!(
        "rabbit staged bolt/underground: bolts={} bolted_up={} undergrounds={} state={} grazing={} rank={}",
        engine.bolts,
        engine.bolted_up,
        engine.undergrounds,
        engine.display_state(),
        engine.grazing,
        engine.rank(),
    );
    assert!(engine.bolts > 0);
    assert_eq!(engine.display_state(), "underground");
}

fn fox_playtest() {
    use snake_game::game::{
        FoxEngine, FoxFields, FoxSpecies, FoxStage,
        Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged hunting edge: a pond in the west,
    // flora beyond, deer grazing thick. Founders
    // of every stage seed from the cover, the
    // clear-night skulk hunts and pounces, quiet
    // shadowing is allowed, sprinting bolts the
    // skulk, and a storm dens everyone up. Before
    // the Fox Engine nothing stalked the herd.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![4u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = FoxFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = FoxEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Clear,
            4,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| engine.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("fox map | {row}");
    }
    println!(
        "fox staged skulk: state={} adults={} hunting={} bolted={} youngster={} cub={} earth={} ear_pricks={} pounces={} catches={} cached={} steps={} skulks={} peak_hunting={} cache_cells={} habitat={} stalk={} brush={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.hunting,
        engine.bolted_count,
        engine.youngsters,
        engine.cubs,
        engine.earth_cubs,
        engine.ear_pricks,
        engine.pounces,
        engine.catches,
        engine.cached,
        engine.steps,
        engine.skulks,
        engine.peak_hunting,
        engine.cache_cells,
        engine.habitat_cells,
        engine.stalk_permille,
        engine.max_brush,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.hunting > 0);
    assert!(engine.skulks > 0);
    assert!(engine.pounces > 0);
    assert!(engine.cache_cells > 0);
    // Witnessed joining beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        FoxSpecies::Silver,
        FoxStage::Youngster,
    );
    for _ in 0..9_000 {
        let near = engine
            .population
            .iter()
            .find(|s| {
                s.species == FoxSpecies::Silver
                    && s.stage == FoxStage::Youngster
            })
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            4,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "fox staged maturation: matured={} witnessed={} emerged={} dispersed={} brush={}",
        engine.matured, engine.witnessed, engine.emerged,
        engine.dispersed, engine.max_brush,
    );
    assert!(engine.witnessed > 0);
    // Quiet shadowing is allowed.
    let shadows_before = engine.shadows;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == FoxStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            4,
            &fields,
        );
        if engine.shadows > shadows_before {
            break;
        }
    }
    println!(
        "fox staged shadow: shadows={} points={} skulks={} rank={}",
        engine.shadows,
        engine.shadow_points,
        engine.skulks,
        engine.rank(),
    );
    assert!(engine.shadows > 0);
    // Deer grazing thick sharpens the stalk.
    let ear_pricks_before = engine.ear_pricks;
    for _ in 0..300 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Clear,
            6,
            &fields,
        );
    }
    println!(
        "fox staged stalk: stalk={} ear_pricks={} hunting={}",
        engine.stalk_permille, engine.ear_pricks, engine.hunting,
    );
    assert_eq!(engine.stalk_permille, 996);
    assert!(engine.ear_pricks > ear_pricks_before);
    // Sprinting bolts; storm dens up.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == FoxStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::Clear,
            4,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Storm,
            0,
            &fields,
        );
    }
    println!(
        "fox staged bolt/denning: bolts={} bolted_up={} dennings={} state={} hunting={} rank={}",
        engine.bolts,
        engine.bolted_up,
        engine.dennings,
        engine.display_state(),
        engine.hunting,
        engine.rank(),
    );
    assert!(engine.bolts > 0);
    assert_eq!(engine.display_state(), "denned up");
}

fn deer_playtest() {
    use snake_game::game::{
        DeerEngine, DeerFields, DeerSpecies, DeerStage,
        Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged grazing meadow: a pond in the west,
    // flora beyond. Founders of every stage seed
    // from the cover, the clear-dawn herd grazes,
    // quiet company is kept, sprinting startles
    // the herd, and a storm beds everyone down.
    // Before the Deer Engine nothing grazed the
    // flora and no herd kept dawn hours.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![4u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = DeerFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = DeerEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| engine.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("deer map | {row}");
    }
    println!(
        "deer staged herd: state={} adults={} grazing={} startled={} yearling={} fawn={} hidden={} head_ups={} steps={} herds={} peak_grazing={} trail_cells={} habitat={} alert={} antlers={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.grazing,
        engine.startled_count,
        engine.yearlings,
        engine.fawns,
        engine.hidden_fawns,
        engine.head_ups,
        engine.steps,
        engine.herds,
        engine.peak_grazing,
        engine.trail_cells,
        engine.habitat_cells,
        engine.alert_permille,
        engine.max_antlers,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.grazing > 0);
    assert!(engine.herds > 0);
    assert!(engine.trail_cells > 0);
    // Witnessed joining beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        DeerSpecies::Red,
        DeerStage::Yearling,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == DeerSpecies::Red)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "deer staged maturation: matured={} witnessed={} risen={} at_heel={} antlers={}",
        engine.matured, engine.witnessed, engine.born,
        engine.at_heel, engine.max_antlers,
    );
    assert!(engine.witnessed > 0);
    // Quiet company is kept.
    let companies_before = engine.companies;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == DeerStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
        if engine.companies > companies_before {
            break;
        }
    }
    println!(
        "deer staged company: companies={} points={} herds={} rank={}",
        engine.companies,
        engine.company_points,
        engine.herds,
        engine.rank(),
    );
    assert!(engine.companies > 0);
    // Owls overhead raise alertness and head-ups.
    let head_ups_before = engine.head_ups;
    for _ in 0..300 {
        engine.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Clear,
            5,
            &fields,
        );
    }
    println!(
        "deer staged alert: alert={} head_ups={} grazing={}",
        engine.alert_permille, engine.head_ups, engine.grazing,
    );
    assert_eq!(engine.alert_permille, 1_000);
    assert!(engine.head_ups > head_ups_before);
    // Sprinting startles; storm beds down.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == DeerStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Dawn,
            Front::Clear,
            0,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Storm,
            0,
            &fields,
        );
    }
    println!(
        "deer staged startle/bedding: startles={} startled_up={} beddings={} state={} grazing={} rank={}",
        engine.startles,
        engine.startled_up,
        engine.beddings,
        engine.display_state(),
        engine.grazing,
        engine.rank(),
    );
    assert!(engine.startles > 0);
    assert_eq!(engine.display_state(), "bedded down");
}

fn owl_playtest() {
    use snake_game::game::{
        OwlEngine, OwlFields, OwlSpecies, OwlStage,
        Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged warm-grass meadow: a pond in the west,
    // dry flora beyond. Founders of every stage seed
    // from the hunting ground, the clear-night
    // parliament hunts, quiet company watches, sprinting
    // flushes the shadow, and frost silences what is
    // left. Before the Owl Engine nothing sang
    // at dusk and nothing flushed when rushed.
    let mut depth = vec![0u8; 40 * 20];
    for y in 0..20usize {
        for x in 0..40usize {
            depth[y * 40 + x] = if x < 8 { 3 } else { 0 };
        }
    }
    let density = vec![6u8; 40 * 20];
    let moisture = vec![4u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = OwlFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let mut engine = OwlEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    for _ in 0..900 {
        engine.on_tick(
            far,
            false,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| engine.glyph_at(Point { x, y }).unwrap_or(' '))
            .collect();
        println!("owl map | {row}");
    }
    println!(
        "owl staged parliament: state={} adults={} hunting={} flushed={} fledgling={} owlet={} egg={} stoops={} hops={} parliaments={} peak_hunting={} shadow_cells={} habitat={} hearing={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.hunting,
        engine.flushed_count,
        engine.fledglings,
        engine.owlets,
        engine.eggs,
        engine.stoops,
        engine.steps,
        engine.parliaments,
        engine.peak_hunting,
        engine.shadow_cells,
        engine.habitat_cells,
        engine.hearing_permille,
        engine.hud_label(),
    );
    assert!(engine.adults > 0);
    assert!(engine.hunting > 0);
    assert!(engine.parliaments > 0);
    assert!(engine.shadow_cells > 0);
    // Witnessed first shadow beside the head.
    engine.add(
        Point { x: 20, y: 10 },
        OwlSpecies::Eagle,
        OwlStage::Fledgling,
    );
    for _ in 0..4_000 {
        let near = engine
            .population
            .iter()
            .find(|s| s.species == OwlSpecies::Eagle)
            .map(|s| s.pos)
            .unwrap_or(Point { x: 21, y: 10 });
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields,
        );
        if engine.witnessed > 0 {
            break;
        }
    }
    println!(
        "owl staged maturation: matured={} witnessed={} hatched={} branched={}",
        engine.matured, engine.witnessed, engine.born,
        engine.branched,
    );
    assert!(engine.witnessed > 0);
    // Quiet company watches.
    let watches_before = engine.watches;
    for _ in 0..900 {
        let near = engine
            .population
            .iter()
            .find(|s| s.stage == OwlStage::Adult)
            .map(|s| s.pos)
            .unwrap_or(far);
        engine.on_tick(
            near,
            false,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields,
        );
        if engine.watches > watches_before {
            break;
        }
    }
    println!(
        "owl staged watch: watches={} points={} parliaments={} rank={}",
        engine.watches,
        engine.watch_points,
        engine.parliaments,
        engine.rank(),
    );
    assert!(engine.watches > 0);
    // Sprinting flushes; frost silences.
    let adult_pos = engine
        .population
        .iter()
        .find(|s| s.stage == OwlStage::Adult)
        .map(|s| s.pos)
        .unwrap_or(far);
    for _ in 0..5 {
        engine.on_tick(
            adult_pos,
            true,
            SunPhase::Night,
            Front::Clear,
            5,
            &fields,
        );
    }
    for _ in 0..30 {
        engine.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Storm,
            0,
            &fields,
        );
    }
    println!(
        "owl staged flush/silence: flushes={} flushed_up={} silences={} state={} hunting={} rank={}",
        engine.flushes,
        engine.flushed_up,
        engine.silences,
        engine.display_state(),
        engine.hunting,
        engine.rank(),
    );
    assert!(engine.flushes > 0);
    assert_eq!(engine.display_state(), "roosting");
}


fn chameleon_playtest() {
    use snake_game::game::{
        ChameleonEngine, ChameleonFields, ChameleonSpecies,
        ChameleonStage, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged canopy: dense flora everywhere.
    // Founders of every stage seed with their
    // perches and swarms, camouflage builds
    // with stillness and the shown colour
    // blends into the leaves, witnessing a
    // tongue strike from two cells off pays,
    // crowding flushes bright and pays
    // nothing, and frost forces cold torpor.
    let depth = vec![0u8; 40 * 20];
    let density = vec![7u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = ChameleonFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let day = |engine: &mut ChameleonEngine,
               head: Point,
               sprinting: bool,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(
                head,
                sprinting,
                SunPhase::Day,
                Front::Bloom,
                &fields,
            );
        }
    };
    let mut engine = ChameleonEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    day(&mut engine, far, false, 600);
    // ASCII canopy map: glyphs over bare ground.
    println!("  chameleon canopy map (seed 42, bloom day):");
    for y in 1..19u16 {
        let mut row = String::new();
        for x in 1..39u16 {
            row.push(
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or('.'),
            );
        }
        println!("    {row}");
    }
    println!(
        "  chameleon founders: state={} adults={} out={} aiming={} juvenile={} hatchling={} egg={} camo={} strikes={} gatherings={} perch_cells={} swarm_cells={} rank={}",
        engine.display_state(),
        engine.adults,
        engine.perched,
        engine.aiming_count,
        engine.juveniles,
        engine.hatchlings,
        engine.eggs,
        engine.mean_camo,
        engine.strikes,
        engine.gatherings,
        engine.perch_cells,
        engine.swarm_cells,
        engine.rank(),
    );
    // Witness seat: two cells off, quiet.
    let mut witness = ChameleonEngine::default();
    witness.reset(7, 40, 20);
    witness.ensure(7, 40, 20);
    witness.add(
        Point { x: 20, y: 10 },
        ChameleonSpecies::Panther,
        ChameleonStage::Adult,
    );
    witness.add_swarm(Point { x: 21, y: 10 }, 9);
    day(&mut witness, Point { x: 20, y: 12 }, false, 120);
    println!(
        "  chameleon witness: strikes={} witnessed={} pts={} flushes={} camo={}",
        witness.strikes,
        witness.witnessed_strikes,
        witness.strike_points,
        witness.flushes,
        witness.mean_camo,
    );
    // Crowding: flush bright, pay nothing.
    let mut crowd = ChameleonEngine::default();
    crowd.reset(7, 40, 20);
    crowd.ensure(7, 40, 20);
    crowd.add(
        Point { x: 20, y: 10 },
        ChameleonSpecies::Panther,
        ChameleonStage::Adult,
    );
    crowd.add_swarm(Point { x: 21, y: 10 }, 9);
    day(&mut crowd, Point { x: 20, y: 11 }, false, 60);
    println!(
        "  chameleon crowding: flushes={} startled={} witnessed={} pts={} state={}",
        crowd.flushes,
        crowd.startled,
        crowd.witnessed_strikes,
        crowd.strike_points,
        crowd.display_state(),
    );
    // Frost torpor and long recovery.
    let mut cold = ChameleonEngine::default();
    cold.reset(7, 40, 20);
    cold.ensure(7, 40, 20);
    cold.add(
        Point { x: 20, y: 10 },
        ChameleonSpecies::Veiled,
        ChameleonStage::Adult,
    );
    day(&mut cold, far, false, 30);
    for _ in 0..10 {
        cold.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Frost,
            &fields,
        );
    }
    let frozen = cold.activity;
    day(&mut cold, far, false, 50);
    println!(
        "  chameleon torpor: frost_activity={} after_50_bloom={} recovery_left={} state={}",
        frozen,
        cold.activity,
        cold.torpor_recovery,
        cold.display_state(),
    );
}

fn axolotl_playtest() {
    use snake_game::game::{
        AxolotlEngine, AxolotlFields, AxolotlSpecies,
        AxolotlStage, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged pond: still water everywhere.
    // Founders of every stage seed with their
    // reedbeds and beds, regrowth rebuilds
    // in still water and the shown colour
    // returns to the morph, witnessing a
    // gulp from two cells off pays,
    // crowding clamps the gills and pays
    // nothing, and frost forces cold torpor.
    let depth = vec![2u8; 40 * 20];
    let density = vec![7u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = AxolotlFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let dusk = |engine: &mut AxolotlEngine,
               head: Point,
               sprinting: bool,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(
                head,
                sprinting,
                SunPhase::Dusk,
                Front::Bloom,
                &fields,
            );
        }
    };
    let mut engine = AxolotlEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    dusk(&mut engine, far, false, 600);
    // ASCII pond map: glyphs over bare ground.
    println!("  axolotl pond map (seed 42, bloom dusk):");
    for y in 1..19u16 {
        let mut row = String::new();
        for x in 1..39u16 {
            row.push(
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or('.'),
            );
        }
        println!("    {row}");
    }
    println!(
        "  axolotl founders: state={} adults={} out={} aiming={} juvenile={} larva={} egg={} regrowth={} gulps={} gatherings={} reedbed_cells={} bed_cells={} rank={}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.aiming_count,
        engine.juveniles,
        engine.larvae,
        engine.eggs,
        engine.mean_regrowth,
        engine.gulps,
        engine.gatherings,
        engine.reedbed_cells,
        engine.bed_cells,
        engine.rank(),
    );
    // Witness seat: two cells off, quiet.
    let mut witness = AxolotlEngine::default();
    witness.reset(7, 40, 20);
    witness.ensure(7, 40, 20);
    witness.add(
        Point { x: 20, y: 10 },
        AxolotlSpecies::Leucistic,
        AxolotlStage::Adult,
    );
    witness.add_bed(Point { x: 21, y: 10 }, 9);
    dusk(&mut witness, Point { x: 20, y: 12 }, false, 120);
    println!(
        "  axolotl witness: gulps={} witnessed={} pts={} startles={} regrowth={}",
        witness.gulps,
        witness.witnessed_gulps,
        witness.gulp_points,
        witness.startles,
        witness.mean_regrowth,
    );
    // Crowding: clamp and dart, pay nothing.
    let mut crowd = AxolotlEngine::default();
    crowd.reset(7, 40, 20);
    crowd.ensure(7, 40, 20);
    crowd.add(
        Point { x: 20, y: 10 },
        AxolotlSpecies::Leucistic,
        AxolotlStage::Adult,
    );
    crowd.add_bed(Point { x: 21, y: 10 }, 9);
    dusk(&mut crowd, Point { x: 20, y: 11 }, false, 60);
    println!(
        "  axolotl crowding: startles={} startled={} witnessed={} pts={} state={}",
        crowd.startles,
        crowd.startled,
        crowd.witnessed_gulps,
        crowd.gulp_points,
        crowd.display_state(),
    );
    // Frost torpor and long recovery.
    let mut cold = AxolotlEngine::default();
    cold.reset(7, 40, 20);
    cold.ensure(7, 40, 20);
    cold.add(
        Point { x: 20, y: 10 },
        AxolotlSpecies::Wildtype,
        AxolotlStage::Adult,
    );
    dusk(&mut cold, far, false, 30);
    for _ in 0..10 {
        cold.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Frost,
            &fields,
        );
    }
    let frozen = cold.activity;
    dusk(&mut cold, far, false, 50);
    println!(
        "  axolotl torpor: frost_activity={} after_50_bloom={} recovery_left={} state={}",
        frozen,
        cold.activity,
        cold.torpor_recovery,
        cold.display_state(),
    );
}

#[allow(clippy::too_many_lines)]
fn capybara_playtest() {
    use snake_game::game::{
        CapybaraCoat, CapybaraEngine, CapybaraFields,
        CapybaraStage, Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged bank: moist grass everywhere,
    // shallows for soaking. Founders seed as
    // one clustered herd with lawns and
    // springs, witnessing a settled bout
    // from five cells off pays, crowding
    // raises the alarm bark and pays
    // nothing, heat sends the herd soaking
    // with birds cleaning, and frost forces
    // torpor with long recovery.
    let depth = vec![1u8; 40 * 20];
    let density = vec![7u8; 40 * 20];
    let moisture = vec![6u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = CapybaraFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let dusk = |engine: &mut CapybaraEngine,
               head: Point,
               sprinting: bool,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(
                head,
                sprinting,
                SunPhase::Dusk,
                Front::Bloom,
                &fields,
            );
        }
    };
    let herd = || {
        let mut engine = CapybaraEngine::default();
        engine.reset(7, 40, 20);
        engine.ensure(7, 40, 20);
        for (i, pos) in [
            Point { x: 20, y: 10 },
            Point { x: 21, y: 10 },
            Point { x: 20, y: 11 },
            Point { x: 21, y: 11 },
        ]
        .into_iter()
        .enumerate()
        {
            engine.add_ranked(
                pos,
                CapybaraCoat::Russet,
                CapybaraStage::Adult,
                false,
                9 - u8::try_from(i).unwrap_or(0),
            );
            engine.add_lawn(pos, 9);
            engine.add_spring(pos, 9);
        }
        engine
    };
    let mut engine = CapybaraEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    dusk(&mut engine, far, false, 600);
    println!("  capybara bank map (seed 42, bloom dusk):");
    for y in 1..19u16 {
        let mut row = String::new();
        for x in 1..39u16 {
            row.push(
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or('.'),
            );
        }
        println!("    {row}");
    }
    println!(
        "  capybara founders: state={} adults={} out={} grazing={} soaking={} juvenile={} pup={} cohesion={} birds={} bouts={} gatherings={} lawn_cells={} spring_cells={} rank={}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.grazing_count,
        engine.soaking_count,
        engine.juveniles,
        engine.pups,
        engine.cohesion,
        engine.birds,
        engine.bouts,
        engine.gatherings,
        engine.lawn_cells,
        engine.spring_cells,
        engine.rank(),
    );
    // Witness seat: five cells off, quiet.
    let mut witness = herd();
    dusk(&mut witness, Point { x: 20, y: 15 }, false, 200);
    println!(
        "  capybara witness: bouts={} witnessed={} pts={} alarms={} cohesion={} grazing={} soaking={}",
        witness.bouts,
        witness.witnessed_bouts,
        witness.bout_points,
        witness.alarms,
        witness.cohesion,
        witness.grazing_count,
        witness.soaking_count,
    );
    // Crowding: alarm bark, freeze, bolt, pay nothing.
    let mut crowd = herd();
    dusk(&mut crowd, Point { x: 20, y: 12 }, false, 90);
    println!(
        "  capybara crowding: alarms={} alarmed={} bolts={} witnessed={} pts={} state={}",
        crowd.alarms,
        crowd.alarmed,
        crowd.bolts,
        crowd.witnessed_bouts,
        crowd.bout_points,
        crowd.display_state(),
    );
    // Heat: soaking with birds cleaning.
    let mut heat = herd();
    for _ in 0..700 {
        heat.on_tick(
            far,
            false,
            SunPhase::Day,
            Front::Heatwave,
            &fields,
        );
    }
    println!(
        "  capybara heat: heat_seeking={} soaking={} soaks={} bird_perchings={} birds={} mean_parasites={} state={}",
        heat.heat_seeking,
        heat.soaking_count,
        heat.soaks,
        heat.bird_perchings,
        heat.birds,
        heat.mean_parasites,
        heat.display_state(),
    );
    // Frost torpor and long recovery.
    let mut cold = herd();
    dusk(&mut cold, far, false, 30);
    for _ in 0..10 {
        cold.on_tick(
            far,
            false,
            SunPhase::Dusk,
            Front::Frost,
            &fields,
        );
    }
    let frozen = cold.activity;
    dusk(&mut cold, far, false, 50);
    println!(
        "  capybara torpor: frost_activity={} after_50_bloom={} recovery_left={} state={}",
        frozen,
        cold.activity,
        cold.torpor_recovery,
        cold.display_state(),
    );
}

fn meerkat_playtest() {
    use snake_game::game::{
        Front, MeerkatCoat, MeerkatEngine, MeerkatFields,
        MeerkatStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground: open sand everywhere.
    // Founders seed as one mob with mounds,
    // bolt-holes, and grub patches; the watch
    // rotates with reliefs, witnessing from
    // five cells off pays, sprinting past
    // calls aerial and crowding calls
    // terrestrial, dawn suns the mob, heat
    // siestas it, frost huddles it.
    let depth = vec![0u8; 40 * 20];
    let density = vec![3u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = MeerkatFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let day = |engine: &mut MeerkatEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = MeerkatEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    day(
        &mut engine,
        far,
        false,
        SunPhase::Dawn,
        Front::Clear,
        60,
    );
    println!(
        "meerkat staged dawn: state={} adults={} out={} sentinel={}/{} digging={} babysitting={} sunning={} juvenile={} pup={} coverage={} gatherings={} mounds={} bolt_holes={} grubs={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.sentinel_count,
        engine.sentinel_target,
        engine.foraging_count,
        engine.babysitting_count,
        engine.sunning_count,
        engine.juveniles,
        engine.pups,
        engine.coverage,
        engine.gatherings,
        engine.mound_cells,
        engine.bolt_hole_cells,
        engine.grub_cells,
        engine.rank(),
        engine.hud_label(),
    );
    // ASCII dry-ground map of the staged mob.
    println!("  meerkat mob map (seed 42, clear dawn):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the watch from five cells off
    // the centroid, quiet.
    let witness_head = Point {
        x: engine.centroid.x.saturating_sub(5),
        y: engine.centroid.y,
    };
    day(
        &mut engine,
        witness_head,
        false,
        SunPhase::Day,
        Front::Clear,
        200,
    );
    println!(
        "meerkat staged witness: watches={} witnessed={} pts={} reliefs={} teachings={} coverage={} sentinel_ticks={} babysit_ticks={}",
        engine.watches,
        engine.witnessed_watches,
        engine.watch_points,
        engine.reliefs,
        engine.teachings,
        engine.coverage,
        engine.sentinel_ticks,
        engine.babysit_ticks,
    );
    // Sprint past: the aerial call.
    let sprint_head = Point {
        x: engine.centroid.x.saturating_sub(4),
        y: engine.centroid.y,
    };
    day(
        &mut engine,
        sprint_head,
        true,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    println!(
        "meerkat staged aerial: alarms={} aerial={} terrestrial={} alarmed={} out={} state={}",
        engine.alarms,
        engine.aerial_alarms,
        engine.terrestrial_alarms,
        engine.alarmed_count,
        engine.out_count,
        engine.display_state(),
    );
    day(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        500,
    );
    println!(
        "meerkat staged re-emerged: emergences={} out={} sentinel={} coverage={} reliefs={}",
        engine.emergences,
        engine.out_count,
        engine.sentinel_count,
        engine.coverage,
        engine.reliefs,
    );
    // Creep close: the terrestrial call.
    let creep_head = engine.centroid;
    day(
        &mut engine,
        creep_head,
        false,
        SunPhase::Day,
        Front::Clear,
        5,
    );
    println!(
        "meerkat staged terrestrial: alarms={} aerial={} terrestrial={} bolts={} witnessed={} pts={}",
        engine.alarms,
        engine.aerial_alarms,
        engine.terrestrial_alarms,
        engine.bolts,
        engine.witnessed_watches,
        engine.watch_points,
    );
    day(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        300,
    );
    // Heat siesta, then frost huddle.
    day(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        30,
    );
    println!(
        "meerkat staged siesta: siestas={} heat_retreat={} state={}",
        engine.siestas,
        engine.heat_retreat,
        engine.display_state(),
    );
    day(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Frost,
        10,
    );
    println!(
        "meerkat staged huddle: huddles={} recovery_left={} activity={}",
        engine.huddles, engine.huddle_recovery, engine.activity,
    );
    // A staged golden adult for the record.
    let mut staged = MeerkatEngine::default();
    staged.reset(7, 40, 20);
    staged.ensure(7, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        MeerkatCoat::Golden,
        MeerkatStage::Adult,
    );
    println!(
        "meerkat staged golden: coat={} glyph={:?} hud={:?}",
        MeerkatCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "one staged playtest: dusk, witness, thump, shade, huddle")]
fn kangaroo_playtest() {
    use snake_game::game::{
        Front, KangarooCoat, KangarooEngine, KangarooFields,
        KangarooStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged open ground: grassland
    // everywhere. Founders seed as one mob
    // with shade scrapes and grass lawns,
    // joeys in pouches; witnessing the bout
    // from six cells off pays, crowding
    // thumps and bounds the mob, heat rests
    // it in shade, frost huddles it.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = KangarooFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut KangarooEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = KangarooEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 20);
    println!(
        "kangaroo staged dusk: state={} adults={} out={} grazing={} boxing={} hopping={} juvenile={} joey={} pouch={} cohesion={} gatherings={} shade={} grass={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.grazing_count,
        engine.boxing_count,
        engine.hopping_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.gatherings,
        engine.shade_cells,
        engine.grass_cells,
        engine.rank(),
        engine.hud_label(),
    );
    // ASCII mob map at dusk.
    println!("  kangaroo mob map (seed 42, clear dusk):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the bout from six cells off the
    // centroid.
    // The witness follows the mob, keeping
    // six cells off the centroid as it drifts.
    for _ in 0..20 {
        let witness = Point {
            x: (engine.centroid.x + 6).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Dusk,
            Front::Clear,
            50,
        );
    }
    println!(
        "kangaroo staged witness: bouts={} witnessed={} pts={} hops={} crawls={} cohesion={} boxing_ticks={} pouch_ticks={} mean_belly={} grazing={} boxing={} grass_cells={}",
        engine.bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.hops,
        engine.crawls,
        engine.cohesion,
        engine.boxing_ticks,
        engine.pouch_ticks,
        engine.mean_belly,
        engine.grazing_count,
        engine.boxing_count,
        engine.grass_cells,
    );
    // Crowd the mob: thump, stare, bound.
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    println!(
        "kangaroo staged thump: thumps={} alarmed={} out={} state={}",
        engine.thumps,
        engine.alarmed_count,
        engine.out_count,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dusk,
        Front::Clear,
        200,
    );
    println!(
        "kangaroo staged bounded: bounds={} hops={} trail_cells={} out={} cohesion={}",
        engine.bounds,
        engine.hops,
        engine.trail_cells,
        engine.out_count,
        engine.cohesion,
    );
    // Heatwave noon: shade rest.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        60,
    );
    println!(
        "kangaroo staged shade: shade_rests={} heat_retreat={} resting={} state={}",
        engine.shade_rests,
        engine.heat_retreat,
        engine.resting_count,
        engine.display_state(),
    );
    // Frost: huddle with long recovery.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dusk,
        Front::Frost,
        10,
    );
    println!(
        "kangaroo staged huddle: huddles={} recovery_left={} activity={}",
        engine.huddles, engine.huddle_recovery, engine.activity,
    );
    let mut staged = KangarooEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        KangarooCoat::Golden,
        KangarooStage::Adult,
    );
    run(
        &mut staged,
        far,
        false,
        SunPhase::Dusk,
        Front::Clear,
        5,
    );
    println!(
        "kangaroo staged golden: coat={} glyph={:?} hud={:?}",
        KangarooCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

fn wombat_playtest() {
    use snake_game::game::{
        Front, SunPhase, WombatCoat, WombatEngine, WombatFields,
        WombatStage,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one warren over a burrow
    // network with marking posts and root
    // patches, joeys in backward pouches;
    // witnessing a marking from five cells
    // off pays, crowding dives everyone to
    // the nearest entrance and plugs it with
    // a rump, heat retreats underground,
    // frost torpors.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = WombatFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut WombatEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = WombatEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 20);
    println!(
        "wombat staged dusk: state={} adults={} out={} grazing={} digging={} marking={} juvenile={} joey={} pouch={} cohesion={} confidence={} gatherings={} burrows={} posts={} roots={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.grazing_count,
        engine.digging_count,
        engine.marking_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.gatherings,
        engine.burrow_cells,
        engine.post_cells,
        engine.root_cells,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  wombat warren map (seed 42, clear dusk):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the marking from five cells
    // off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Dusk,
            Front::Clear,
            50,
        );
    }
    println!(
        "wombat staged witness: markings={} witnessed={} pts={} fresh_marks={} confidence={} cohesion={} digging_ticks={} pouch_ticks={} mean_belly={} grazing={} digging={} root_cells={}",
        engine.markings,
        engine.witnessed_markings,
        engine.mark_points,
        engine.fresh_marks,
        engine.confidence,
        engine.cohesion,
        engine.digging_ticks,
        engine.pouch_ticks,
        engine.mean_belly,
        engine.grazing_count,
        engine.digging_count,
        engine.root_cells,
    );
    // Crowd the warren: dive and rump-block.
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Dusk,
        Front::Clear,
        40,
    );
    println!(
        "wombat staged crowd: alarms={} dives={} rump_blocks={} blocking={} out={} pts={} state={}",
        engine.alarms,
        engine.dives,
        engine.rump_blocks,
        engine.blocking_count,
        engine.out_count,
        engine.mark_points,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 400);
    println!(
        "wombat staged reemerged: reemergences={} out={} cohesion={} confidence={}",
        engine.reemergences,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
    );
    // Heatwave noon: down the cool burrow.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "wombat staged heat: burrow_retreats={} heat_retreat={} in_burrow={} out={} state={}",
        engine.burrow_retreats,
        engine.heat_retreat,
        engine.burrow_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: torpor with long recovery.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 50);
    println!(
        "wombat staged torpor: torpors={} recovery_left={} activity={}",
        engine.torpors, engine.torpor_recovery, engine.activity,
    );
    let mut staged = WombatEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        WombatCoat::Golden,
        WombatStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Dusk, Front::Clear, 5);
    println!(
        "wombat staged golden: coat={} glyph={:?} hud={:?}",
        WombatCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

fn echidna_playtest() {
    use snake_game::game::{
        EchidnaCoat, EchidnaEngine, EchidnaFields, EchidnaStage,
        Front, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one shuffle over ant/termite
    // mounds with shade cover, puggles in
    // pouches; witnessing a tongue-flick
    // bout from five cells off at night
    // pays, crowding curls everyone into
    // spine balls, heat sends them to
    // shade, frost hibernates.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = EchidnaFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut EchidnaEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = EchidnaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "echidna staged night: state={} adults={} out={} foraging={} tearing={} flicking={} juvenile={} puggle={} pouch={} cohesion={} confidence={} gatherings={} mounds={} rich={} cover={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.tearing_count,
        engine.flicking_count,
        engine.juveniles,
        engine.puggles,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.gatherings,
        engine.mound_cells,
        engine.rich_mounds,
        engine.cover_cells,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  echidna mound map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the tongue-flicking from five
    // cells off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "echidna staged witness: tears={} bouts={} witnessed={} pts={} flicks={} rich_mounds={} confidence={} cohesion={} flicking_ticks={} pouch_ticks={} mean_belly={} foraging={} flicking={} mound_cells={} pit_cells={}",
        engine.tears,
        engine.tongue_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.flicks,
        engine.rich_mounds,
        engine.confidence,
        engine.cohesion,
        engine.flicking_ticks,
        engine.pouch_ticks,
        engine.mean_belly,
        engine.foraging_count,
        engine.flicking_count,
        engine.mound_cells,
        engine.pit_cells,
    );
    // Crowd the shuffle: spine balls.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "echidna staged crowd: alarms={} curls={} curled={} out={} pts={} pts_before={} state={}",
        engine.alarms,
        engine.curls,
        engine.curled_count,
        engine.out_count,
        engine.bout_points,
        points_before,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 500);
    println!(
        "echidna staged uncurled: uncurls={} witnessed_uncurls={} out={} cohesion={} confidence={} pts={}",
        engine.uncurls,
        engine.witnessed_uncurls,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
        engine.bout_points,
    );
    // Heatwave noon: shade rest.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "echidna staged heat: shade_rests={} heat_shade={} in_shade={} out={} state={}",
        engine.shade_rests,
        engine.heat_shade,
        engine.shade_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: hibernation torpor, long recovery.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 50);
    println!(
        "echidna staged torpor: torpors={} recovery_left={} activity={}",
        engine.torpors, engine.torpor_recovery, engine.activity,
    );
    let mut staged = EchidnaEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        EchidnaCoat::Golden,
        EchidnaStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "echidna staged golden: coat={} glyph={:?} hud={:?}",
        EchidnaCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "staged canopy scenario, like neighbouring playtests"
)]
fn koala_playtest() {
    use snake_game::game::{
        Front, KoalaCoat, KoalaEngine, KoalaFields, KoalaStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one canopy over gum trees with
    // favourites already scent-marked, joeys
    // in pouches; witnessing a feeding bout
    // from five cells off at dusk pays,
    // crowding freezes everyone high in the
    // canopy, heat sends them to hug cool
    // trunks, frost torpors.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = KoalaFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut KoalaEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = KoalaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 20);
    println!(
        "koala staged dusk: state={} adults={} out={} foraging={} feeding={} bellowing={} marking={} sleeping={} juvenile={} joey={} pouch={} cohesion={} confidence={} toxin={} detox={} gatherings={} trees={} rich={} favourite={} fresh_marks={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.feeding_count,
        engine.bellowing_count,
        engine.marking_count,
        engine.sleeping_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_toxin,
        engine.detox_rate,
        engine.gatherings,
        engine.tree_cells,
        engine.rich_trees,
        engine.favourite_trees,
        engine.fresh_marks,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  koala canopy map (seed 42, clear dusk):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the feeding from five cells
    // off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Dusk,
            Front::Clear,
            50,
        );
    }
    println!(
        "koala staged witness: climbs={} bouts={} witnessed={} pts={} bites={} bellows={} witnessed_bellows={} marks={} sleeps={} rich_trees={} fresh_marks={} confidence={} cohesion={} feeding_ticks={} sleeping_ticks={} pouch_ticks={} mean_toxin={} max_toxin={} feeding={} bellowing={} sleeping={} tree_cells={} litter_cells={}",
        engine.climbs,
        engine.feed_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.bites,
        engine.bellows,
        engine.witnessed_bellows,
        engine.marks,
        engine.sleeps,
        engine.rich_trees,
        engine.fresh_marks,
        engine.confidence,
        engine.cohesion,
        engine.feeding_ticks,
        engine.sleeping_ticks,
        engine.pouch_ticks,
        engine.mean_toxin,
        engine.max_toxin,
        engine.feeding_count,
        engine.bellowing_count,
        engine.sleeping_count,
        engine.tree_cells,
        engine.litter_cells,
    );
    // Crowd the canopy: frozen high.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Dusk,
        Front::Clear,
        40,
    );
    println!(
        "koala staged crowd: alarms={} freezes={} frozen={} out={} pts={} pts_before={} state={}",
        engine.alarms,
        engine.freezes,
        engine.frozen_count,
        engine.out_count,
        engine.bout_points,
        points_before,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 500);
    println!(
        "koala staged thawed: thaws={} out={} cohesion={} confidence={} pts={} sleeping={} toxin={}",
        engine.thaws,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
        engine.bout_points,
        engine.sleeping_count,
        engine.mean_toxin,
    );
    // Heatwave noon: hug cool trunks.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "koala staged heat: trunk_hugs={} heat_hug={} hugging={} out={} state={}",
        engine.trunk_hugs,
        engine.heat_hug,
        engine.trunk_hug_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: torpor, long recovery.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 50);
    println!(
        "koala staged torpor: torpors={} recovery_left={} activity={}",
        engine.torpors, engine.torpor_recovery, engine.activity,
    );
    let mut staged = KoalaEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        KoalaCoat::Golden,
        KoalaStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Dusk, Front::Clear, 5);
    println!(
        "koala staged golden: coat={} glyph={:?} hud={:?}",
        KoalaCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

fn bilby_playtest() {
    use snake_game::game::{
        Front, BilbyCoat, BilbyEngine, BilbyFields, BilbyStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one warren over dune patches with
    // home patches already burrow-dug, joeys
    // in pouches; witnessing a digging bout
    // from five cells off at dusk pays,
    // crowding scatters everyone high in the
    // warren, heat sends them to flush cool
    // burrow mouths, frost frost_refuges.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = BilbyFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut BilbyEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = BilbyEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "bilby staged night: state={} adults={} out={} foraging={} digging={} grunting={} burrow-digging={} underground={} juvenile={} joey={} pouch={} cohesion={} confidence={} heat={} cooling={} gatherings={} patches={} rich={} home_patch={} open_burrows={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.digging_count,
        engine.grunting_count,
        engine.burrow_digging_count,
        engine.underground_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_heat,
        engine.cooling_rate,
        engine.gatherings,
        engine.patch_cells,
        engine.rich_patches,
        engine.home_patches,
        engine.open_burrows,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  bilby warren map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the digging from five cells
    // off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "bilby staged witness: descents={} bouts={} witnessed={} pts={} pits={} grunts={} witnessed_grunts={} burrows_dug={} underground_rests={} rich_patches={} open_burrows={} confidence={} cohesion={} digging_ticks={} underground_ticks={} pouch_ticks={} mean_heat={} max_heat={} digging={} grunting={} underground={} patch_cells={} pit_cells={}",
        engine.descents,
        engine.dig_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.pits_dug,
        engine.grunts,
        engine.witnessed_grunts,
        engine.burrows_dug,
        engine.underground_rests,
        engine.rich_patches,
        engine.open_burrows,
        engine.confidence,
        engine.cohesion,
        engine.digging_ticks,
        engine.underground_ticks,
        engine.pouch_ticks,
        engine.mean_heat,
        engine.max_heat,
        engine.digging_count,
        engine.grunting_count,
        engine.underground_count,
        engine.patch_cells,
        engine.pit_cells,
    );
    // Crowd the warren: scatter-dash and vanish.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "bilby staged crowd: alarms={} scatters={} scattered={} out={} pts={} pts_before={} state={}",
        engine.alarms,
        engine.scatters,
        engine.scattered_count,
        engine.out_count,
        engine.bout_points,
        points_before,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 500);
    println!(
        "bilby staged re-emerged: reemergences={} out={} cohesion={} confidence={} pts={} underground={} heat={}",
        engine.reemergences,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
        engine.bout_points,
        engine.underground_count,
        engine.mean_heat,
    );
    // Heatwave noon: flush cool burrow mouths.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "bilby staged heat: ear_flushes={} heat_flush={} ear-flushing={} out={} state={}",
        engine.ear_flushes,
        engine.heat_flush,
        engine.ear_flush_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: frost refuge, long recovery.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 50);
    println!(
        "bilby staged frost: frost_refuges={} recovery_left={} activity={}",
        engine.frost_refuges, engine.frost_recovery, engine.activity,
    );
    let mut staged = BilbyEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        BilbyCoat::Golden,
        BilbyStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "bilby staged golden: coat={} glyph={:?} hud={:?}",
        BilbyCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged quokka playtest, like bilby_playtest")]
fn quokka_playtest() {
    use snake_game::game::{
        Front, QuokkaCoat, QuokkaEngine, QuokkaFields, QuokkaStage,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one colony over island shrubs with
    // home shrubs already cover-cropped, joeys
    // in pouches; witnessing a browsing bout
    // from five cells off at dusk pays,
    // crowding scatters everyone high in the
    // thicket, heat sends them to flush cool
    // shade hollows, frost huddles.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = QuokkaFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut QuokkaEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = QuokkaEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 20);
    println!(
        "quokka staged dusk: state={} adults={} out={} foraging={} browsing={} grinning={} shade-resting={} in cover={} juvenile={} joey={} pouch={} cohesion={} confidence={} heat={} cooling={} gatherings={} shrubs={} rich={} home_shrub={} open_cover={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.browsing_count,
        engine.grinning_count,
        engine.shade_count,
        engine.cover_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_heat,
        engine.cooling_rate,
        engine.gatherings,
        engine.shrub_cells,
        engine.rich_shrubs,
        engine.home_shrubs,
        engine.open_cover,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  quokka thicket map (seed 42, clear dusk):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the browsing from five cells
    // off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "quokka staged witness: approaches={} bouts={} witnessed={} pts={} pruned={} grins={} witnessed_grins={} shade_sessions={} cover_rests={} rich_shrubs={} open_cover={} confidence={} cohesion={} browsing_ticks={} cover_ticks={} pouch_ticks={} mean_heat={} max_heat={} browsing={} grinning={} in cover={} shrub_cells={} pruned_cells={} tail_fat={} fat_stored={} fat_burned={}",
        engine.approaches,
        engine.browse_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.bites_taken,
        engine.grins,
        engine.witnessed_grins,
        engine.shade_sessions,
        engine.cover_rests,
        engine.rich_shrubs,
        engine.open_cover,
        engine.confidence,
        engine.cohesion,
        engine.browsing_ticks,
        engine.cover_ticks,
        engine.pouch_ticks,
        engine.mean_heat,
        engine.max_heat,
        engine.browsing_count,
        engine.grinning_count,
        engine.cover_count,
        engine.shrub_cells,
        engine.pruned_cells,
        engine.mean_tail_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the thicket: scatter-dash and vanish.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "quokka staged crowd: alarms={} scatters={} scattered={} joey_hides={} pouch={} out={} pts={} pts_before={} state={}",
        engine.alarms,
        engine.scatters,
        engine.scattered_count,
        engine.joey_hides,
        engine.pouch_count,
        engine.out_count,
        engine.bout_points,
        points_before,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 500);
    println!(
        "quokka staged re-emerged: reemergences={} out={} cohesion={} confidence={} pts={} in cover={} heat={}",
        engine.reemergences,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
        engine.bout_points,
        engine.cover_count,
        engine.mean_heat,
    );
    // Heatwave noon: shade and forearm-licking.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "quokka staged heat: lick_sessions={} heat_shade={} forearm-licking={} out={} state={}",
        engine.lick_sessions,
        engine.heat_shade,
        engine.licking_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: huddle, long recovery.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 50);
    println!(
        "quokka staged frost: huddles={} recovery_left={} activity={}",
        engine.huddles, engine.frost_recovery, engine.activity,
    );
    let mut staged = QuokkaEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        QuokkaCoat::Golden,
        QuokkaStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "quokka staged golden: coat={} glyph={:?} hud={:?}",
        QuokkaCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged sugar glider playtest, like quokka_playtest")]
fn sugar_glider_playtest() {
    use snake_game::game::{
        Front, SugarGliderCoat, SugarGliderEngine,
        SugarGliderFields, SugarGliderStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one colony over sap trees with
    // home trees already nest-lined, joeys in
    // pouches; witnessing a glide or licking
    // bout from five cells off at night pays,
    // crowding scatters everyone into the
    // nests, heat sends them to nest shade,
    // frost drops them into torpor.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = SugarGliderFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 39, y: 19 };
    let run = |engine: &mut SugarGliderEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = SugarGliderEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "sugar glider staged night: state={} adults={} out={} foraging={} gliding={} licking={} climbing={} torpor={} juvenile={} joey={} pouch={} cohesion={} confidence={} body_temp={} heat={} cooling={} gatherings={} trees={} rich={} home_trees={} open_nests={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.gliding_count,
        engine.licking_count,
        engine.climbing_count,
        engine.torpor_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_body_temp,
        engine.mean_heat,
        engine.cooling_rate,
        engine.gatherings,
        engine.tree_cells,
        engine.rich_trees,
        engine.home_trees,
        engine.open_nests,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  sugar glider canopy map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the gliding and licking from five
    // cells off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "sugar glider staged witness: climbs={} glides={} witnessed_glides={} glide_cells={} clean_landings={} bouts={} witnessed={} pts={} licks={} bark_sessions={} insects={} nest_linings={} torpor_rests={} rich_trees={} open_nests={} confidence={} cohesion={} gliding_ticks={} licking_ticks={} torpor_ticks={} pouch_ticks={} body_temp={} mean_heat={} max_heat={} gliding={} licking={} torpor={} tree_cells={} weeping_cells={} fat={} fat_stored={} fat_burned={}",
        engine.climbs,
        engine.glides,
        engine.witnessed_glides,
        engine.glide_distance_total,
        engine.clean_landings,
        engine.lick_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.licks_taken,
        engine.bark_sessions,
        engine.insects_taken,
        engine.nest_linings,
        engine.torpor_rests,
        engine.rich_trees,
        engine.open_nests,
        engine.confidence,
        engine.cohesion,
        engine.gliding_ticks,
        engine.licking_ticks,
        engine.torpor_ticks,
        engine.pouch_ticks,
        engine.mean_body_temp,
        engine.mean_heat,
        engine.max_heat,
        engine.gliding_count,
        engine.licking_count,
        engine.torpor_count,
        engine.tree_cells,
        engine.weeping_cells,
        engine.mean_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the canopy: freeze, scatter, vanish.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "sugar glider staged crowd: alarms={} scatters={} scattered={} joey_hides={} pouch={} out={} pts={} pts_before={} state={}",
        engine.alarms,
        engine.scatters,
        engine.scattered_count,
        engine.joey_hides,
        engine.pouch_count,
        engine.out_count,
        engine.bout_points,
        points_before,
        engine.display_state(),
    );
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 500);
    println!(
        "sugar glider staged re-emerged: reemergences={} out={} cohesion={} confidence={} pts={} torpor={} body_temp={} heat={}",
        engine.reemergences,
        engine.out_count,
        engine.cohesion,
        engine.confidence,
        engine.bout_points,
        engine.torpor_count,
        engine.mean_body_temp,
        engine.mean_heat,
    );
    // Day torpor, then the dusk rewarm.
    run(&mut engine, far, false, SunPhase::Day, Front::Clear, 400);
    let torpor_temp = engine.mean_body_temp;
    run(&mut engine, far, false, SunPhase::Dusk, Front::Clear, 400);
    println!(
        "sugar glider staged torpor: torpor_temp={} rewarmed_temp={} rewarm_ticks={} out={} state={}",
        torpor_temp,
        engine.mean_body_temp,
        engine.rewarm_ticks,
        engine.out_count,
        engine.display_state(),
    );
    // Heatwave noon: nest shade.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        300,
    );
    println!(
        "sugar glider staged heat: shade_sessions={} heat_shade={} shade={} out={} state={}",
        engine.shade_sessions,
        engine.heat_shade,
        engine.shade_count,
        engine.out_count,
        engine.display_state(),
    );
    // Frost: torpor, long recovery outlasting it.
    run(&mut engine, far, false, SunPhase::Night, Front::Frost, 10);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 50);
    println!(
        "sugar glider staged frost: huddles={} recovery_left={} activity={} body_temp={}",
        engine.huddles,
        engine.frost_recovery,
        engine.activity,
        engine.mean_body_temp,
    );
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 700);
    println!(
        "sugar glider staged frost recovery done: recovery_left={} out={} body_temp={} state={}",
        engine.frost_recovery,
        engine.out_count,
        engine.mean_body_temp,
        engine.display_state(),
    );
    let mut staged = SugarGliderEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        SugarGliderCoat::Golden,
        SugarGliderStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "sugar glider staged golden: coat={} glyph={:?} hud={:?}",
        SugarGliderCoat::Golden.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged devil playtest, like sugar_glider_playtest")]
fn devil_playtest() {
    use snake_game::game::{
        DevilCoat, DevilEngine, DevilFields, DevilStage, Front,
        SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one mob over carcasses with home
    // dens already dug, joeys in pouches;
    // witnessing a crunch bout from five cells
    // off at night pays, crowding scatters
    // everyone into the dens, the day is spent
    // denning, heat sends them to den shade,
    // frost huddles them.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = DevilFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 0, y: 0 };
    let run = |engine: &mut DevilEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = DevilEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "devil staged night: state={} adults={} out={} foraging={} feeding={} displaying={} circling={} tracking={} denning={} juvenile={} joey={} pouch={} cohesion={} confidence={} heat={} cooling={} gatherings={} carcasses={} rich={} bones={} scent_cells={} open_dens={} home_dens={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.feeding_count,
        engine.displaying_count,
        engine.circling_count,
        engine.tracking_count,
        engine.denning_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_heat,
        engine.cooling_rate,
        engine.gatherings,
        engine.carcass_cells,
        engine.rich_carcasses,
        engine.bone_cells,
        engine.scent_cells,
        engine.open_dens,
        engine.home_dens,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  devil mob map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the feast from five cells off,
    // following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "devil staged witness: bouts={} witnessed={} pts={} crunches={} cleaned={} rotted={} appeared={} displays={} screeches={} yawns={} yields={} den_rests={} gatherings={} carcasses={} rich={} bones={} open_dens={} confidence={} cohesion={} feeding_ticks={} circling_ticks={} tracking_ticks={} denning_ticks={} pouch_ticks={} mean_heat={} max_heat={} feeding={} displaying={} denning={} scent_cells={} fat={} fat_stored={} fat_burned={}",
        engine.crunch_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.crunches_taken,
        engine.carcasses_cleaned,
        engine.carcasses_rotted,
        engine.carcasses_appeared,
        engine.displays,
        engine.screeches,
        engine.yawns,
        engine.yields,
        engine.den_rests,
        engine.gatherings,
        engine.carcass_cells,
        engine.rich_carcasses,
        engine.bone_cells,
        engine.open_dens,
        engine.confidence,
        engine.cohesion,
        engine.feeding_ticks,
        engine.circling_ticks,
        engine.tracking_ticks,
        engine.denning_ticks,
        engine.pouch_ticks,
        engine.mean_heat,
        engine.max_heat,
        engine.feeding_count,
        engine.displaying_count,
        engine.denning_count,
        engine.scent_cells,
        engine.mean_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the mob: scatter into the dens,
    // joeys hiding, nothing paid; then calm
    // and re-emergence.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "devil staged crowd: alarms={} scatters={} scattered={} out={} joey_hides={} pts_before={} pts_after={} state={}",
        engine.alarms,
        engine.scatters,
        engine.scattered_count,
        engine.out_count,
        engine.joey_hides,
        points_before,
        engine.bout_points,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        800,
    );
    println!(
        "devil staged re-emerge: reemergences={} out={} feeding={} displaying={} bouts={} state={}",
        engine.reemergences,
        engine.out_count,
        engine.feeding_count,
        engine.displaying_count,
        engine.crunch_bouts,
        engine.display_state(),
    );
    // The day: denning away, vanished.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        600,
    );
    println!(
        "devil staged day denning: denning={} out={} den_rests={} denning_ticks={} state={}",
        engine.denning_count,
        engine.out_count,
        engine.den_rests,
        engine.denning_ticks,
        engine.display_state(),
    );
    // Heat: den shade. Frost: huddle and the
    // long recovery.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        400,
    );
    println!(
        "devil staged heat shade: shade={} shade_sessions={} feeding={} mean_heat={} state={}",
        engine.shade_count,
        engine.shade_sessions,
        engine.feeding_count,
        engine.mean_heat,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Frost,
        100,
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    println!(
        "devil staged frost huddle: huddles={} out={} frost_recovery={} state={}",
        engine.huddles,
        engine.out_count,
        engine.frost_recovery,
        engine.display_state(),
    );
    let mut staged = DevilEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        DevilCoat::WhiteBlaze,
        DevilStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "devil staged white blaze: coat={} glyph={:?} hud={:?}",
        DevilCoat::WhiteBlaze.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged numbat playtest, like devil_playtest")]
fn numbat_playtest() {
    use snake_game::game::{
        Front, NumbatCoat, NumbatEngine, NumbatFields,
        NumbatStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged dry ground everywhere. Founders
    // seed as one drove over termite mounds
    // with hollow logs already standing,
    // joeys clinging; witnessing a lick bout
    // from five cells off by day pays,
    // crowding dashes everyone into the logs,
    // the night is spent sheltered, midday
    // heat sends them to log shade, frost
    // sends them basking.
    let depth = vec![0u8; 40 * 20];
    let density = vec![4u8; 40 * 20];
    let moisture = vec![1u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = NumbatFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 0, y: 0 };
    let run = |engine: &mut NumbatEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = NumbatEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Day, Front::Clear, 20);
    println!(
        "numbat staged day: state={} adults={} out={} foraging={} digging={} licking={} waiting={} listening={} tracking={} basking={} sheltering={} juvenile={} joey={} clinging={} cohesion={} confidence={} warmth={} heat={} cooling={} gatherings={} mounds={} rich={} breaches_open={} scent_cells={} open_logs={} home_logs={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.digging_count,
        engine.licking_count,
        engine.waiting_count,
        engine.listening_count,
        engine.tracking_count,
        engine.basking_count,
        engine.sheltering_count,
        engine.juveniles,
        engine.joeys,
        engine.clinging_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_warmth,
        engine.mean_heat,
        engine.cooling_rate,
        engine.gatherings,
        engine.mound_cells,
        engine.rich_mounds,
        engine.breach_cells,
        engine.scent_cells,
        engine.open_logs,
        engine.home_logs,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  numbat drove map (seed 42, clear day):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the licking from five cells
    // off, following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Day,
            Front::Clear,
            50,
        );
    }
    println!(
        "numbat staged witness: bouts={} witnessed={} pts={} digs={} breaches={} licks={} hollowed={} regrown={} found={} listens={} sniffs={} ear_flicks={} yields={} shelter_rests={} gatherings={} mounds={} rich={} breaches_open={} open_logs={} confidence={} cohesion={} digging_ticks={} licking_ticks={} waiting_ticks={} tracking_ticks={} basking_ticks={} sheltering_ticks={} clinging_ticks={} mean_warmth={} mean_heat={} max_heat={} digging={} licking={} waiting={} scent_cells={} fat={} fat_stored={} fat_burned={}",
        engine.lick_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.dig_bouts,
        engine.breaches_opened,
        engine.licks_taken,
        engine.mounds_hollowed,
        engine.mounds_regrown,
        engine.mounds_found,
        engine.listens,
        engine.sniffs,
        engine.ear_flicks,
        engine.yields,
        engine.shelter_rests,
        engine.gatherings,
        engine.mound_cells,
        engine.rich_mounds,
        engine.breach_cells,
        engine.open_logs,
        engine.confidence,
        engine.cohesion,
        engine.digging_ticks,
        engine.licking_ticks,
        engine.waiting_ticks,
        engine.tracking_ticks,
        engine.basking_ticks,
        engine.sheltering_ticks,
        engine.clinging_ticks,
        engine.mean_warmth,
        engine.mean_heat,
        engine.max_heat,
        engine.digging_count,
        engine.licking_count,
        engine.waiting_count,
        engine.scent_cells,
        engine.mean_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the drove: dash for the hollow
    // logs, joeys hiding, nothing paid; then
    // calm and re-emergence.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Day,
        Front::Clear,
        40,
    );
    println!(
        "numbat staged crowd: alarms={} dashes={} dashing={} sheltering={} out={} joey_hides={} pts_before={} pts_after={} state={}",
        engine.alarms,
        engine.dashes,
        engine.dashing_count,
        engine.sheltering_count,
        engine.out_count,
        engine.joey_hides,
        points_before,
        engine.bout_points,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        800,
    );
    println!(
        "numbat staged re-emerge: reemergences={} out={} digging={} licking={} bouts={} state={}",
        engine.reemergences,
        engine.out_count,
        engine.digging_count,
        engine.licking_count,
        engine.lick_bouts,
        engine.display_state(),
    );
    // The night: sheltered in hollow logs,
    // vanished; warmth draining.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        600,
    );
    println!(
        "numbat staged night sheltering: sheltering={} out={} shelter_rests={} sheltering_ticks={} warmth={} state={}",
        engine.sheltering_count,
        engine.out_count,
        engine.shelter_rests,
        engine.sheltering_ticks,
        engine.mean_warmth,
        engine.display_state(),
    );
    // Cold dawn after the night: basking
    // before foraging. Then midday heat:
    // log shade. Frost dawn: long bask.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dawn,
        Front::Clear,
        30,
    );
    println!(
        "numbat staged dawn bask: basking={} warmth={} digging={} licking={} state={}",
        engine.basking_count,
        engine.mean_warmth,
        engine.digging_count,
        engine.licking_count,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Heatwave,
        400,
    );
    println!(
        "numbat staged heat shade: shade={} shade_sessions={} licking={} mean_heat={} state={}",
        engine.shade_count,
        engine.shade_sessions,
        engine.licking_count,
        engine.mean_heat,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dawn,
        Front::Frost,
        100,
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        200,
    );
    println!(
        "numbat staged frost bask: bask_sessions={} basking={} out={} cold_recovery={} warmth={} state={}",
        engine.bask_sessions,
        engine.basking_count,
        engine.out_count,
        engine.cold_recovery,
        engine.mean_warmth,
        engine.display_state(),
    );
    let mut staged = NumbatEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        NumbatCoat::WhiteRumpStripe,
        NumbatStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Day, Front::Clear, 5);
    println!(
        "numbat staged white rump stripe: coat={} glyph={:?} hud={:?}",
        NumbatCoat::WhiteRumpStripe.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged quoll playtest, like numbat_playtest")]
fn quoll_playtest() {
    use snake_game::game::{
        Front, QuollCoat, QuollEngine, QuollFields,
        QuollStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged broken cover everywhere. Founders
    // seed as spotted hunters over dens,
    // latrines, prey runs, and carrion, joeys
    // in pouches; witnessing a pounce from
    // five cells off by night pays, crowding
    // flees everyone into the dens, the day is
    // spent denned, heat sends them to den
    // shade, frost sends them huddling.
    let depth = vec![0u8; 40 * 20];
    let density = vec![5u8; 40 * 20];
    let moisture = vec![3u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = QuollFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 0, y: 0 };
    let run = |engine: &mut QuollEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = QuollEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "quoll staged night: state={} adults={} out={} hunting={} stalking={} pouncing={} feeding={} marking={} hopping={} waiting={} denning={} juvenile={} joey={} pouch={} cohesion={} confidence={} stamina={} rest={} rendezvous={} latrines={} claimed={} prey={} rich_prey={} carrion={} rich_carrion={} devil_cells={} open_dens={} home_dens={} scent_cells={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.hunting_count,
        engine.stalking_count,
        engine.pouncing_count,
        engine.feeding_count,
        engine.marking_count,
        engine.hopping_count,
        engine.waiting_count,
        engine.denning_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_stamina,
        engine.rest_rate,
        engine.rendezvous,
        engine.latrine_cells,
        engine.claimed_latrines,
        engine.prey_cells,
        engine.rich_prey,
        engine.carrion_cells,
        engine.rich_carrion,
        engine.devil_cells,
        engine.open_dens,
        engine.home_dens,
        engine.scent_cells,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  quoll territory map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the hunt from five cells off,
    // following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "quoll staged witness: stalks={} pounces={} kills={} misses={} carrion_bouts={} witnessed={} pts={} hops={} marks={} devil_yields={} waits={} den_rests={} rendezvous={} latrines={} claimed={} prey={} carrion={} devil_cells={} open_dens={} confidence={} cohesion={} hunting_ticks={} stalking_ticks={} feeding_ticks={} marking_ticks={} hopping_ticks={} waiting_ticks={} denning_ticks={} pouch_ticks={} mean_stamina={} min_stamina={} stalking={} feeding={} marking={} scent_cells={} fat={} fat_stored={} fat_burned={}",
        engine.stalks,
        engine.pounces,
        engine.kills,
        engine.misses,
        engine.carrion_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.den_hops,
        engine.marking_bouts,
        engine.devil_yields,
        engine.waits,
        engine.den_rests,
        engine.rendezvous,
        engine.latrine_cells,
        engine.claimed_latrines,
        engine.prey_cells,
        engine.carrion_cells,
        engine.devil_cells,
        engine.open_dens,
        engine.confidence,
        engine.cohesion,
        engine.hunting_ticks,
        engine.stalking_ticks,
        engine.feeding_ticks,
        engine.marking_ticks,
        engine.hopping_ticks,
        engine.waiting_ticks,
        engine.denning_ticks,
        engine.pouch_ticks,
        engine.mean_stamina,
        engine.min_stamina,
        engine.stalking_count,
        engine.feeding_count,
        engine.marking_count,
        engine.scent_cells,
        engine.mean_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the hunters: flight for the dens,
    // joeys hiding, nothing paid; then calm
    // and re-emergence.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "quoll staged crowd: alarms={} flights={} fleeing={} denning={} out={} joey_hides={} pts_before={} pts_after={} state={}",
        engine.alarms,
        engine.flights,
        engine.fleeing_count,
        engine.denning_count,
        engine.out_count,
        engine.joey_hides,
        points_before,
        engine.bout_points,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        800,
    );
    println!(
        "quoll staged re-emerge: reemergences={} out={} stalking={} feeding={} kills={} hops={} marks={} state={}",
        engine.reemergences,
        engine.out_count,
        engine.stalking_count,
        engine.feeding_count,
        engine.kills,
        engine.den_hops,
        engine.marking_bouts,
        engine.display_state(),
    );
    // The day: denned away, vanished.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        600,
    );
    println!(
        "quoll staged day denning: denning={} out={} den_rests={} denning_ticks={} stamina={} state={}",
        engine.denning_count,
        engine.out_count,
        engine.den_rests,
        engine.denning_ticks,
        engine.mean_stamina,
        engine.display_state(),
    );
    // Heatwave dusk: den shade. Frost night:
    // huddle with recovery after.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        400,
    );
    println!(
        "quoll staged heat shade: shade={} shade_sessions={} feeding={} mean_stamina={} state={}",
        engine.shade_count,
        engine.shade_sessions,
        engine.feeding_count,
        engine.mean_stamina,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Frost,
        100,
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    println!(
        "quoll staged frost huddle: huddle_sessions={} huddling={} out={} frost_recovery={} stamina={} state={}",
        engine.huddle_sessions,
        engine.huddling_count,
        engine.out_count,
        engine.frost_recovery,
        engine.mean_stamina,
        engine.display_state(),
    );
    let mut staged = QuollEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        QuollCoat::WhiteOnBlack,
        QuollStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "quoll staged white on black: coat={} glyph={:?} hud={:?}",
        QuollCoat::WhiteOnBlack.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

#[expect(clippy::too_many_lines, reason = "staged bandicoot playtest, like quoll_playtest")]
fn bandicoot_playtest() {
    use snake_game::game::{
        Front, BandicootCoat, BandicootEngine, BandicootFields,
        BandicootStage, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged broken cover everywhere. Founders
    // seed as barred diggers over nests,
    // pits, grubs runs, and fungi, joeys
    // in pouches; witnessing a dig from
    // five cells off by night pays, crowding
    // flees everyone into the nests, the day is
    // spent nest-hidden, heat sends them to nest
    // shade, frost sends them huddling.
    let depth = vec![0u8; 40 * 20];
    let density = vec![5u8; 40 * 20];
    let moisture = vec![3u8; 40 * 20];
    let flame = vec![0u8; 40 * 20];
    let fields = BandicootFields {
        depth: &depth,
        density: &density,
        moisture: &moisture,
        flame: &flame,
    };
    let far = Point { x: 0, y: 0 };
    let run = |engine: &mut BandicootEngine,
               head: Point,
               sprinting: bool,
               phase: SunPhase,
               front: Front,
               ticks: u32| {
        for _ in 0..ticks {
            engine.on_tick(head, sprinting, phase, front, &fields);
        }
    };
    let mut engine = BandicootEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    run(&mut engine, far, false, SunPhase::Night, Front::Clear, 20);
    println!(
        "bandicoot staged night: state={} adults={} out={} foraging={} snuffling={} digging={} feeding={} pit-digging={} carrying={} waiting={} nest-hidden={} juvenile={} joey={} pouch={} cohesion={} confidence={} stamina={} rest={} rendezvous={} pits={} blooming={} grubs={} rich_grubs={} fungi={} rich_fungi={} predator_cells={} open_nests={} home_nests={} spore_cells={} rank={} hud={:?}",
        engine.display_state(),
        engine.adults,
        engine.out_count,
        engine.foraging_count,
        engine.snuffling_count,
        engine.digging_count,
        engine.feeding_count,
        engine.pit_digging_count,
        engine.carrying_count,
        engine.waiting_count,
        engine.nest_hidden_count,
        engine.juveniles,
        engine.joeys,
        engine.pouch_count,
        engine.cohesion,
        engine.confidence,
        engine.mean_stamina,
        engine.rest_rate,
        engine.rendezvous,
        engine.pit_cells,
        engine.blooming_pits,
        engine.grub_cells,
        engine.rich_grubs,
        engine.fungi_cells,
        engine.rich_fungi,
        engine.predator_cells,
        engine.open_nests,
        engine.home_nests,
        engine.spore_cells,
        engine.rank(),
        engine.hud_label(),
    );
    println!("  bandicoot pit field map (seed 42, clear night):");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            row.push(
                engine.glyph_at(Point { x, y }).unwrap_or('.'),
            );
        }
        println!("  {row}");
    }
    // Witness the hunt from five cells off,
    // following the centroid.
    for _ in 0..24 {
        let witness = Point {
            x: (engine.centroid.x + 5).min(38),
            y: engine.centroid.y,
        };
        run(
            &mut engine,
            witness,
            false,
            SunPhase::Night,
            Front::Clear,
            50,
        );
    }
    println!(
        "bandicoot staged witness: snuffles={} digs={} finds={} empty_digs={} fungi_bouts={} witnessed={} pts={} litter trips={} pit bouts={} predator_yields={} waits={} nest_rests={} rendezvous={} pits={} blooming={} grubs={} fungi={} predator_cells={} open_nests={} confidence={} cohesion={} foraging_ticks={} snuffling_ticks={} feeding_ticks={} pit_digging_ticks={} carrying_ticks={} waiting_ticks={} nest_hidden_ticks={} pouch_ticks={} mean_stamina={} min_stamina={} snuffling={} feeding={} pit-digging={} spore_cells={} fat={} fat_stored={} fat_burned={}",
        engine.snuffles,
        engine.digs,
        engine.finds,
        engine.empty_digs,
        engine.fungi_bouts,
        engine.witnessed_bouts,
        engine.bout_points,
        engine.litter_trips,
        engine.pit_bouts,
        engine.predator_yields,
        engine.waits,
        engine.nest_rests,
        engine.rendezvous,
        engine.pit_cells,
        engine.blooming_pits,
        engine.grub_cells,
        engine.fungi_cells,
        engine.predator_cells,
        engine.open_nests,
        engine.confidence,
        engine.cohesion,
        engine.foraging_ticks,
        engine.snuffling_ticks,
        engine.feeding_ticks,
        engine.pit_digging_ticks,
        engine.carrying_ticks,
        engine.waiting_ticks,
        engine.nest_hidden_ticks,
        engine.pouch_ticks,
        engine.mean_stamina,
        engine.min_stamina,
        engine.snuffling_count,
        engine.feeding_count,
        engine.pit_digging_count,
        engine.spore_cells,
        engine.mean_fat,
        engine.fat_stored,
        engine.fat_burned,
    );
    // Crowd the diggers: flight for the nests,
    // joeys hiding, nothing paid; then calm
    // and re-emergence.
    let points_before = engine.bout_points;
    let crowd = engine.centroid;
    run(
        &mut engine,
        crowd,
        false,
        SunPhase::Night,
        Front::Clear,
        40,
    );
    println!(
        "bandicoot staged crowd: alarms={} flights={} fleeing={} nest-hidden={} out={} joey_hides={} pts_before={} pts_after={} state={}",
        engine.alarms,
        engine.flights,
        engine.fleeing_count,
        engine.nest_hidden_count,
        engine.out_count,
        engine.joey_hides,
        points_before,
        engine.bout_points,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        800,
    );
    println!(
        "bandicoot staged re-emerge: reemergences={} out={} snuffling={} feeding={} finds={} litter trips={} pit bouts={} state={}",
        engine.reemergences,
        engine.out_count,
        engine.snuffling_count,
        engine.feeding_count,
        engine.finds,
        engine.litter_trips,
        engine.pit_bouts,
        engine.display_state(),
    );
    // The day: nest-hidden away, vanished.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Day,
        Front::Clear,
        600,
    );
    println!(
        "bandicoot staged day nest-hidden: nest-hidden={} out={} nest_rests={} nest_hidden_ticks={} stamina={} state={}",
        engine.nest_hidden_count,
        engine.out_count,
        engine.nest_rests,
        engine.nest_hidden_ticks,
        engine.mean_stamina,
        engine.display_state(),
    );
    // Heatwave dusk: nest shade. Frost night:
    // huddle with recovery after.
    run(
        &mut engine,
        far,
        false,
        SunPhase::Dusk,
        Front::Heatwave,
        400,
    );
    println!(
        "bandicoot staged heat shade: shade={} shade_sessions={} feeding={} mean_stamina={} state={}",
        engine.shade_count,
        engine.shade_sessions,
        engine.feeding_count,
        engine.mean_stamina,
        engine.display_state(),
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Frost,
        100,
    );
    run(
        &mut engine,
        far,
        false,
        SunPhase::Night,
        Front::Clear,
        200,
    );
    println!(
        "bandicoot staged frost huddle: huddle_sessions={} huddling={} out={} frost_recovery={} stamina={} state={}",
        engine.huddle_sessions,
        engine.huddling_count,
        engine.out_count,
        engine.frost_recovery,
        engine.mean_stamina,
        engine.display_state(),
    );
    let mut staged = BandicootEngine::default();
    staged.reset(42, 40, 20);
    staged.ensure(42, 40, 20);
    staged.add(
        Point { x: 20, y: 10 },
        BandicootCoat::PaleBarred,
        BandicootStage::Adult,
    );
    run(&mut staged, far, false, SunPhase::Night, Front::Clear, 5);
    println!(
        "bandicoot staged pale barred: coat={} glyph={:?} hud={:?}",
        BandicootCoat::PaleBarred.name(),
        staged.glyph_at(Point { x: 20, y: 10 }),
        staged.hud_label(),
    );
}

fn main() {
    beaver_playtest();
    bat_playtest();
    otter_playtest();
    wolf_playtest();
    lynx_playtest();
    bear_playtest();
    squirrel_playtest();
    mole_playtest();
    crane_playtest();
    weasel_playtest();
    boar_playtest();
    ant_playtest();
    heron_playtest();
    badger_playtest();
    aurora_playtest();
    frost_playtest();
    trophic_playtest();
    rabbit_playtest();
    fox_playtest();
    deer_playtest();
    owl_playtest();
    cricket_playtest();
    hedgehog_playtest();
    raccoon_playtest();
    skunk_playtest();
    opossum_playtest();
    porcupine_playtest();
    armadillo_playtest();
    platypus_playtest();
    pangolin_playtest();
    chameleon_playtest();
    axolotl_playtest();
    capybara_playtest();
    meerkat_playtest();
    kangaroo_playtest();
    wombat_playtest();
    echidna_playtest();
    koala_playtest();
    bilby_playtest();
    quokka_playtest();
    sugar_glider_playtest();
    devil_playtest();
    numbat_playtest();
    quoll_playtest();
    bandicoot_playtest();
    snail_playtest();
    dragonfly_playtest();
    frog_playtest();
    butterfly_playtest();
    tide_playtest();
    firefly_playtest();
    dew_playtest();
    burrow_playtest();
    aviary_playtest();
    pollinator_playtest();
    mycelium_playtest();
    fire_playtest();
    decay_playtest();
    echo_playtest();
    thermal_playtest();
    wind_playtest();
    flora_playtest();
    water_playtest();
    terrain_playtest();
    scent_playtest();
    chronicle_playtest();
    serpent_playtest();
    conductor_playtest();
    shadow_playtest();
    input_playtest();
    framebuffer_report();
    accessibility_report();
    academy_playtest();
    determinism_report();
    let args: Vec<String> = std::env::args().collect();
    let ticks: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let seeds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
    expedition_playtest(ticks.min(12_000));
    for mode in [
        GameMode::SinglePlayer,
        GameMode::CrackSealer,
        GameMode::PotholePatcher,
        GameMode::GuardrailInstaller,
    ] {
        for seed in 1..=seeds {
            play(mode, seed, ticks);
        }
    }
    ghost_race();
    replay_playtest();
}

#[expect(
    clippy::too_many_lines,
    reason = "staged aurora scenario, printed in full"
)]
fn aurora_playtest() {
    use snake_game::game::{
        AuroraEngine, AuroraFields, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged sky: a clear winter night over a
    // dark board with a pond strip. The Kp wave
    // builds to a substorm, the curtain paints
    // its arcs, and the head witnesses quietly,
    // charges to a discharge, and crosses a
    // whole arc. Before the Aurora Engine the
    // night was only a dimmer palette.
    let (w, h) = (40usize, 20usize);
    let sun = vec![40u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![5u8; w * h];
    let mut depth = vec![0u8; w * h];
    for y in 14..18 {
        for x in 8..32 {
            depth[y * w + x] = 2;
        }
    }
    let fields = AuroraFields {
        sun: &sun,
        flame: &flame,
        level: &level,
        depth: &depth,
    };
    let mut engine = AuroraEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 2, y: 18 };
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
            1,
            fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                let value =
                    engine.intensity_at(Point { x, y });
                if value == 0 {
                    ' '
                } else {
                    char::from_digit(u32::from(value), 10)
                        .unwrap_or('#')
                }
            })
            .collect();
        println!("aurora map | {row}");
    }
    println!(
        "aurora staged display: state={} kp={} vis={} lit={} bright={} corona={} reflected={} displays={} substorms={} peak_kp={} hush={} hud={:?}",
        engine.state.name(),
        engine.kp,
        engine.visibility,
        engine.lit_cells,
        engine.bright_cells,
        engine.corona_cells,
        engine.reflected_cells,
        engine.displays,
        engine.substorms,
        engine.peak_kp,
        engine.hush_ticks,
        engine.hud_label(),
    );
    // Witness + charge: follow the brightest cell
    // quietly until both verbs have paid.
    for _ in 0..600 {
        let mut head = corner;
        let mut best = 0;
        for y in 1..19u16 {
            for x in 1..39u16 {
                let value =
                    engine.intensity_at(Point { x, y });
                if value > best {
                    best = value;
                    head = Point { x, y };
                }
            }
        }
        engine.on_tick(
            head,
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
            1,
            fields,
        );
        if engine.witnesses >= 1 && engine.discharges >= 1 {
            break;
        }
    }
    println!(
        "aurora staged verbs: witnesses={} witness_pts={} discharges={} discharge_pts={} coronas={} charge={}",
        engine.witnesses,
        engine.witness_points,
        engine.discharges,
        engine.discharge_points,
        engine.coronas,
        engine.charge,
    );
    // Cross a whole arc along its brightest row,
    // then leave for the dark corner.
    let mut row = 10u16;
    let mut best = 0;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let value = engine.intensity_at(Point { x, y });
            if value > best {
                best = value;
                row = y;
            }
        }
    }
    for x in 1..39u16 {
        engine.on_tick(
            Point { x, y: row },
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
            1,
            fields,
        );
    }
    for _ in 0..5 {
        engine.on_tick(
            Point { x: 1, y: 19 },
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
            1,
            fields,
        );
    }
    println!(
        "aurora staged crossing: crossings={} crossing_pts={} rank={}",
        engine.crossings,
        engine.crossing_points,
        engine.rank(),
    );
    // Veil: a summer storm takes the sky back.
    engine.on_tick(
        corner,
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Storm,
        3,
        fields,
    );
    println!(
        "aurora staged veil: state={} lit={} veils={} peak_lit={}",
        engine.state.name(),
        engine.lit_cells,
        engine.veils,
        engine.peak_lit_cells,
    );
    assert!(engine.displays >= 1);
    assert!(engine.witnesses >= 1);
    assert!(engine.discharges >= 1);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged badger scenario, printed in full"
)]
fn badger_playtest() {
    use snake_game::game::{
        BadgerEngine, BadgerFields, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged clan: a dry flora-rich bank over a
    // worm-rich pasture. The clan founds its
    // sett, emerges at dusk while a yearling
    // digs, forages a rainy feast night, is
    // witnessed from the watch ring, and bolts
    // when the head sprints at the sett. Before
    // the Badger Engine dusk belonged to nobody.
    let (w, h) = (40usize, 20usize);
    let depth = vec![0u8; w * h];
    let flora = vec![120u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![6u8; w * h];
    let worm = vec![160u8; w * h];
    let fields = BadgerFields {
        depth: &depth,
        flora: &flora,
        flame: &flame,
        level: &level,
        worm: &worm,
    };
    let mut engine = BadgerEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine
                    .glyph_at(Point { x, y })
                    .unwrap_or(' ')
            })
            .collect();
        println!("badger map | {row}");
    }
    let (adults, yearlings, cubs) = engine.clan_counts();
    println!(
        "badger staged sett: state={} sett=({},{}) holes={} latrines={} clan={}A/{}Y/{}C out={} paths={} digs={} hud={:?}",
        engine.state.tag(),
        engine.sett.x,
        engine.sett.y,
        engine.entrances.len(),
        engine.latrines.len(),
        adults,
        yearlings,
        cubs,
        engine.surfaced,
        engine.path_cells(),
        engine.digs,
        engine.hud_label(),
    );
    // Witness from the watch ring, then a rainy
    // feast night of foraging.
    let watch = Point {
        x: (engine.sett.x + 6).min(38),
        y: engine.sett.y,
    };
    for _ in 0..120 {
        engine.on_tick(
            watch,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Rain,
            2,
            &[],
            fields,
        );
    }
    println!(
        "badger staged night: witnesses={} witness_pts={} plays={} feasts={} worms={} paths={} out={}",
        engine.witnesses,
        engine.witness_points,
        engine.plays,
        engine.feasts,
        engine.worms_eaten,
        engine.path_cells(),
        engine.surfaced,
    );
    // Tour the latrine ring in one night.
    let latrines = engine.latrines.clone();
    for pit in latrines {
        engine.on_tick(
            pit,
            false,
            SunPhase::Night,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    // Sprint at the sett: the clan bolts.
    let sett = engine.sett;
    engine.on_tick(
        sett,
        true,
        SunPhase::Night,
        Season::Spring,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "badger staged verbs: tours={} tour_pts={} alarms={} out={} state={} rank={}",
        engine.tours,
        engine.tour_points,
        engine.alarms,
        engine.surfaced,
        engine.state.tag(),
        engine.rank(),
    );
    // Dawn files everyone home.
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "badger staged dawn: nights={} out={} state={}",
        engine.nights_out,
        engine.surfaced,
        engine.state.tag(),
    );
    assert!(engine.founded);
    assert!(engine.digs >= 1);
    assert!(engine.worms_eaten > 0);
    assert!(engine.tours >= 1);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged bat scenario, printed in full"
)]
fn bat_playtest() {
    use snake_game::game::{
        BatEngine, BatFields, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged colony: canopy over a moth-rich
    // pond. The colony founds its roost, streams
    // out at dusk while a pup fledges, hawks a
    // clear feast night, is witnessed from the
    // watch ring, echo-locates the head, tours
    // the drinking spots, and scatters when the
    // head sprints at the roost. Before the Bat
    // Engine the night air belonged to nobody.
    let (w, h) = (40usize, 20usize);
    let mut depth = vec![0u8; w * h];
    for y in 14..18usize {
        for x in 4..36usize {
            depth[y * w + x] = 3;
        }
    }
    let flora = vec![140u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![7u8; w * h];
    let song = vec![90u8; w * h];
    let glow = vec![80u8; w * h];
    let fields = BatFields {
        depth: &depth,
        flora: &flora,
        flame: &flame,
        level: &level,
        song: &song,
        glow: &glow,
    };
    let mut engine = BatEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    for _ in 0..700 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("bat map | {row}");
    }
    let (adults, juveniles, pups) = engine.colony_counts();
    println!(
        "bat staged roost: state={} roost=({},{}) drinks={} colony={}A/{}J/{}P flying={} lanes={} echo={} fledges={} hud={:?}",
        engine.state.tag(),
        engine.roost.x,
        engine.roost.y,
        engine.drinks.len(),
        adults,
        juveniles,
        pups,
        engine.flying,
        engine.lane_cells(),
        engine.echo_cells(),
        engine.fledges,
        engine.hud_label(),
    );
    // Witness from the watch ring, then stand
    // in the sonar until the colony maps the head.
    let watch = Point {
        x: (engine.roost.x + 6).min(38),
        y: engine.roost.y,
    };
    for _ in 0..200 {
        engine.on_tick(
            watch,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..900 {
        let head = engine
            .colony
            .iter()
            .find(|b| b.flying)
            .map(|b| b.pos)
            .unwrap_or(corner);
        engine.on_tick(
            head,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "bat staged night: witnesses={} witness_pts={} echo_located={} echo_pts={} feasts={} moths={} buzzes={} sips={} pulses={} lanes={} flying={}",
        engine.witnesses,
        engine.witness_points,
        engine.echo_located,
        engine.echo_points,
        engine.feasts,
        engine.moths_eaten,
        engine.buzzes,
        engine.drinks_taken,
        engine.pulses,
        engine.lane_cells(),
        engine.flying,
    );
    // Tour the drinking spots in one night.
    let drinks = engine.drinks.clone();
    for spot in drinks {
        engine.on_tick(
            spot,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    // Sprint at the roost: the colony scatters.
    let roost = engine.roost;
    engine.on_tick(
        roost,
        true,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "bat staged verbs: tours={} tour_pts={} alarms={} flying={} state={} rank={}",
        engine.tours,
        engine.tour_points,
        engine.alarms,
        engine.flying,
        engine.state.tag(),
        engine.rank(),
    );
    // Rain grounds them; dawn streams everyone home.
    for _ in 0..300 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Rain,
            2,
            &[],
            fields,
        );
    }
    println!(
        "bat staged rain: state={} flying={}",
        engine.state.tag(),
        engine.flying,
    );
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "bat staged dawn: nights={} flying={} state={} guano={}",
        engine.nights_out,
        engine.flying,
        engine.state.tag(),
        engine.guano_at(engine.roost),
    );
    assert!(engine.founded);
    assert!(engine.fledges >= 1);
    assert!(engine.moths_eaten > 0);
    assert!(engine.tours >= 1);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged otter scenario, printed in full"
)]
fn otter_playtest() {
    use snake_game::game::{
        Front, OtterEngine, OtterFields, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged family: a fishy pond under a flora
    // bank. The family founds its holt, romps at
    // summer dawn in the rain while pups shoot
    // the mud slide, weans a pup at dusk, is
    // witnessed from the watch ring, splashes
    // the head in its wake, tours the fishing
    // holes, scatters when the head sprints at
    // the holt, shelters from a storm, fishes
    // the kept-open hole through winter ice,
    // and ambles home. Before the Otter Engine
    // nothing fished the pond.
    let (w, h) = (40usize, 20usize);
    let mut depth = vec![0u8; w * h];
    for y in 14..18usize {
        for x in 4..36usize {
            depth[y * w + x] = 3;
        }
    }
    let flow = vec![1i8; w * h];
    let flora = vec![140u8; w * h];
    let flame = vec![0u8; w * h];
    let level = vec![7u8; w * h];
    let ice = vec![0u8; w * h];
    let frogs = vec![1u8; w * h];
    let fields = OtterFields {
        depth: &depth,
        flow: &flow,
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        frogs: &frogs,
    };
    let mut engine = OtterEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    for _ in 0..700 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Rain,
            1,
            &[],
            fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("otter map | {row}");
    }
    let (adults, yearlings, pups) = engine.family_counts();
    println!(
        "otter staged holt: state={} holt=({},{}) slide=({},{}) holes={} family={}A/{}Y/{}P out={} lanes={} wake={} fish={} dives={} slides={} hud={:?}",
        engine.state.tag(),
        engine.holt.x,
        engine.holt.y,
        engine.slide.x,
        engine.slide.y,
        engine.holes.len(),
        adults,
        yearlings,
        pups,
        engine.out,
        engine.lane_cells(),
        engine.wake_cells(),
        engine.fish_caught,
        engine.dives,
        engine.slides,
        engine.hud_label(),
    );
    // Dusk: a pup weans while the family fishes.
    for _ in 0..700 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    // Witness from the watch ring, then stand
    // in the wake until the family splashes.
    let mut watch = corner;
    for y in 1..19u16 {
        for x in 1..39u16 {
            let dist = u32::from(x.abs_diff(engine.holt.x))
                + u32::from(y.abs_diff(engine.holt.y));
            if dist == 6 {
                watch = Point { x, y };
            }
        }
    }
    for _ in 0..200 {
        engine.on_tick(
            watch,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..900 {
        let head = engine
            .family
            .iter()
            .find(|o| o.out)
            .map(|o| o.pos)
            .unwrap_or(corner);
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "otter staged dusk: witnesses={} witness_pts={} splashed={} splash_pts={} rain_runs={} fish={} dives={} slides={} weanings={} lanes={} out={}",
        engine.witnesses,
        engine.witness_points,
        engine.splashed,
        engine.splash_points,
        engine.rain_runs,
        engine.fish_caught,
        engine.dives,
        engine.slides,
        engine.weanings,
        engine.lane_cells(),
        engine.out,
    );
    // Tour the fishing holes in one outing.
    let holes = engine.holes.clone();
    for hole in holes {
        engine.on_tick(
            hole,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    // Sprint at the holt: the family scatters.
    let holt = engine.holt;
    engine.on_tick(
        holt,
        true,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "otter staged verbs: tours={} tour_pts={} alarms={} out={} state={} rank={}",
        engine.tours,
        engine.tour_points,
        engine.alarms,
        engine.out,
        engine.state.tag(),
        engine.rank(),
    );
    // Storm shelters them in the holt.
    for _ in 0..300 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Storm,
            2,
            &[],
            fields,
        );
    }
    println!(
        "otter staged storm: state={} out={}",
        engine.state.tag(),
        engine.out,
    );
    // Winter dawn: ice seals all but the
    // kept-open hole, and the family fishes it.
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "otter staged ice: state={} locked={} ice_dives={} out={} fish={}",
        engine.state.tag(),
        engine.locked_holes,
        engine.ice_dives,
        engine.out,
        engine.fish_caught,
    );
    // Midday: everyone ambles home to rest.
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "otter staged day: outings={} out={} state={} mud={}",
        engine.outings,
        engine.out,
        engine.state.tag(),
        engine.mud_at(engine.slide),
    );
    assert!(engine.founded);
    assert!(engine.slides >= 1);
    assert!(engine.fish_caught > 0);
    assert!(engine.tours >= 1);
    assert!(engine.ice_dives >= 1);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged wolf scenario, printed in full"
)]
fn wolf_playtest() {
    use snake_game::game::{
        Front, Season, SunPhase, WolfEngine, WolfFields,
    };
    use snake_game::snake::Point;
    // Staged pack: a prey-rich meadow. The pack
    // founds its den, gathers and choruses at
    // summer dusk (rival answering), hunts with
    // stamina chases to takedowns, feeds pups,
    // is witnessed from the watch ring, marks
    // the head standing in the scent ring,
    // tours the boundary posts, scatters when
    // the head sprints at the den, shelters
    // from a storm, huddles on a fed winter
    // night, and trots home. Before the Wolf
    // Pack Engine nothing hunted as a pack.
    let (w, h) = (40usize, 20usize);
    let flora = vec![160u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] = u8::try_from(12 - y / 2).unwrap_or(0);
        }
    }
    let ice = vec![0u8; w * h];
    let depth = vec![0u8; w * h];
    let prey_animals = vec![1u8; w * h];
    let fields = WolfFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        prey_animals: &prey_animals,
    };
    let mut engine = WolfEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine.hunger = 90;
    let corner = Point { x: 1, y: 18 };
    // Day tick to found, then watch-ring head
    // for the dusk chorus.
    engine.on_tick(
        corner,
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    let watch = Point {
        x: (engine.den.x + 6).min(38),
        y: engine.den.y,
    };
    for _ in 0..80 {
        engine.on_tick(
            watch,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("wolf map | {row}");
    }
    let (alphas, hunters, yearlings, pups) = engine.pack_counts();
    println!(
        "wolf staged den: state={} den=({},{}) rendezvous=({},{}) posts={} grounds={} pack={}A/{}H/{}Y/{}P out={} trails={} sign={} hunger={} hud={:?}",
        engine.state.tag(),
        engine.den.x,
        engine.den.y,
        engine.rendezvous.x,
        engine.rendezvous.y,
        engine.posts.len(),
        engine.grounds.len(),
        alphas,
        hunters,
        yearlings,
        pups,
        engine.out,
        engine.trail_cells(),
        engine.sign_cells(),
        engine.hunger,
        engine.hud_label(),
    );
    println!(
        "wolf staged hunt: choruses={} rival={} chorus_wit={} chorus_pts={} chases={} takedowns={} escapes={} pup_feeds={} pup_plays={} weanings={}",
        engine.choruses,
        engine.rival_answers,
        engine.chorus_witnesses,
        engine.chorus_points,
        engine.chases,
        engine.takedowns,
        engine.escapes,
        engine.pup_feedings,
        engine.pup_plays,
        engine.weanings,
    );
    assert!(engine.founded);
    assert!(engine.choruses >= 1);
    assert!(engine.rival_answers >= 1);
    assert!(engine.chorus_witnesses >= 1);
    assert!(engine.takedowns > 0);
    assert!(engine.pup_feedings > 0);
    // Marked: stand on a scent post.
    let post = engine.posts[0];
    for _ in 0..80 {
        engine.on_tick(
            post,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    // Boundary tour: visit every post.
    let posts = engine.posts.clone();
    for post in &posts {
        for _ in 0..3 {
            engine.on_tick(
                *post,
                false,
                SunPhase::Night,
                Season::Summer,
                Front::Clear,
                1,
                &[],
                fields,
            );
        }
    }
    println!(
        "wolf staged verbs: marked={} marked_pts={} tours={} tour_pts={} trail_runs={} rank={}",
        engine.marked,
        engine.marked_points,
        engine.tours,
        engine.tour_points,
        engine.trail_runs,
        engine.rank(),
    );
    assert!(engine.marked >= 1);
    assert!(engine.tours >= 1);
    // Scatter: sprint at the den.
    let den = engine.den;
    engine.on_tick(
        den,
        true,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "wolf staged scatter: alarms={} out={} state={}",
        engine.alarms,
        engine.out,
        engine.state.tag(),
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
    // Storm shelters; winter night huddles fed.
    for _ in 0..200 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Storm,
            1,
            &[],
            fields,
        );
    }
    println!(
        "wolf staged storm: state={} out={}",
        engine.state.tag(),
        engine.out,
    );
    assert_eq!(engine.state.tag(), "sheltering");
    engine.hunger = 5;
    let mut saw_huddle = false;
    for _ in 0..300 {
        engine.hunger = engine.hunger.min(10);
        engine.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
        saw_huddle |= engine.state.tag() == "huddling";
    }
    println!(
        "wolf staged winter: huddled={} state={} out={}",
        saw_huddle,
        engine.state.tag(),
        engine.out,
    );
    assert!(saw_huddle);
    for _ in 0..400 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "wolf staged day: outings={} out={} state={} earth={}",
        engine.outings,
        engine.out,
        engine.state.tag(),
        engine.earth_at(engine.den),
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "staged lynx scenario, printed in full"
)]
fn lynx_playtest() {
    use snake_game::game::{
        Front, LynxEngine, LynxFields, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged cat: a prey-rich meadow. The
    // resident founds its rocky den, patrols
    // the scrape circuit at summer dusk,
    // stalks a covert and pounces, feeds from
    // the kill cache over bouts, is witnessed
    // at kitten play and a fresh scrape, tours
    // the posts, scatters when the head sprints
    // at the den, shelters from a storm, hunts
    // hares on snowshoes in winter while the
    // mate courts, and rests at midday. Before
    // the Lynx Engine nothing hunted alone.
    let (w, h) = (40usize, 20usize);
    let flora = vec![160u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] = u8::try_from(12 - y / 2).unwrap_or(0);
        }
    }
    let ice = vec![0u8; w * h];
    let depth = vec![0u8; w * h];
    let prey_animals = vec![1u8; w * h];
    let fields = LynxFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        prey_animals: &prey_animals,
    };
    let mut engine = LynxEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    engine.hunger = 90;
    let corner = Point { x: 1, y: 18 };
    engine.on_tick(
        corner,
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[],
        &[],
        fields,
    );
    // Kitten play witnessed from the watch ring
    // while the resident rests at midday.
    let watch = Point {
        x: (engine.den.x + 6).min(38),
        y: engine.den.y,
    };
    for _ in 0..300 {
        engine.on_tick(
            watch,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            &[],
            fields,
        );
    }
    for _ in 0..3_600 {
        engine.hunger = engine.hunger.max(70);
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            &[],
            fields,
        );
        if engine.kills >= 1
            && engine.cache_feedings >= 1
            && engine.patrols >= 1
        {
            break;
        }
    }
    for y in 1..19u16 {
        let row: String = (1..39u16)
            .map(|x| {
                engine.glyph_at(Point { x, y }).unwrap_or(' ')
            })
            .collect();
        println!("lynx map | {row}");
    }
    let (resident, mate, kittens, dispersers) =
        engine.household_counts();
    println!(
        "lynx staged den: state={} den=({},{}) lookout=({},{}) posts={} coverts={} home={}R/{}M/{}K/{}D out={} circuit={} scrapes={} hunger={} cache={} hud={:?}",
        engine.state.tag(),
        engine.den.x,
        engine.den.y,
        engine.lookout.x,
        engine.lookout.y,
        engine.posts.len(),
        engine.coverts.len(),
        resident,
        mate,
        kittens,
        dispersers,
        engine.out,
        engine.circuit_cells(),
        engine.scrape_cells(),
        engine.hunger,
        engine.cache_amount,
        engine.hud_label(),
    );
    println!(
        "lynx staged hunt: patrols={} scrapes={} stalks={} pounces={} kills={} escapes={} cache_feeds={} kitten_feeds={} kitten_plays={} play_wit={}",
        engine.patrols,
        engine.scrapes,
        engine.stalks,
        engine.pounces,
        engine.kills,
        engine.escapes,
        engine.cache_feedings,
        engine.kitten_feedings,
        engine.kitten_plays,
        engine.play_witnesses,
    );
    assert!(engine.founded);
    assert!(engine.patrols >= 1);
    assert!(engine.kills >= 1);
    assert!(engine.cache_feedings >= 1);
    assert!(engine.play_witnesses >= 1);
    // Fresh scrape + post tour.
    let post = engine.posts[0];
    for _ in 0..80 {
        engine.on_tick(
            post,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            &[],
            fields,
        );
    }
    let posts = engine.posts.clone();
    for post in &posts {
        for _ in 0..3 {
            engine.on_tick(
                *post,
                false,
                SunPhase::Night,
                Season::Summer,
                Front::Clear,
                1,
                &[],
                &[],
                &[],
                fields,
            );
        }
    }
    println!(
        "lynx staged verbs: scrape_reads={} scrape_pts={} tours={} tour_pts={} circuit_runs={} rank={}",
        engine.scrape_reads,
        engine.scrape_points,
        engine.tours,
        engine.tour_points,
        engine.circuit_runs,
        engine.rank(),
    );
    assert!(engine.scrape_reads >= 1);
    assert!(engine.tours >= 1);
    // Scatter: sprint at the den.
    let den = engine.den;
    engine.on_tick(
        den,
        true,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[],
        &[],
        fields,
    );
    println!(
        "lynx staged scatter: alarms={} out={} state={}",
        engine.alarms,
        engine.out,
        engine.state.tag(),
    );
    assert!(engine.alarms >= 1);
    assert_eq!(engine.out, 0);
    // Storm shelters.
    for _ in 0..200 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Storm,
            1,
            &[],
            &[],
            &[],
            fields,
        );
    }
    println!(
        "lynx staged storm: state={} out={}",
        engine.state.tag(),
        engine.out,
    );
    assert_eq!(engine.state.tag(), "sheltering");
    // Winter: mate courts, snowshoe hare hunts.
    let snowy_ice = vec![9u8; w * h];
    let snowy = LynxFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &snowy_ice,
        depth: &depth,
        prey_animals: &prey_animals,
    };
    for _ in 0..1_800 {
        engine.hunger = engine.hunger.max(80);
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Winter,
            Front::Snowfall,
            1,
            &[],
            &[],
            &[],
            snowy,
        );
        if engine.snow_pounces >= 1 && engine.courtships >= 1 {
            break;
        }
    }
    println!(
        "lynx staged winter: mate={} courtships={} snow_pounces={} snowshoe={} state={}",
        engine.household_counts().1,
        engine.courtships,
        engine.snow_pounces,
        engine.snowshoe,
        engine.state.tag(),
    );
    assert_eq!(engine.household_counts().1, 1);
    assert!(engine.courtships >= 1);
    assert!(engine.snow_pounces >= 1);
    for _ in 0..400 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            &[],
            fields,
        );
    }
    println!(
        "lynx staged day: outings={} out={} state={} resident={:?} lookout={:?}",
        engine.outings,
        engine.out,
        engine.state.tag(),
        (engine.resident_pos().x, engine.resident_pos().y),
        (engine.lookout.x, engine.lookout.y),
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "staged bear scenario, printed in full"
)]
fn squirrel_playtest() {
    use snake_game::game::{
        CacheState, Front, SQUIRREL_MAST_ACORN,
        SQUIRREL_MAST_HAZEL, SQUIRREL_MAST_PINECONE, Season,
        SquirrelEngine, SquirrelFields, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged squirrel: a rich wood. The resident
    // founds its drey and mast-tree circuit,
    // hyper-hoards through autumn (bury witness
    // from the ring), digs stores up through
    // winter while thieves rob and memory
    // leaks, sprouts the forgotten caches in
    // spring with kits in the drey, reads dig
    // sign, tours the trees, barks at a fox,
    // and scatters when the head sprints at
    // the drey. Before the Squirrel Engine
    // nothing scatter-hoarded.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(12 - y / 2).unwrap_or(0);
            if x >= 36 {
                depth[y * w + x] = 1;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let fields = SquirrelFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
    };
    let mut engine = SquirrelEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Autumn hyper-hoarding, ring-followed so a
    // bury is witnessed.
    for _ in 0..2400 {
        let head = ring_of(engine.resident_pos());
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("squirrel map | {row}");
    }
    let kinds = [
        engine.trees_of_kind(SQUIRREL_MAST_ACORN),
        engine.trees_of_kind(SQUIRREL_MAST_HAZEL),
        engine.trees_of_kind(SQUIRREL_MAST_PINECONE),
    ];
    println!(
        "squirrel staged autumn: state={} drey=({},{}) perch=({},{}) trees={} kinds={}/{}/{} family={}R/{}K/{}J out={} routes={} dig={} gathered={} buried={} stores={} forgotten={} stolen={} condition={} bury_wit={} hud={:?}",
        engine.state.tag(),
        engine.drey.x,
        engine.drey.y,
        engine.perch.x,
        engine.perch.y,
        engine.trees.len(),
        kinds[0],
        kinds[1],
        kinds[2],
        engine.family_counts().0,
        engine.family_counts().1,
        engine.family_counts().2,
        engine.out,
        engine.route_cells(),
        engine.dig_cells(),
        engine.gathered,
        engine.buried,
        engine.stores(),
        engine.caches_in(CacheState::Forgotten),
        engine.stolen,
        engine.condition,
        engine.bury_witnesses,
        engine.hud_label(),
    );
    // Winter: dig-ups by memory, theft, forgetting.
    for _ in 0..2400 {
        let head = ring_of(engine.resident_pos());
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "squirrel staged winter: state={} retrieved={} eaten={} stores={} forgotten={} stolen={} retrieval_wit={} condition={}",
        engine.state.tag(),
        engine.retrieved,
        engine.eaten,
        engine.stores(),
        engine.caches_in(CacheState::Forgotten),
        engine.stolen,
        engine.retrieval_witnesses,
        engine.condition,
    );
    // Spring: forgotten caches sprout, kits play.
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "squirrel staged spring: state={} sprouted={} saplings={} pending={} kits={} kit_plays={} dispersals={}",
        engine.state.tag(),
        engine.sprouted,
        engine.sapling_cells(),
        engine.pending_sprouts.len(),
        engine.family_counts().1,
        engine.kit_plays,
        engine.dispersals,
    );
    // Verbs: dig sign, tree tour, bark, scatter.
    let spot = Point { x: 20, y: 10 };
    for _ in 0..60 {
        engine.set_dig(spot, 9);
        engine.on_tick(
            spot,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let trees = engine.trees.clone();
    for tree in &trees {
        engine.on_tick(
            *tree,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..120 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..30 {
        if engine.barks > 0 {
            break;
        }
        let resident = engine.resident_pos();
        let fox = Point {
            x: (resident.x + 4).min(38),
            y: resident.y.min(18),
        };
        let head = ring_of(resident);
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[fox],
            fields,
        );
    }
    let bark_state = engine.state.tag();
    for _ in 0..400 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let drey = engine.drey;
    engine.on_tick(
        drey,
        true,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "squirrel staged verbs: sign_reads={} sign_pts={} tours={} tour_pts={} barks={} bark_wit={} bark_state={} alarms={} out={} state={} rank={}",
        engine.sign_reads,
        engine.sign_points,
        engine.tours,
        engine.tour_points,
        engine.barks,
        engine.bark_witnesses,
        bark_state,
        engine.alarms,
        engine.out,
        engine.state.tag(),
        engine.rank(),
    );
    // Storm shelters the drey.
    let mut storm = SquirrelEngine::default();
    storm.reset(42, 40, 20);
    storm.ensure(42, 40, 20);
    for _ in 0..300 {
        storm.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Storm,
            1,
            &[],
            fields,
        );
    }
    println!(
        "squirrel staged storm: state={} out={} buried={}",
        storm.state.tag(),
        storm.out,
        storm.buried,
    );
}

fn mole_playtest() {
    use snake_game::game::{
        Front, MOLE_WORM_BRANDLING, MOLE_WORM_LOB,
        MOLE_WORM_REDHEAD, MoleEngine, MoleFields, Season,
        SunPhase, WormState,
    };
    use snake_game::snake::Point;
    // Staged mole: rich moist pasture. The
    // resident founds its nest and main runs,
    // digs feeding runs through autumn dawns
    // (hill witness from the ring), eats the
    // larder through winter, raises pups in
    // spring, reads heave, tours the grounds,
    // dives deep from a fox, scatters when the
    // head sprints at the nest, and floods in
    // storm rain on low ground. Before the
    // Mole Engine nothing dug.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(12 - y / 2).unwrap_or(0);
            if x >= 36 {
                depth[y * w + x] = 1;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let fields = MoleFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
    };
    let mut engine = MoleEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Autumn digging and hauling, ring-followed
    // so a hill or haul is witnessed.
    for _ in 0..3600 {
        let head = ring_of(engine.resident_pos());
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Autumn,
            Front::Rain,
            1,
            &[],
            fields,
        );
    }
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("mole map | {row}");
    }
    let kinds = [
        engine.grounds_of_kind(MOLE_WORM_LOB),
        engine.grounds_of_kind(MOLE_WORM_BRANDLING),
        engine.grounds_of_kind(MOLE_WORM_REDHEAD),
    ];
    println!(
        "mole staged autumn: state={} nest=({},{}) larder=({},{}) grounds={} kinds={}/{}/{} family={}R/{}M/{}P/{}J out={} tunnels={} runs={} heave={} hills={} dug={} raised={} caught={} stored={} stores={} escaped={} condition={} hill_wit={} haul_wit={} hud={:?}",
        engine.state.tag(),
        engine.nest.x,
        engine.nest.y,
        engine.larder.x,
        engine.larder.y,
        engine.grounds.len(),
        kinds[0],
        kinds[1],
        kinds[2],
        engine.family_counts().0,
        engine.family_counts().1,
        engine.family_counts().2,
        engine.family_counts().3,
        engine.out,
        engine.tunnel_cells(),
        engine.run_cells(),
        engine.heave_cells(),
        engine.hill_cells(),
        engine.dug_cells,
        engine.hills_raised,
        engine.caught,
        engine.stored,
        engine.stores(),
        engine.worms_in(WormState::Escaped),
        engine.condition,
        engine.hill_witnesses,
        engine.haul_witnesses,
        engine.hud_label(),
    );
    // Winter: deep work and larder meals.
    for _ in 0..2400 {
        let head = ring_of(engine.resident_pos());
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "mole staged winter: state={} meals={} eaten={} stores={} escaped={} deep={} condition={}",
        engine.state.tag(),
        engine.larder_meals,
        engine.eaten,
        engine.stores(),
        engine.worms_in(WormState::Escaped),
        u8::from(engine.working_deep),
        engine.condition,
    );
    // Spring: mate and pups in the nest.
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "mole staged spring: state={} mate={} pups={} pup_plays={} litters={} dispersals={}",
        engine.state.tag(),
        engine.family_counts().1,
        engine.family_counts().2,
        engine.pup_plays,
        engine.litters,
        engine.dispersals,
    );
    // Verbs: heave sign, ground tour, deep
    // dive, scatter.
    let spot = Point { x: 20, y: 10 };
    for _ in 0..60 {
        engine.set_heave(spot, 9);
        engine.on_tick(
            spot,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let grounds = engine.grounds.clone();
    for ground in &grounds {
        engine.on_tick(
            *ground,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..120 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..60 {
        if engine.dives > 0 {
            break;
        }
        let resident = engine.resident_pos();
        let fox = Point {
            x: (resident.x + 4).min(38),
            y: resident.y.min(18),
        };
        let head = ring_of(resident);
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[fox],
            fields,
        );
    }
    let dive_state = engine.state.tag();
    for _ in 0..400 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let nest = engine.nest;
    engine.on_tick(
        nest,
        true,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    println!(
        "mole staged verbs: sign_reads={} sign_pts={} tours={} tour_pts={} dives={} deep_wit={} dive_state={} alarms={} out={} state={} rank={}",
        engine.sign_reads,
        engine.sign_points,
        engine.tours,
        engine.tour_points,
        engine.dives,
        engine.deep_witnesses,
        dive_state,
        engine.alarms,
        engine.out,
        engine.state.tag(),
        engine.rank(),
    );
    // Flood: low ground, storm rain, shallow
    // runs slump and the larder is threatened.
    let low_level = vec![2u8; w * h];
    let wet_depth = vec![2u8; w * h];
    let flood_fields = MoleFields {
        flora: &flora,
        flame: &flame,
        level: &low_level,
        ice: &ice,
        depth: &wet_depth,
    };
    let mut flood = MoleEngine::default();
    flood.reset(42, 40, 20);
    flood.ensure(42, 40, 20);
    for _ in 0..1800 {
        flood.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Autumn,
            Front::Rain,
            3,
            &[],
            flood_fields,
        );
    }
    println!(
        "mole staged flood: state={} flooded={} collapsed={} drowned={} stores={} tunnels={}",
        flood.state.tag(),
        flood.flooded_cells(),
        flood.collapsed,
        flood.drowned,
        flood.stores(),
        flood.tunnel_cells(),
    );
}

fn bear_playtest() {
    use snake_game::game::{
        BEAR_GROUND_FISHING, BearEngine, BearFields, BearMood,
        BearRole, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged bear: a rich meadow with a shallow
    // fishing strip. The resident founds its
    // den, emerges in spring with cubs (witness
    // verb), plays witness at summer dawn,
    // fishes the shallows, reads claw sign,
    // tours the rub trees, scatters when the
    // head sprints at the den, fattens through
    // autumn hyperphagia, sleeps through
    // winter, stirs on a mild day, and wakes
    // in alarm when disturbed. Before the Bear
    // Engine nothing had a seasonal absence.
    let (w, h) = (40usize, 20usize);
    let flora = vec![160u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(12 - y / 2).unwrap_or(0);
            if x >= 34 {
                depth[y * w + x] = 1;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let forage_animals = vec![1u8; w * h];
    let fields = BearFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        forage_animals: &forage_animals,
    };
    let mut engine = BearEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    // Spring emergence, witnessed from the ring.
    engine.on_tick(
        corner,
        false,
        SunPhase::Day,
        Season::Spring,
        Front::Clear,
        1,
        &[],
        &[],
        fields,
    );
    let ring = Point {
        x: (engine.den.x + 6).min(38),
        y: engine.den.y.min(18),
    };
    for _ in 0..80 {
        engine.on_tick(
            ring,
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    // ASCII den map.
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("bear map | {row}");
    }
    println!(
        "bear staged emergence: state={} den=({},{}) daybed=({},{}) trees={} grounds={} fishing={} family={}R/{}M/{}C/{}Y out={} paths={} sign={} fat={} emergence_wit={} hud={:?}",
        engine.state.tag(),
        engine.den.x,
        engine.den.y,
        engine.daybed.x,
        engine.daybed.y,
        engine.rub_trees.len(),
        engine.grounds.len(),
        engine.grounds_of_kind(BEAR_GROUND_FISHING),
        engine.family_counts().0,
        engine.family_counts().1,
        engine.family_counts().2,
        engine.family_counts().3,
        engine.out,
        engine.path_cells(),
        engine.sign_cells(),
        engine.fat,
        engine.emergence_witnesses,
        engine.hud_label(),
    );
    // Summer dawn: cub play witnessed, then a
    // fishing strike staged at the shallows.
    for _ in 0..120 {
        engine.on_tick(
            ring,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    let fishing = engine
        .grounds
        .iter()
        .zip(&engine.ground_kinds)
        .find(|(_, kind)| **kind == BEAR_GROUND_FISHING)
        .map(|(ground, _)| *ground)
        .unwrap_or(engine.den);
    let fish_head = Point {
        x: fishing.x.saturating_sub(6).max(1),
        y: fishing.y,
    };
    for _ in 0..60 {
        if engine.fishing_witnesses > 0 {
            break;
        }
        for bear in &mut engine.family {
            if bear.role == BearRole::Resident {
                bear.out = true;
                bear.pos = fishing;
                bear.target = fishing;
                bear.mood = BearMood::Waiting;
                bear.busy_ticks = 1;
            }
        }
        engine.hunger = 90;
        engine.on_tick(
            fish_head,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "bear staged summer: play_wit={} fishing_catches={} fishing_wit={} strikes={} misses={} bouts={} fat={}",
        engine.play_witnesses,
        engine.fishing_catches,
        engine.fishing_witnesses,
        engine.strikes,
        engine.misses,
        engine.feedings,
        engine.fat,
    );
    // Sign read + rub-tree tour + scatter.
    let tree = engine.rub_trees[0];
    for _ in 0..60 {
        engine.on_tick(
            tree,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    let trees = engine.rub_trees.clone();
    for tree in &trees {
        engine.on_tick(
            *tree,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "bear staged verbs: sign_reads={} sign_pts={} tours={} tour_pts={} path_runs={} rank={}",
        engine.sign_reads,
        engine.sign_points,
        engine.tours,
        engine.tour_points,
        engine.path_runs,
        engine.rank(),
    );
    for _ in 0..200 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    let den = engine.den;
    engine.on_tick(
        den,
        true,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[],
        fields,
    );
    println!(
        "bear staged scatter: alarms={} out={} state={}",
        engine.alarms,
        engine.out,
        engine.state.tag(),
    );
    // Autumn hyperphagia: one season of days.
    let fat_before = engine.fat;
    for _ in 0..720 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "bear staged autumn: fat {} -> {} bouts={} berry={} digging={} rounds={} rubs={} state={}",
        fat_before,
        engine.fat,
        engine.feedings,
        engine.berry_bouts,
        engine.digging_bouts,
        engine.rounds,
        engine.rubs,
        engine.state.tag(),
    );
    // Winter: denning, hibernation drain, a
    // mild stir, and a wake in alarm.
    for _ in 0..360 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Snowfall,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "bear staged winter: state={} out={} fat={} hibernation_ticks={}",
        engine.state.tag(),
        engine.out,
        engine.fat,
        engine.hibernation_ticks,
    );
    engine.stir_cooldown = 0;
    for _ in 0..10 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "bear staged stir: state={} out={} stirs={} fat={}",
        engine.state.tag(),
        engine.out,
        engine.stirs,
        engine.fat,
    );
    for _ in 0..400 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Snowfall,
            1,
            &[],
            &[],
            fields,
        );
    }
    engine.on_tick(
        den,
        true,
        SunPhase::Day,
        Season::Winter,
        Front::Snowfall,
        1,
        &[],
        &[],
        fields,
    );
    println!(
        "bear staged wake: state={} out={} wake_alarms={} fat={} rank={}",
        engine.state.tag(),
        engine.out,
        engine.wake_alarms,
        engine.fat,
        engine.rank(),
    );
}

fn crane_playtest() {
    use snake_game::game::{
        CRANE_GROUND_MARSH, CRANE_GROUND_MEADOW,
        CRANE_GROUND_STUBBLE, CraneEngine, CraneFields, Front,
        Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged crane: rich wetland. The skein
    // arrives from the south in spring
    // (witnessed from the ring), dances at
    // summer dawn with colts imitating, stages
    // and fattens through autumn, circles on
    // thermals and departs southbound, and
    // winter leaves an empty roost of feather
    // sign. Verbs: feather sign, ground tour,
    // vigilance, flush. Before the Crane
    // Migration Engine nothing arrived or left.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(10 - y / 3).unwrap_or(0);
            if x >= 32 {
                depth[y * w + x] = 1;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let wind_x = vec![0i8; w * h];
    let wind_y = vec![0i8; w * h];
    let fields = CraneFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        wind_x: &wind_x,
        wind_y: &wind_y,
    };
    let mut engine = CraneEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Spring arrival, ring-followed so the
    // crossing is witnessed.
    let mut arrival_ticks = 0u32;
    for ticks in 1..900u32 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.arrivals >= 1 {
            arrival_ticks = ticks;
            break;
        }
    }
    assert!(engine.arrivals >= 1, "spring arrival lands");
    assert!(engine.skein_witnesses >= 1, "crossing witnessed");
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("crane map | {row}");
    }
    let kinds = [
        engine.grounds_of_kind(CRANE_GROUND_STUBBLE),
        engine.grounds_of_kind(CRANE_GROUND_MARSH),
        engine.grounds_of_kind(CRANE_GROUND_MEADOW),
    ];
    println!(
        "crane staged spring: state={} roost=({},{}) nest=({},{}) grounds={} kinds={}/{}/{} flock={}A/{}J/{}C present={} arrival_ticks={} skein_wit={} lanes={} feather={} hud={:?}",
        engine.state.tag(),
        engine.roost.x,
        engine.roost.y,
        engine.nest.x,
        engine.nest.y,
        engine.grounds.len(),
        kinds[0],
        kinds[1],
        kinds[2],
        engine.flock_counts().0,
        engine.flock_counts().1,
        engine.flock_counts().2,
        engine.present,
        arrival_ticks,
        engine.skein_witnesses,
        engine.lane_cells(),
        engine.feather_cells(),
        engine.hud_label(),
    );
    // Summer: colts, dawn dance witnessed.
    for _ in 0..10 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    for _ in 0..300 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "crane staged summer: state={} colts={} dances={} dance_wit={} imitations={} bugles={}",
        engine.state.tag(),
        engine.flock_counts().2,
        engine.dances,
        engine.dance_witnesses,
        engine.imitations,
        engine.bugles,
    );
    assert!(engine.dances >= 1, "dawn dance happens");
    // Autumn: staging, fattening, departure.
    let fat_before = engine.fat;
    for _ in 0..4200 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.departures >= 1 {
            break;
        }
    }
    println!(
        "crane staged autumn: state={} fat={}->{} feeds={} gleaned={} circles={} rotations={} departures={} present={} here={}",
        engine.state.tag(),
        fat_before,
        engine.fat,
        engine.feeds,
        engine.gleaned,
        engine.circles,
        engine.rotations,
        engine.departures,
        engine.present,
        u8::from(engine.here),
    );
    assert_eq!(engine.departures, 1, "autumn departure leaves");
    assert_eq!(engine.present, 0, "board empty after departure");
    // Winter: absence, feather sign only.
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    println!(
        "crane staged winter: state={} present={} adults={} feather={} straggler={}",
        engine.state.tag(),
        engine.present,
        engine.flock_counts().0,
        engine.feather_cells(),
        u8::from(engine.straggler),
    );
    assert_eq!(engine.flock_counts().0, 0, "no adults in winter");
    // Verbs on a fresh summer flock: sign,
    // tour, vigilance, flush.
    let mut verbs = CraneEngine::default();
    verbs.reset(42, 40, 20);
    verbs.ensure(42, 40, 20);
    verbs.on_tick(
        corner,
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    let spot = Point { x: 5, y: 5 };
    for _ in 0..60 {
        verbs.set_feather(spot, 9);
        verbs.on_tick(
            spot,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let grounds = verbs.grounds.clone();
    for ground in &grounds {
        verbs.on_tick(
            *ground,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let fox = Point {
        x: (verbs.center.x + 5).min(38),
        y: verbs.center.y.min(18),
    };
    verbs.on_tick(
        corner,
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[fox],
        fields,
    );
    let vigilance = verbs.vigilance;
    let head = ring_of(verbs.center);
    let nest = verbs.nest;
    verbs.on_tick(
        head,
        false,
        SunPhase::Night,
        Season::Summer,
        Front::Clear,
        1,
        &[nest],
        fields,
    );
    println!(
        "crane staged verbs: sign_reads={} tours={} vigilance={} alarms={} flush_wit={} state={} rank={}",
        verbs.sign_reads,
        verbs.tours,
        vigilance,
        verbs.alarms,
        verbs.flush_witnesses,
        verbs.state.tag(),
        verbs.rank(),
    );
    assert!(verbs.sign_reads >= 1, "feather sign reads");
    assert!(verbs.tours >= 1, "ground tour latches");
    assert!(verbs.alarms >= 1, "nest predator flushes");
    // Storm holds the departure.
    let mut storm = CraneEngine::default();
    storm.reset(42, 40, 20);
    storm.ensure(42, 40, 20);
    for _ in 0..2800 {
        storm.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Storm,
            1,
            &[],
            fields,
        );
    }
    println!(
        "crane staged storm: state={} delays={} departures={} here={}",
        storm.state.tag(),
        storm.delays,
        storm.departures,
        u8::from(storm.here),
    );
    assert!(storm.delays >= 1, "storm delays departure");
    assert_eq!(storm.departures, 0);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged weasel: summer, autumn, winter, verbs, storm"
)]
fn weasel_playtest() {
    use snake_game::game::{
        Front, Season, SunPhase, WEASEL_GROUND_WARREN,
        WeaselEngine, WeaselFields,
    };
    use snake_game::snake::Point;
    // Staged weasel: rich circuit land with a
    // rabbit colony. Summer kits and burrow
    // dives, the war-dance, autumn moult and
    // caching, winter ermine in snow, and the
    // scent/run/tour/scatter verbs. Before the
    // Weasel Engine nothing hunted inside the
    // warren and no coat turned white.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    let mut rabbits = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(10 - y / 3).unwrap_or(0);
            if x >= 34 {
                depth[y * w + x] = 1;
            }
            if (8..=12).contains(&x) && (3..=7).contains(&y) {
                rabbits[y * w + x] = 6;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let fields = WeaselFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        rabbits: &rabbits,
    };
    let mut engine = WeaselEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Summer: kits, circuit, dives, dance —
    // ring-followed so witnesses can land.
    for _ in 0..12000 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            0,
            fields,
        );
        if engine.dives >= 1
            && engine.kills >= 1
            && engine.dances >= 1
        {
            break;
        }
    }
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("weasel map | {row}");
    }
    println!(
        "weasel staged summer: state={} den=({},{}) grounds={} household={}R/{}M/{}K coat={} {}% hunts={} dives={} kills={} escapes={} dances={} marks={} caches={} larder={} dive_wit={} dance_wit={} runs={} scent={} hud={:?}",
        engine.state.tag(),
        engine.den.x,
        engine.den.y,
        engine.grounds.len(),
        engine.household_counts().0,
        engine.household_counts().1,
        engine.household_counts().2,
        engine.coat().name(),
        engine.coat_white,
        engine.hunts,
        engine.dives,
        engine.kills,
        engine.escapes,
        engine.dances,
        engine.marks,
        engine.caches,
        engine.larder,
        engine.dive_witnesses,
        engine.dance_witnesses,
        engine.run_cells(),
        engine.scent_cells(),
        engine.hud_label(),
    );
    assert_eq!(engine.grounds.len(), 6);
    assert!(engine.household_counts().2 >= 3, "summer kits");
    assert!(engine.hunts >= 1, "circuit hunted");
    // Autumn: moult toward ermine, mate gone.
    for _ in 0..1500 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            0,
            fields,
        );
    }
    println!(
        "weasel staged autumn: state={} coat={} {}% mates={} dispersals={} caches={} larder={}",
        engine.state.tag(),
        engine.coat().name(),
        engine.coat_white,
        engine.household_counts().1,
        engine.dispersals,
        engine.caches,
        engine.larder,
    );
    assert!(engine.coat_white > 20, "moulting to ermine");
    assert_eq!(engine.household_counts().1, 0);
    // Winter: ermine complete, resident alone,
    // witnessed in snow on an icy board.
    let ice = vec![3u8; w * h];
    let snowy = WeaselFields { ice: &ice, ..fields };
    for _ in 0..4000 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Snowfall,
            1,
            &[],
            0,
            snowy,
        );
        if engine.ermine_witnesses >= 1 {
            break;
        }
    }
    println!(
        "weasel staged winter: state={} coat={} {}% snow={}% camo={} household={}R/{}M/{}K ermine_wit={} tracks={} meals={}",
        engine.state.tag(),
        engine.coat().name(),
        engine.coat_white,
        engine.snow_cover,
        engine.camo,
        engine.household_counts().0,
        engine.household_counts().1,
        engine.household_counts().2,
        engine.ermine_witnesses,
        engine.snow_track_cells(),
        engine.larder_meals,
    );
    assert_eq!(engine.coat().name(), "ermine");
    assert_eq!(engine.household_counts(), (1, 0, 0));
    assert!(engine.ermine_witnesses >= 1, "ermine witnessed");
    // Verbs on a fresh summer resident: scent,
    // tour, scatter; storm shelter.
    let mut verbs = WeaselEngine::default();
    verbs.reset(42, 40, 20);
    verbs.ensure(42, 40, 20);
    verbs.on_tick(
        corner,
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        0,
        fields,
    );
    let spot = Point { x: 5, y: 5 };
    for _ in 0..60 {
        verbs.set_scent(spot, 9);
        verbs.on_tick(
            spot,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            0,
            fields,
        );
    }
    let grounds = verbs.grounds.clone();
    for ground in &grounds {
        verbs.on_tick(
            *ground,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            0,
            fields,
        );
    }
    for _ in 0..400 {
        let center = verbs.center;
        verbs.on_tick(
            center,
            true,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            0,
            fields,
        );
        if verbs.alarms >= 1 {
            break;
        }
    }
    println!(
        "weasel staged verbs: sign_reads={} tours={} alarms={} state={} warren_grounds={} rank={}",
        verbs.sign_reads,
        verbs.tours,
        verbs.alarms,
        verbs.state.tag(),
        verbs.grounds_of_kind(WEASEL_GROUND_WARREN),
        verbs.rank(),
    );
    assert!(verbs.sign_reads >= 1, "scent sign reads");
    assert!(verbs.tours >= 1, "circuit tour latches");
    assert!(verbs.alarms >= 1, "sprint at den scatters");
    let mut storm = WeaselEngine::default();
    storm.reset(42, 40, 20);
    storm.ensure(42, 40, 20);
    for _ in 0..600 {
        storm.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Storm,
            1,
            &[],
            0,
            fields,
        );
    }
    println!(
        "weasel staged storm: state={} shelters={} hunts={}",
        storm.state.tag(),
        storm.shelters,
        storm.hunts,
    );
    assert!(storm.shelters >= 1, "storm shelters");
    assert_eq!(storm.hunts, 0);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged boar: spring, summer, autumn, winter, verbs, storm"
)]
fn boar_playtest() {
    use snake_game::game::{
        BoarEngine, BoarFields, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged boar: rich sounder land with mast
    // and worm blocks. Spring farrowing and the
    // humbug file, summer wallow-and-rub in
    // heat, autumn weaning, winter rut with the
    // old boar, and the sign/tour/charge/stand
    // verbs. Before the Boar Engine nothing
    // rooted the soil or charged.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    let mut mast = vec![0u8; w * h];
    let mut worms = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(10 - y / 3).unwrap_or(0);
            if x >= 34 {
                depth[y * w + x] = 1;
            }
            if (8..=12).contains(&x) && (3..=7).contains(&y) {
                mast[y * w + x] = 7;
            }
            if (20..=25).contains(&x) && (10..=14).contains(&y) {
                worms[y * w + x] = 7;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let moisture = vec![6u8; w * h];
    let fields = BoarFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        mast: &mast,
        worms: &worms,
        moisture: &moisture,
    };
    let mut engine = BoarEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Spring: farrowing, then the file follows
    // and roots — ring-followed so the piglet
    // witness can land.
    for _ in 0..12000 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
        if engine.piglets_following
            && engine.piglet_witnesses >= 1
            && engine.root_bouts >= 1
            && engine.feeds >= 1
        {
            break;
        }
    }
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("boar map | {row}");
    }
    println!(
        "boar staged spring: state={} nest=({},{}) thicket=({},{}) wallow=({},{}) grounds={} sounder={}S/{}Y/{}P/{}B following={} bouts={} rooted={} feeds={} rooting_cells={} flora_dips={} piglet_wit={} trails={} hud={:?}",
        engine.state.tag(),
        engine.nest.x,
        engine.nest.y,
        engine.thicket.x,
        engine.thicket.y,
        engine.wallow.x,
        engine.wallow.y,
        engine.grounds.len(),
        engine.sounder_counts().0,
        engine.sounder_counts().1,
        engine.sounder_counts().2,
        engine.sounder_counts().3,
        u8::from(engine.piglets_following),
        engine.root_bouts,
        engine.rooted_cells,
        engine.feeds,
        engine.rooting_cells(),
        engine.flora_dips,
        engine.piglet_witnesses,
        engine.trail_cells(),
        engine.hud_label(),
    );
    assert_eq!(engine.grounds.len(), 6);
    assert!(engine.sounder_counts().2 >= 4, "spring humbugs");
    assert!(engine.piglets_following, "piglets follow in file");
    assert!(engine.root_bouts >= 1, "grounds rooted");
    assert!(engine.flora_dips >= 1, "rooting dips flora");
    assert!(
        engine.rooting_cells() < 400,
        "rooting does not cover the board"
    );
    // Summer heat: wallow, then rub, witnessed.
    for _ in 0..12000 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Heatwave,
            1,
            &[],
            &[],
            fields,
        );
        if engine.wallow_witnesses >= 1 {
            break;
        }
    }
    println!(
        "boar staged summer: state={} wallows={} rubs={} mud_coat={} heat={} flies={} mud_cells={} rub_cells={} wallow_wit={}",
        engine.state.tag(),
        engine.wallows,
        engine.rubs,
        engine.mud_coat,
        engine.heat,
        engine.flies,
        engine.mud_cells(),
        engine.rub_sign_cells(),
        engine.wallow_witnesses,
    );
    assert!(engine.wallows >= 1, "summer wallow");
    assert!(engine.rubs >= 1, "rub after wallow");
    assert!(engine.wallow_witnesses >= 1, "wallow-rub witnessed");
    // Autumn: weaning onto the mast.
    let feeds_before = engine.feeds;
    for _ in 0..3000 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "boar staged autumn: state={} weaned={} weanings={} feeds={} bouts={} condition={}",
        engine.state.tag(),
        u8::from(engine.weaned),
        engine.weanings,
        engine.feeds,
        engine.root_bouts,
        engine.condition,
    );
    assert!(engine.weaned, "autumn weaning");
    assert!(engine.feeds > feeds_before, "autumn mast feeds");
    // Winter: young males dispersed, old boar
    // in for the rut.
    for _ in 0..12000 {
        let head = ring_of(engine.center);
        engine.on_tick(
            head,
            false,
            SunPhase::Dusk,
            Season::Winter,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
        if engine.rut_displays >= 1 {
            break;
        }
    }
    println!(
        "boar staged winter: state={} sounder={}S/{}Y/{}P/{}B dispersals={} rut={} mock={} charges={} flora_boosts={}",
        engine.state.tag(),
        engine.sounder_counts().0,
        engine.sounder_counts().1,
        engine.sounder_counts().2,
        engine.sounder_counts().3,
        engine.dispersals,
        engine.rut_displays,
        engine.mock_charges,
        engine.charges,
        engine.flora_boosts,
    );
    assert_eq!(engine.sounder_counts().2, 0, "no winter piglets");
    assert_eq!(engine.sounder_counts().3, 1, "old boar joined");
    assert!(engine.dispersals >= 1, "young males dispersed");
    assert!(engine.rut_displays >= 1, "winter rut display");
    assert!(
        engine.charges <= 2,
        "charges are not constant: {}",
        engine.charges
    );
    // Verbs on a fresh summer sounder: sign,
    // tour, charge at a lone predator, stand
    // before the pack; storm shelter.
    let mut verbs = BoarEngine::default();
    verbs.reset(42, 40, 20);
    verbs.ensure(42, 40, 20);
    verbs.on_tick(
        corner,
        false,
        SunPhase::Dusk,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        &[],
        fields,
    );
    let spot = Point { x: 5, y: 5 };
    for _ in 0..60 {
        verbs.set_rooting(spot, 9);
        verbs.on_tick(
            spot,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    let grounds = verbs.grounds.clone();
    for ground in &grounds {
        verbs.on_tick(
            *ground,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[],
            fields,
        );
    }
    for _ in 0..6000 {
        let center = verbs.center;
        let head = ring_of(center);
        let fox = Point {
            x: if center.x <= 36 {
                center.x + 2
            } else {
                center.x - 2
            },
            y: center.y,
        };
        verbs.on_tick(
            head,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            &[fox],
            fields,
        );
        if verbs.charges >= 1 && verbs.charge_witnesses >= 1 {
            break;
        }
    }
    for _ in 0..6000 {
        let center = verbs.center;
        let wolves = [
            Point {
                x: if center.x <= 32 {
                    center.x + 5
                } else {
                    center.x - 5
                },
                y: center.y,
            },
            Point {
                x: if center.x <= 32 {
                    center.x + 6
                } else {
                    center.x - 6
                },
                y: center.y.min(18),
            },
        ];
        verbs.on_tick(
            corner,
            false,
            SunPhase::Night,
            Season::Summer,
            Front::Clear,
            1,
            &wolves,
            &[],
            fields,
        );
        if verbs.stands >= 1 {
            break;
        }
    }
    println!(
        "boar staged verbs: sign_reads={} tours={} charges={} charge_wit={} stands={} state={} rank={}",
        verbs.sign_reads,
        verbs.tours,
        verbs.charges,
        verbs.charge_witnesses,
        verbs.stands,
        verbs.state.tag(),
        verbs.rank(),
    );
    assert!(verbs.sign_reads >= 1, "rooting sign reads");
    assert!(verbs.tours >= 1, "grounds tour latches");
    assert!(verbs.charges >= 1, "lone predator charged");
    assert!(verbs.charge_witnesses >= 1, "charge witnessed");
    assert!(verbs.stands >= 1, "pack answered by stand");
    let mut storm = BoarEngine::default();
    storm.reset(42, 40, 20);
    storm.ensure(42, 40, 20);
    for _ in 0..600 {
        storm.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Summer,
            Front::Storm,
            1,
            &[],
            &[],
            fields,
        );
    }
    println!(
        "boar staged storm: state={} shelters={} bouts={}",
        storm.state.tag(),
        storm.shelters,
        storm.root_bouts,
    );
    assert!(storm.shelters >= 1, "storm shelters");
    assert_eq!(storm.root_bouts, 0);
}

#[expect(
    clippy::too_many_lines,
    reason = "staged ant: spring, summer, autumn, winter, verbs, storm"
)]
fn ant_playtest() {
    use snake_game::game::{
        AntEngine, AntFields, Front, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged ant: rich colony land with mast
    // and worm blocks. Spring wake and the
    // first columns, summer milking and the
    // nuptial flight, autumn seed harvest and
    // sowing, winter cluster, and the
    // sign/tour/alarm verbs. Before the Ant
    // Engine nothing ran a pheromone road.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    let mut mast = vec![0u8; w * h];
    let mut worms = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(10 - y / 3).unwrap_or(0);
            if x >= 34 {
                depth[y * w + x] = 1;
            }
            if (8..=12).contains(&x) && (3..=7).contains(&y) {
                mast[y * w + x] = 7;
            }
            if (20..=25).contains(&x) && (10..=14).contains(&y) {
                worms[y * w + x] = 7;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let moisture = vec![6u8; w * h];
    let fields = AntFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        mast: &mast,
        worms: &worms,
        moisture: &moisture,
    };
    let mut engine = AntEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    let ring_of = |center: Point| Point {
        x: if center.x <= 31 {
            center.x + 7
        } else {
            center.x - 7
        },
        y: center.y.min(18),
    };
    // Spring: the colony wakes and columns
    // stream — ring-watched so a witness can
    // land.
    for _ in 0..6000 {
        let head = if engine.founded {
            ring_of(engine.mound)
        } else {
            corner
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.laden_returns >= 3 && engine.harvests >= 5 {
            break;
        }
    }
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("ant map | {row}");
    }
    println!(
        "ant staged spring: state={} mound=({},{}) stations={} pop={} brood={} out={} laden={} trips={} harvests={} pheromone={} trails={} column_wit={} aphid_wit={} hud={:?}",
        engine.state.tag(),
        engine.mound.x,
        engine.mound.y,
        engine.stations.len(),
        engine.population,
        engine.brood,
        engine.present,
        engine.laden_count(),
        engine.trips,
        engine.harvests,
        engine.pheromone_cells(),
        engine.trail_cells(),
        engine.column_witnesses,
        engine.aphid_witnesses,
        engine.hud_label(),
    );
    assert!(engine.founded, "colony founded");
    assert_eq!(engine.stations.len(), 6);
    assert!(engine.laden_returns >= 1, "loads came home");
    // Summer: milking, eclosion, and the
    // nuptial flight on a warm calm midday.
    for _ in 0..6000 {
        let head = ring_of(engine.mound);
        engine.on_tick(
            head,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.nuptial_flights >= 1
            && engine.honeydew_harvests >= 1
            && !engine.flying
        {
            break;
        }
    }
    println!(
        "ant staged summer: state={} pop={} brood={} eclosions={} flights={} alates={} honeydew={} honeydew_harvests={} warmth={} nuptial_wit={}",
        engine.state.tag(),
        engine.population,
        engine.brood,
        engine.eclosions,
        engine.nuptial_flights,
        engine.alates_launched,
        engine.honeydew,
        engine.honeydew_harvests,
        engine.mound_warmth,
        engine.nuptial_witnesses,
    );
    assert!(engine.nuptial_flights >= 1, "alates flew");
    assert!(engine.honeydew_harvests >= 1, "aphids milked");
    // Autumn: the seed harvest, mast drawn
    // down, seeds dropped sowing flora.
    for _ in 0..9000 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.seed_harvests >= 3 && engine.seed_drops >= 1 {
            break;
        }
    }
    println!(
        "ant staged autumn: state={} seed_harvests={} mast_dips={} seed_drops={} flora_boosts={} seed_store={} seed_cells={}",
        engine.state.tag(),
        engine.seed_harvests,
        engine.mast_dips,
        engine.seed_drops,
        engine.flora_boosts,
        engine.seed_store,
        engine.seed_cells(),
    );
    assert!(engine.seed_harvests >= 1, "seeds harvested");
    assert!(engine.mast_dips >= 1, "mast drawn");
    // Winter: the colony clusters deep and
    // the roads go quiet.
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Winter,
            Front::Snowfall,
            1,
            &[],
            fields,
        );
    }
    println!(
        "ant staged winter: state={} pop={} out={} foragers={} hidden={} clusterings={}",
        engine.state.tag(),
        engine.population,
        engine.present,
        engine.colony_counts().1,
        u8::from(engine.hidden),
        engine.clusterings,
    );
    assert_eq!(engine.colony_counts().1, 0, "no winter column");
    // Verbs: sign, tour, and the alarm swarm,
    // back in summer.
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.laden_count() >= 2 {
            break;
        }
    }
    let spot = Point { x: 20, y: 10 };
    for _ in 0..80 {
        engine.set_pheromone(spot, 9);
        engine.on_tick(
            spot,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.sign_reads >= 1 {
            break;
        }
    }
    for station in engine.stations.clone() {
        engine.on_tick(
            station,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    let threat = Point {
        x: engine.mound.x + 2,
        y: engine.mound.y,
    };
    engine.on_tick(
        ring_of(engine.mound),
        false,
        SunPhase::Day,
        Season::Summer,
        Front::Clear,
        1,
        &[threat],
        fields,
    );
    println!(
        "ant staged verbs: sign_reads={} tours={} alarms={} state={} alarm_cells={} rank={}",
        engine.sign_reads,
        engine.tours,
        engine.alarms,
        engine.state.tag(),
        engine.alarm_cells(),
        engine.rank(),
    );
    assert!(engine.sign_reads >= 1, "sign read");
    assert!(engine.tours >= 1, "tour latched");
    assert!(engine.alarms >= 1, "alarm raised");
    // Storm: columns shelter, thatch tears,
    // then fair weather repairs it.
    let integrity_before = engine.mound_integrity;
    for _ in 0..900 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Storm,
            2,
            &[],
            fields,
        );
    }
    let torn = engine.mound_integrity;
    for _ in 0..3600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Day,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
        if engine.mound_integrity >= 85 {
            break;
        }
    }
    println!(
        "ant staged storm: shelters={} integrity {} -> {} -> {} repairs={}",
        engine.shelters,
        integrity_before,
        torn,
        engine.mound_integrity,
        engine.repairs,
    );
    assert!(torn < integrity_before, "storm tore the thatch");
    assert!(
        engine.mound_integrity > torn,
        "colony repaired the mound"
    );
}

#[expect(
    clippy::too_many_lines,
    reason = "staged heron: spring, summer, autumn, winter, verbs, storm"
)]
fn heron_playtest() {
    use snake_game::game::{
        Front, HeronEngine, HeronFields, Season, SunPhase,
    };
    use snake_game::snake::Point;
    // Staged heron: rich shallows with a fish
    // strip east and a frog block. Spring
    // courtship and stick-carrying, summer
    // strikes and chick feeding, autumn
    // dispersal, winter ice and lean, and the
    // sign/tour/alarm verbs. Before the Heron
    // Engine nothing stood statue-still.
    let (w, h) = (40usize, 20usize);
    let flora = vec![8u8; w * h];
    let flame = vec![0u8; w * h];
    let mut level = vec![0u8; w * h];
    let mut depth = vec![0u8; w * h];
    let mut fish = vec![0u8; w * h];
    let mut frogs = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            level[y * w + x] =
                u8::try_from(10 - y / 3).unwrap_or(0);
            if x >= 30 {
                depth[y * w + x] = 1;
                fish[y * w + x] = 180;
            }
            if x >= 36 {
                depth[y * w + x] = 2;
            }
            if (20..=25).contains(&x) && (10..=14).contains(&y) {
                depth[y * w + x] = 1;
                frogs[y * w + x] = 9;
            }
        }
    }
    let ice = vec![0u8; w * h];
    let moisture = vec![6u8; w * h];
    let fields = HeronFields {
        flora: &flora,
        flame: &flame,
        level: &level,
        ice: &ice,
        depth: &depth,
        fish: &fish,
        frogs: &frogs,
        moisture: &moisture,
    };
    let mut engine = HeronEngine::default();
    engine.reset(42, 40, 20);
    engine.ensure(42, 40, 20);
    let corner = Point { x: 1, y: 18 };
    // Spring dawn: founding, courtship
    // stretch, stick-carrying, first stalks.
    // Head waits in the nest watch ring.
    for _ in 0..900 {
        let nest = engine.nest;
        let head = if engine.founded {
            Point {
                x: if nest.x <= 31 {
                    nest.x + 7
                } else {
                    nest.x - 7
                },
                y: nest.y,
            }
        } else {
            corner
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Spring,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    assert!(engine.founded, "heronry founded");
    assert_eq!(engine.stations.len(), 6, "six stations");
    assert!(engine.courtships >= 1, "courtship stretch");
    assert!(engine.stick_trips >= 1, "sticks carried home");
    // ASCII heronry map.
    for y in 0..20u16 {
        let mut row = String::new();
        for x in 0..40u16 {
            let point = Point { x, y };
            row.push(engine.glyph_at(point).unwrap_or('.'));
        }
        println!("heron map | {row}");
    }
    println!(
        "heron staged spring: state={} nest=({},{}) roost=({},{}) stations={} courtships={} courtship_wit={} stick_trips={} nest_integrity={} stalks={} strikes={} catches={} hud={:?}",
        engine.state.tag(),
        engine.nest.x,
        engine.nest.y,
        engine.roost.x,
        engine.roost.y,
        engine.stations.len(),
        engine.courtships,
        engine.courtship_witnesses,
        engine.stick_trips,
        engine.nest_integrity,
        engine.stalks,
        engine.strikes,
        engine.catches,
        engine.hud_label(),
    );
    // Summer dawn: chicks hatch, strikes land,
    // feeding flights home. Head shadows the
    // resident in its watch ring.
    for _ in 0..2400 {
        let pos = engine.resident_pos();
        let head = Point {
            x: if pos.x <= 31 { pos.x + 7 } else { pos.x - 7 },
            y: pos.y,
        };
        engine.on_tick(
            head,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    assert!(engine.chicks >= 2, "chicks in the nest");
    assert!(engine.catches >= 3, "strikes catch");
    assert!(engine.feedings >= 1, "chicks fed");
    assert!(engine.strike_witnesses >= 1, "strike witnessed");
    println!(
        "heron staged summer: state={} chicks={} stalks={} strikes={} catches={} fish={} frog={} misses={} feedings={} strike_wit={} feeding_wit={} lane_cells={} patience_cells={}",
        engine.state.tag(),
        engine.chicks,
        engine.stalks,
        engine.strikes,
        engine.catches,
        engine.fish_catches,
        engine.frog_catches,
        engine.misses,
        engine.feedings,
        engine.strike_witnesses,
        engine.feeding_witnesses,
        engine.lane_cells(),
        engine.patience_cells(),
    );
    // Autumn: fledglings disperse, mate gone.
    for _ in 0..600 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dusk,
            Season::Autumn,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    assert!(engine.dispersals >= 2, "fledglings dispersed");
    assert_eq!(engine.bird_counts().1, 0, "mate left");
    println!(
        "heron staged autumn: state={} dispersals={} birds={:?} catches={}",
        engine.state.tag(),
        engine.dispersals,
        engine.bird_counts(),
        engine.catches,
    );
    // Winter with thick ice everywhere: every
    // station closes, the bird leans.
    let thick_ice = vec![6u8; w * h];
    let frozen = HeronFields { ice: &thick_ice, ..fields };
    for _ in 0..300 {
        engine.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Winter,
            Front::Frost,
            1,
            &[],
            frozen,
        );
    }
    assert_eq!(engine.open_stations, 0, "ice closes all");
    assert!(engine.ice_closures >= 1, "ice closure noted");
    println!(
        "heron staged winter: state={} open={} ice_closures={} condition={}",
        engine.state.tag(),
        engine.open_stations,
        engine.ice_closures,
        engine.condition,
    );
    // Verbs: sign read, station tour, alarm
    // flush from a fox at the nest.
    let mut verbs = HeronEngine::default();
    verbs.reset(7, 40, 20);
    verbs.ensure(7, 40, 20);
    verbs.on_tick(
        corner,
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    let nest = verbs.nest;
    verbs.set_sign(nest, 9);
    for _ in 0..40 {
        verbs.set_sign(nest, 9);
        verbs.on_tick(
            nest,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    assert!(verbs.sign_reads >= 1, "sign read");
    for station in verbs.stations.clone() {
        verbs.on_tick(
            station,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Clear,
            1,
            &[],
            fields,
        );
    }
    assert!(verbs.tours >= 1, "station tour");
    verbs.on_tick(
        corner,
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[nest],
        fields,
    );
    assert!(verbs.alarms >= 1, "fox at nest flushes");
    println!(
        "heron staged verbs: sign_reads={} tours={} alarms={} state={} rank={}",
        verbs.sign_reads,
        verbs.tours,
        verbs.alarms,
        verbs.state.tag(),
        verbs.rank(),
    );
    // Storm: shelter at the roost, nest torn.
    let mut storm = HeronEngine::default();
    storm.reset(9, 40, 20);
    storm.ensure(9, 40, 20);
    storm.on_tick(
        corner,
        false,
        SunPhase::Dawn,
        Season::Summer,
        Front::Clear,
        1,
        &[],
        fields,
    );
    let before = storm.nest_integrity;
    for _ in 0..200 {
        storm.on_tick(
            corner,
            false,
            SunPhase::Dawn,
            Season::Summer,
            Front::Storm,
            3,
            &[],
            fields,
        );
    }
    assert!(storm.shelters >= 1, "storm shelters");
    assert!(
        storm.nest_integrity < before,
        "storm tears the nest"
    );
    println!(
        "heron staged storm: shelters={} integrity {} -> {} state={}",
        storm.shelters,
        before,
        storm.nest_integrity,
        storm.state.tag(),
    );
}
