pub mod campaign_maps;
use crate::snake::{Direction, Point, Snake};
pub use campaign_maps::*;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use serde_with::serde_as;
use std::{collections::HashSet, io};
use web_time::{Duration, Instant};

pub mod a_star_state;
pub mod academy;
pub mod arena;
pub mod biome;
pub mod contracts;
pub mod danger;
pub mod forage;
pub mod momentum;
pub mod remnant;
pub mod coilcraft;
pub mod decision_deck;
pub mod hud_focus;
pub mod wayfinder;
pub mod reflex;
pub mod territory;
pub mod hunt;
pub mod season;
pub mod digestion;
pub mod calm;
pub mod input;
pub mod shadow;
pub mod conductor;
pub mod serpent;
pub mod chronicle;
pub mod scent;
pub mod terrain;
pub mod water;
pub mod flora;
pub mod wind;
pub mod thermal;
pub mod echo;
pub mod decay;
pub mod fire;
pub mod mycelium;
pub mod pollinator;
pub mod aviary;
pub mod burrow;
pub mod dew;
pub mod firefly;
pub mod tide;
pub mod butterfly;
pub mod frog;
pub mod dragonfly;
pub mod snail;
pub mod hedgehog;
pub mod raccoon;
pub mod skunk;
pub mod opossum;
pub mod porcupine;
pub mod armadillo;
pub mod platypus;
pub mod pangolin;
pub mod chameleon;
pub mod axolotl;
pub mod capybara;
pub mod meerkat;
pub mod kangaroo;
pub mod wombat;
pub mod echidna;
pub mod koala;
pub mod bilby;
pub mod quokka;
pub mod sugar_glider;
pub mod cricket;
pub mod owl;
pub mod deer;
pub mod fox;
pub mod rabbit;
pub mod trophic;
pub mod frost;
pub mod beaver;
pub mod aurora;
pub mod badger;
pub mod bat;
pub mod otter;
pub mod wolf;
pub mod lynx;
pub mod bear;
pub mod squirrel;
pub mod mole;
pub mod crane;
pub mod weasel;
pub mod boar;
pub mod ant;
pub mod heron;
pub mod expedition;
pub mod achievement;
pub mod beep;
pub mod boss;
pub mod boss_type;
pub mod boulder;
pub mod comet;
pub mod landslide;
pub mod default_campaign_level;
pub mod default_elo;
pub mod default_lives;
pub mod default_skin;
pub mod default_unlocked_themes;
pub mod default_wrap_mode;
pub mod difficulty;
pub mod game_mode;
pub mod game_state;
pub mod game_struct;
pub mod ghost;
pub mod goblin;
pub mod history_state;
pub mod interrupts;
pub mod in_game_upgrade;
pub mod laser;
pub mod map_as_pairs;
pub mod menu;
pub mod meteor;
pub mod misc;
pub mod particle;
pub mod particles;
pub mod planet;
pub mod power_up;
pub mod power_up_type;
pub mod run_director;
pub mod save_state;
pub mod sound;
pub mod saw;
pub mod shop_item;
pub mod statistics;
pub mod theme;
pub mod time_of_day;
pub mod tournament;
pub mod turret;
pub mod weather;

#[cfg(test)]
pub mod tests;

pub use a_star_state::*;
pub use academy::{
    AcademyEvent, AcademyInput, AcademyProgress, AcademyRun, AcademySnapshot, Lesson,
    LessonDef,
};
pub use arena::{ArenaDirector, ArenaPattern};
pub use biome::{
    AmbientSpec, Biome, BiomeDirector, BiomePalette, FOOD_PER_BIOME, TerrainTile,
    TileOutcome, TRANSITION_TICKS, VentState, vent_state,
};
pub use contracts::{
    Contract, ContractDirector, ContractKind, ContractOutcome, ContractSnapshot,
};
pub use danger::{
    DangerAssessment, DangerBoard, DangerEvent, DangerLevel, DangerSense, DeathAutopsy,
};
pub use forage::{
    ForageCombo, ForageEngine, ForageEvent, ForageHarvest, ForagePatch, ForageSpecies,
    ForageStage, GOLDEN_STREAK_BONUS, GOLDEN_STREAK_BONUS_CAP, GOLDEN_TICKS,
    RIPE_TICKS, ROTTEN_PENALTY, ROTTEN_TICKS, SPROUT_COOLDOWN_TICKS,
    SPROUT_HEAD_CLEARANCE, SPROUT_TICKS,
};
pub use momentum::{
    FOOD_REFUEL, GRAZE_REFUEL, MAX_STAMINA, Momentum, MomentumEvent, MomentumTier,
    OVERDRIVE_AT, RECOVER_AT, SURGE_AT,
};
pub use coilcraft::{
    CoilAbility, CoilDenial, CoilEvent, Coilcraft, GUARD_COST, GUARD_COOLDOWN,
    GUARD_SAVE_POINTS, GUARD_TICKS, HUSK_TICKS, LASH_BOSS_DAMAGE, LASH_CLEAR_POINTS,
    LASH_COOLDOWN, LASH_COST, LASH_RADIUS, LASH_RIVAL_POINTS, LASH_RIVAL_SEGMENTS,
    MIN_BODY_AFTER_CAST, PHASE_TICKS, SHED_COOLDOWN, SHED_COST,
};
pub use remnant::{
    FRAGMENTS_PER_LIFE, REMNANT_FADING_TICKS, REMNANT_FRESH_TICKS,
    REMNANT_GHOST_TICKS, REMNANT_GRACE_TICKS, REMNANT_LIFETIME_TICKS,
    REMNANT_MAX_GRAVES, REMNANT_MAX_LIVES, REMNANT_MAX_SHARDS,
    REMNANT_MIN_BODY, RemnantEngine, RemnantEvent, RemnantFade,
    RemnantGrave, RemnantKind, RemnantReclaim, RemnantShard,
};
pub use expedition::{
    EXPEDITION_DEPTHS, EXPEDITION_LANES, ExpeditionInput, ExpeditionMap, ExpeditionNode,
    ExpeditionNodeKind, ExpeditionProgress, ExpeditionRelic, ExpeditionRun,
};
pub use achievement::*;
pub use beep::*;
pub use boss::*;
pub use boss_type::*;
pub use boulder::*;
pub use comet::*;
pub use landslide::*;
pub use default_campaign_level::*;
pub use default_elo::*;
pub use default_lives::*;
pub use default_skin::*;
pub use default_unlocked_themes::*;
pub use default_wrap_mode::*;
pub use difficulty::*;
pub use game_mode::*;
pub use game_state::*;
pub use game_struct::*;
pub use ghost::{GhostFrame, GhostPace, GhostRival, GhostRun, GhostSplit, GhostStore};
pub use goblin::*;
pub use history_state::*;
pub use decision_deck::{
    DECK_GOLDEN_TICKS, DECK_HAND_LIMIT, DECK_PROMPT_COOLDOWN, DECK_PROMPT_HAND,
    DECK_RIPENING_TICKS, DECK_STALE_TICKS, DeckCard, DeckDividend, DeckEvent, DeckTier,
    DecisionDeck, LiquidatedCard, OpenedCard,
};
pub use hud_focus::{
    HUD_DEFAULT_BUDGET, HUD_MIN_BUDGET, HUD_ROTATE_TICKS, HudFocus, HudLayout, HudMode,
    HudPriority, HudSegment, display_width, truncate_to_width,
};
pub use wayfinder::{
    FLOW_DECAY_PER_STEP, ObjectiveCandidate, ObjectiveKind, TARGET_SWITCH_MARGIN,
    TRAILBLAZER_BONUS_CAP, TRAILBLAZER_MIN_ROUTE, TRAILBLAZER_SHARE_PERCENT, WayBoard,
    WayTarget, Wayfinder, WayfinderEvent, WayfinderPreference, bfs_path, chevron,
    manhattan,
};
pub use reflex::{
    REFLEX_AFTERIMAGE_TTL, REFLEX_BASE_POINTS, REFLEX_CHAIN_POINTS,
    REFLEX_CHAIN_WINDOW_TICKS, REFLEX_COOLDOWN_TICKS, REFLEX_COST,
    REFLEX_DANGER_DRIP, REFLEX_ESCAPE_FILL, REFLEX_FOOD_FILL, REFLEX_GRAZE_FILL,
    REFLEX_MAX, REFLEX_MIN_BODY, REFLEX_MISSED_WINDOW_TICKS, REFLEX_POINTS_CAP,
    REFLEX_SPACE_CAP, REFLEX_START, REFLEX_TRAILBLAZER_FILL, Reflex,
    ReflexAfterimage, ReflexKind, ReflexMiss, choose_dodge, direction_delta,
    dodge_points, flood_space, next_cell, perpendiculars,
};
pub use territory::{
    PaintOutcome, TERRITORY_ENCLOSE_MAX_SHARE_PERCENT,
    TERRITORY_ENCLOSE_MIN_CELLS, TERRITORY_ENCLOSE_POINTS_CAP,
    TERRITORY_ENCLOSE_POINTS_COOLDOWN_TICKS,
    TERRITORY_ENCLOSE_POINTS_PER_CELL, TERRITORY_ENCLOSE_REFLEX_FILL,
    TERRITORY_FORTIFIED_TTL, TERRITORY_MILESTONES,
    TERRITORY_MILESTONE_REFLEX_FILL, TERRITORY_PLAYER_TTL,
    TERRITORY_POINTS_MIN_BODY, TERRITORY_RIVAL_TTL, TURF_NONE, TURF_OWNERS,
    TURF_PLAYER, TURF_RIVAL_BASE, Territory, TerritoryEvent, enclosure_points,
    milestone_points,
};
pub use hunt::{
    HUNT_CATCH_REFLEX_FILL, HUNT_CHASE_BONUS_CAP, HUNT_SPAWN_COOLDOWN_TICKS,
    HUNT_SPAWN_HEAD_CLEARANCE, HUNT_WINDED_BONUS_PERCENT, HuntCatch,
    HuntEngine, HuntEvent, Prey, PreyMood, PreySpecies,
};
pub use season::{
    ATTUNE_COOLDOWN_TICKS, ATTUNE_COST, AttuneRefusal, Attunement,
    EXPOSURE_MAX, FORECAST_WARN_TICKS, FORECAST_WINDOW_TICKS,
    FRONT_MAX_TICKS, FRONT_MIN_TICKS, Front, SEASON_LENGTH_TICKS,
    SEASON_SETTLING_TICKS, Season, SeasonEngine, SeasonEvent,
};
pub use digestion::{
    Bolus, BolusKind, DIGESTION_BONUS_CAP,
    DIGESTION_BONUS_MIN_BODY, DIGESTION_CHAIN_BONUS_AT,
    DIGESTION_CHAIN_WINDOW_TICKS, DIGESTION_SPILL_MAX_SHARDS, Digested,
    DigestionEngine, GUT_TICKS_PER_SEGMENT, GutSpill, PERISTALSIS_BASE_MILLI,
    PERISTALSIS_MIN_MILLI,
    PERISTALSIS_OVERDRIVE_MILLI, PERISTALSIS_SPRINT_MILLI,
    PERISTALSIS_SURGE_MILLI, Swallow,
};
pub use calm::{
    CalmChannelStats, CalmEngine, CalmMode, CalmPriority, audio_kind_key, audio_priority,
    narration_priority,
};
pub use input::{
    InputEngine, MAX_BUFFERED_TURNS, OfferOutcome, PreviewCell, QueuedTurn,
    REJECT_FLASH_TICKS, RejectReason, STALE_AFTER_TICKS, arrow as input_arrow,
};
pub use shadow::{
    CYCLE_START_TICK, DAY_CYCLE_TICKS, DEEP_SHADE_MAX_SUN, FEAST_BONUS_CAP,
    MAX_SHADOW_LENGTH, SHADE_FEAST_MAX_SUN, SHADE_METER_MAX, ShadowEngine,
    ShadowEvent, ShadowFeast, SunPhase, SunState, UMBRAL_TICKS, sun_arrow, sun_at,
};
pub use conductor::{
    CLIMAX_MIN_INTENSITY, ConductorCause, ConductorEngine, ConductorEvent,
    ConductorSignals, ConductorTarget, DREAD_MIN_SEVERITY, RELEASE_TICKS,
    SECTION_MIN_DWELL_TICKS, score_signals,
};
pub use serpent::{
    ALERT_MIN_SEVERITY, BASKING_MIN_SUN, FEEDING_TICKS, POSTURE_MIN_DWELL_TICKS,
    Posture, RATTLE_MIN_SEVERITY, RATTLE_PULSE_TICKS, SerpentEngine, SerpentSignals,
    SerpentTick, TONGUE_OUT_TICKS, connected_glyph, desired_posture, serpent_skin,
    tongue_glyph,
};
pub use chronicle::{
    BeatKind, CHAIN_MILESTONES, ChronicleBeat, ChronicleEngine, ChronicleEvent,
    ChronicleObjective, ChronicleObjectiveKind, ChronicleSample, ChronicleSignals,
    FOOD_MILESTONES, LEDGER_ROWS, LENGTH_MILESTONES, MAX_BEATS, MAX_SAMPLES,
    MERGE_WINDOW_TICKS, PAGE_WIDTH, SCORE_MILESTONES,
};
pub use terrain::{
    CLIMB_STAMINA_PER_LEVEL, DESCENT_STAMINA_PER_LEVEL,
    GRAVITY_BONUS_CAP, GRAVITY_MIN_DROP, MAX_LEVEL,
    STEEP_CLIMB_SLOPE, STEEP_WARN_COOLDOWN, SUMMIT_MIN_LEVEL,
    TerrainEngine, TerrainEvent, VALLEY_MAX_LEVEL,
    VALLEY_REST_COOLDOWN, VALLEY_REST_STAMINA,
};
pub use water::{
    AGAINST_CURRENT_DRAIN, CURRENT_WARN_COOLDOWN, DEEP_DEPTH,
    DEEP_SWIM_DRAIN, DROUGHT_TICKS, FLOOD_RAIN_TICKS, MAX_DEPTH,
    SPLASH_COOLDOWN, SPRING_STAMINA, SURGE_BONUS_CAP,
    SURGE_MIN_STREAK, WITH_CURRENT_REFUND, WaterEngine, WaterEvent,
};
pub use flora::{
    AMBUSH_BONUS_CAP, AMBUSH_MIN_STREAK, BLOOM_RAIN_TICKS,
    BRUSH_STAMINA_DRAIN, CONCEALED_SENSE_BONUS, COVER_DENSITY,
    FloraEngine, FloraEvent, FloraKind, GROWTH_CELLS_PER_TICK,
    MATURE_DENSITY, MAX_DENSITY, RUSTLE_COOLDOWN, RUSTLE_RADIUS,
    SEED_CAP, TRAMPLE_FLATTENING, TRAMPLE_TICKS, WILT_HEAT_TICKS,
};
pub use wind::{
    COMPASS_ARROWS, COMPASS_NAMES, DOWNWIND_BONUS_CAP,
    DOWNWIND_MIN_STREAK, GUST_COOLDOWN, HEADWIND_DRAIN_PER,
    PREY_WIND_COOLDOWN, PREY_WIND_RADIUS, SEED_WIND_SPEED,
    TAILWIND_REFUEL_PER, TAILWIND_RUN_STREAK, VEER_TICKS,
    WIND_ALIGN_MIN, WIND_EXPOSED_SPEED, WIND_MAX_SPEED,
    WIND_SHELTER_SPEED, WindEngine, WindEvent, compass_of,
    compass_of_vector, front_base_speed,
};
pub use echo::{
    ATTENUATION_PER_CELL, CRUISE_EMISSION, CRUNCH_NOISE,
    ECHO_WARN_COOLDOWN, EchoEngine, EchoEvent, ICE_CRACK,
    LOUD_MIN, LOUD_SENSE_PENALTY, NoiseZone, PREY_NOISE_ALERT,
    PREY_NOISE_BOLT, QUIET_MAX, QUIET_RUN_STREAK,
    QUIET_SENSE_BONUS, RUSTLE_PER_DENSITY, SCRAMBLE_NOISE,
    SCRAMBLE_SLOPE, SILENT_BONUS_CAP, SILENT_MIN_STREAK,
    SPLASH_PER_DEPTH, SPRINT_EMISSION, STILL_EMISSION,
    front_masking,
};
pub use decay::{
    DECAY_STEP_TICKS, DecayEngine, DecayEvent, FERTILITY_CAP,
    FERTILITY_FADE_TICKS, FLORA_FEED_TICKS, FOOD_SCRAPS,
    FRESH_MIN, HARVEST_BONUS_CAP, HARVEST_MIN, HARVEST_SPEND,
    MASS_PER_FERTILITY, PREY_CARCASS, REMAINS_CAP,
    RICH_MILESTONE_CELLS, RICH_MIN, RIPE_MIN, RotStage,
    STENCH_DRAIN_PER_TICK, STENCH_MIN, STENCH_WARN_COOLDOWN,
    front_rot, rot_rate, stench_of,
};
pub use fire::{
    BURN_DRAIN_PER_FLAME, BURN_FLAME_MIN, BURN_WARN_COOLDOWN,
    BurnStage, DRY_MOISTURE_MAX, EMBER_BONUS_CAP, FIRE_STEP_TICKS,
    FLAME_MAX, FireEngine, FireEvent, HEAT_IGNITE_AMBIENT,
    HEARTH_BODY_MAX_MILLI, HEARTH_WARM_MILLI, IGNITE_DENSITY_MIN,
    SCAR_AGE_CAP, SCAR_FRESH_STEPS, SMOKE_MASK_MIN, SMOKE_MAX,
    SPARK_AMBIENT_MIN, SPARK_DENSITY_MIN, SPREAD_FLAME_MIN,
    WILDFIRE_CELLS, flammability, front_fire,
};
pub use mycelium::{
    FLUSH_CELLS, FRUIT_MAX, HARVEST_FRUIT_MIN, HARVEST_STAMINA,
    HYPHAE_MAX, MyceliumEngine, MyceliumEvent,
    MYCELIUM_STEP_TICKS, SPORE_CARRY_CAP, SPORE_MOISTURE_MIN,
    SPORES_PER_CAP, SPREAD_HYPHAE_MIN, WEB_BONUS_CAP,
    WEB_MATURE_MIN, WEB_STREAK_MIN, WebStage, front_mycelium,
    fruiting_front, suitability,
};
pub use pollinator::{
    BEE_CAP, BEE_DRIFT_WIND_MIN, BEE_STEP_TICKS, BEES_PER_HIVE,
    BLOOM_MAX, BLOOM_OPEN_MIN, Bee, FLOWERS_PER_TRIP, FRUIT_MAX as POLLEN_FRUIT_MAX,
    FRUIT_RIPE_MIN, FRUIT_STAMINA, HIVE_MAX, HONEY_HARVEST_MIN,
    HONEY_MAX, HONEY_STAMINA, NECTAR_PER_HONEY, POLLEN_STEP_TICKS,
    PollenFields, PollenStage, PollinatorEngine, PollinatorEvent,
    SMOKE_CALM_MIN, STING_STAMINA, SUPERBLOOM_CELLS, bees_fly,
    bloom_capacity, front_pollinator,
};
pub use aviary::{
    ALARM_COOLDOWN_TICKS, ALARM_PREY_RADIUS, AviaryEngine,
    AviaryEvent, AviaryFields, BIRD_CATCH_POINTS,
    BIRD_CATCH_STAMINA, BIRD_DRIFT_WIND_MIN, BIRD_FRUIT_MIN,
    BIRD_STEP_TICKS, BIRDS_PER_ROOST, Bird, BirdKind,
    BirdState, CHORUS_STAMINA, FLEDGE_NEST_MIN, FLOCK_CAP,
    FLUSH_TICKS, NEST_MAX, OWL_STRIKE_COOLDOWN, SEED_HEAD_MIN,
    birds_fly,
};
pub use burrow::{
    BurrowEngine, BurrowEvent, BurrowFields, DIGS_PER_MOUND,
    FLEE_COOLDOWN_TICKS, MOLE_CAP, MOLE_CATCH_POINTS,
    MOLE_CATCH_STAMINA, MOLE_DRUM_RADIUS, MOLE_FEEL_RADIUS,
    MOLE_STEP_TICKS, MOUND_MAX, Mole, MoleState,
    PREY_ESCAPE_COOLDOWN, RECOLONIZE_TICKS,
    SHELTER_TUNNEL_MIN, TUNNEL_MAX, WORM_MAX, WORM_POINTS,
    WORM_STAMINA, WORM_SURFACE_MIN, burrow_manhattan,
    worms_surface,
};
pub use dew::{
    DEW_DRINK_MIN, DEW_HEAVY_MIN, DEW_MAX, DRINK_COOLDOWN_TICKS,
    DRINK_POINTS, DRINK_STAMINA, DewEngine, DewEvent, DewFields,
    FOG_HEAD_MIN, FOG_MAX, FREEZE_MILLI, FROST_BITE_MIN,
    FROST_MAX, MELT_MILLI, PEARL_DEW_MIN, PEARL_POINTS,
    PEARL_STAMINA, dew_gathers, dew_target, front_humidity,
};
pub use firefly::{
    CATCH_POINTS, CATCH_STAMINA, EMERGE_FULL_MILLI,
    EMERGE_MIN_MILLI, FLASH_LIT_TICKS, FLASH_PERIOD, FLY_CAP,
    Firefly, FireflyEngine, FireflyEvent, FireflyFields,
    GLOW_MAX, GLOW_STRONG_MIN, HABITAT_MIN,
    LANTERN_MAX_TICKS, LANTERN_TICKS_PER_CATCH,
    SYNC_MIN_FLYING, SYNC_WAVE_PERMILLE, emergence_permille,
    front_glow, glow_active, habitat_strength,
};
pub use tide::{
    DRAG_MIN, GIFT_CAP, GIFT_STAMINA, GIFT_STREAK_WINDOW,
    GIFT_TTL_TICKS, GiftKind, HIGH_WATER_MILLI,
    LOW_WATER_MILLI, LUNAR_CYCLE_TICKS, MoonPhase,
    SPRING_AMPLITUDE_MILLI, TIDE_CYCLE_TICKS, TIDE_MAX,
    TideEngine, TideEvent, TideFields, TideGift,
    WRACK_TICKS, front_surge_milli, inundation_strength,
    moon_phase_at, mudflat_strength, tide_level_milli,
    tide_rising, ticks_to_turn,
};
pub use butterfly::{
    ADULT_CAP, ADULT_TICKS, BUTTERFLY_MAX,
    Butterfly, ButterflyEngine, ButterflyEvent,
    ButterflyFields, CATERPILLAR_TICKS, CHRYSALIS_TICKS,
    DUST_MIN, EGG_TICKS, ESCORT_TICKS,
    KALEIDOSCOPE_COOLDOWN, KALEIDOSCOPE_MIN,
    KALEIDOSCOPE_TICKS, NECTAR_BLOOM_MIN, NECTAR_TICKS,
    POPULATION_CAP, Species, Stage, TRUST_TICKS,
    activity_permille, emergence_weather,
    habitat_strength as butterfly_habitat_strength,
};
pub use frog::{
    FROG_ADULT_CAP, FROG_ADULT_TICKS, FROG_CALL_TICKS,
    FROG_CHORUS_COOLDOWN, FROG_CHORUS_MIN, FROG_DUET_TICKS,
    FROG_FROGLET_TICKS, FROG_HIDE_TICKS, FROG_MAX,
    FROG_POPULATION_CAP, FROG_RIPPLE_MIN, FROG_SNAP_BLOOM_MIN,
    FROG_SPAWN_TICKS, FROG_TADPOLE_TICKS, Frog, FrogEngine,
    FrogEvent, FrogFields, FrogSpecies, FrogStage,
    frog_chorus_permille, frog_habitat_strength,
};
pub use dragonfly::{
    DRAGONFLY_ADULT_CAP, DRAGONFLY_ADULT_TICKS,
    DRAGONFLY_DRAFT_TICKS, DRAGONFLY_EGG_TICKS,
    DRAGONFLY_EMERGENT_TICKS, DRAGONFLY_FLIGHT_TICKS,
    DRAGONFLY_HAWK_BLOOM_MIN, DRAGONFLY_MAX,
    DRAGONFLY_NYMPH_TICKS, DRAGONFLY_PERCH_TICKS,
    DRAGONFLY_POPULATION_CAP, DRAGONFLY_SQUADRON_COOLDOWN,
    DRAGONFLY_SQUADRON_MIN, DRAGONFLY_WAKE_MIN, Dragonfly,
    DragonflyEngine, DragonflyEvent, DragonflyFields,
    DragonflySpecies, DragonflyStage,
    dragonfly_flight_permille, dragonfly_habitat_strength,
};
pub use snail::{
    SNAIL_ADULT_CAP, SNAIL_ADULT_TICKS, SNAIL_EGG_TICKS,
    SNAIL_GRAZE_DENSITY_MIN, SNAIL_HATCHLING_TICKS,
    SNAIL_JUVENILE_TICKS, SNAIL_MAX, SNAIL_PACE_TICKS,
    SNAIL_POPULATION_CAP, SNAIL_PROCESSION_COOLDOWN,
    SNAIL_PROCESSION_MIN, SNAIL_RETREAT_TICKS,
    SNAIL_STEP_TICKS, SNAIL_TRAIL_MIN, Snail, SnailEngine,
    SnailEvent, SnailFields, SnailSpecies, SnailStage,
    snail_activity_permille, snail_habitat_strength,
};
pub use hedgehog::{
    HEDGEHOG_ADULT_CAP, HEDGEHOG_ADULT_TICKS, HEDGEHOG_ANOINT_POINTS,
    HEDGEHOG_ANOINT_TICKS, HEDGEHOG_BALL_TICKS, HEDGEHOG_CURL_POINTS,
    HEDGEHOG_FORAGE_DENSITY_MIN, HEDGEHOG_GROUNDS,
    HEDGEHOG_GROUND_BEETLE, HEDGEHOG_GROUND_COMPOST,
    HEDGEHOG_GROUND_HEDGE, HEDGEHOG_GROUND_FRUIT,
    HEDGEHOG_GROUND_SLUG, HEDGEHOG_GROUND_WORM,
    HEDGEHOG_HOGLET_TICKS, HEDGEHOG_JUVENILE_TICKS, HEDGEHOG_MAX,
    HEDGEHOG_AMBLE_TICKS, HEDGEHOG_NEST_TICKS,
    HEDGEHOG_POPULATION_CAP, HEDGEHOG_RUN_FOLLOW_MIN,
    HEDGEHOG_RUN_MIN, HEDGEHOG_RUN_SPAN_CAP,
    HEDGEHOG_SIGN_FRESH, HEDGEHOG_SIGN_POINTS, HEDGEHOG_SIGN_TICKS,
    HEDGEHOG_SNUFFLE_COOLDOWN, HEDGEHOG_SNUFFLE_MIN,
    HEDGEHOG_SNUFFLE_TICKS, HEDGEHOG_CURL_TICKS, HEDGEHOG_STEP_TICKS,
    HEDGEHOG_RUSTLE_MIN, HEDGEHOG_THREAT_RADIUS,
    HEDGEHOG_TOUR_POINTS, HEDGEHOG_TRAIN_POINTS,
    HEDGEHOG_WATCH_MAX, HEDGEHOG_WATCH_MIN,
    HEDGEHOG_WITNESS_COOLDOWN, Hedgehog, HedgehogEngine,
    HedgehogEvent, HedgehogFields, HedgehogKin,
    HedgehogResidentState, HedgehogRole, HedgehogSpecies,
    HedgehogStage, hedgehog_activity_permille,
    hedgehog_catch_chance, hedgehog_family, hedgehog_ground_name,
    hedgehog_ground_open, hedgehog_habitat_strength,
    hedgehog_prey_name, hedgehog_run_points,
};
pub use raccoon::{
    RACCOON_ADULT_CAP, RACCOON_ADULT_TICKS, RACCOON_CLIMB_TICKS,
    RACCOON_DEN_TICKS, RACCOON_FORAGE_DENSITY_MIN,
    RACCOON_GAZE_COOLDOWN, RACCOON_GAZE_MIN, RACCOON_JUVENILE_TICKS,
    RACCOON_KIT_TICKS, RACCOON_MAX, RACCOON_PAW_MIN,
    RACCOON_POPULATION_CAP, RACCOON_RAID_CAP, RACCOON_RAID_COOLDOWN,
    RACCOON_SHADOW_TICKS, RACCOON_STEP_TICKS, RACCOON_WASH_TICKS,
    Raccoon, RaccoonEngine, RaccoonEvent, RaccoonFields,
    RaccoonSpecies, RaccoonStage, raccoon_activity_permille,
    raccoon_habitat_strength,
};
pub use skunk::{
    SKUNK_ADULT_CAP, SKUNK_ADULT_TICKS, SKUNK_DEN_TICKS,
    SKUNK_DIG_TICKS, SKUNK_ESCORT_TICKS,
    SKUNK_FORAGE_DENSITY_MIN, SKUNK_JUVENILE_TICKS,
    SKUNK_KIT_TICKS, SKUNK_MAX, SKUNK_MUSK_MIN,
    SKUNK_POPULATION_CAP, SKUNK_RESPECT_POINTS,
    SKUNK_SPRAY_COOLDOWN, SKUNK_STAMP_TICKS,
    SKUNK_STEP_TICKS, SKUNK_SURFEIT_COOLDOWN,
    SKUNK_SURFEIT_MIN, SKUNK_TRACK_MIN, Skunk,
    SkunkEngine, SkunkEvent, SkunkFields, SkunkSpecies,
    SkunkStage, skunk_activity_permille,
    skunk_habitat_strength,
};
pub use opossum::{
    OPOSSUM_ADULT_CAP, OPOSSUM_ADULT_TICKS,
    OPOSSUM_DEN_TICKS, OPOSSUM_FEIGN_COOLDOWN,
    OPOSSUM_FEIGN_MAX_TICKS,
    OPOSSUM_FEIGN_TICKS, OPOSSUM_FORAGE_DENSITY_MIN,
    OPOSSUM_HANG_TICKS, OPOSSUM_JOEY_TICKS,
    OPOSSUM_JUVENILE_TICKS, OPOSSUM_MAX,
    OPOSSUM_PASSEL_COOLDOWN, OPOSSUM_PASSEL_MIN,
    OPOSSUM_POPULATION_CAP, OPOSSUM_SCENT_MIN,
    OPOSSUM_SNUFFLE_TICKS, OPOSSUM_STEP_TICKS,
    OPOSSUM_TRACK_MIN, OPOSSUM_VIGIL_POINTS,
    OPOSSUM_VIGIL_TICKS, Opossum, OpossumEngine,
    OpossumEvent, OpossumFields, OpossumSpecies,
    OpossumStage, opossum_activity_permille,
    opossum_habitat_strength,
};
pub use porcupine::{
    PORCUPINE_ADULT_CAP, PORCUPINE_ADULT_TICKS,
    PORCUPINE_BRISTLE_GRACE_TICKS,
    PORCUPINE_BRISTLE_TICKS, PORCUPINE_DEN_TICKS,
    PORCUPINE_ESCORT_POINTS, PORCUPINE_ESCORT_TICKS,
    PORCUPINE_FORAGE_DENSITY_MIN, PORCUPINE_GNAW_TICKS,
    PORCUPINE_JUVENILE_TICKS, PORCUPINE_MAX,
    PORCUPINE_PAID_COOLDOWN,
    PORCUPINE_PORCUPETTE_TICKS,
    PORCUPINE_POPULATION_CAP, PORCUPINE_PRICKLE_COOLDOWN,
    PORCUPINE_PRICKLE_MIN, PORCUPINE_QUILL_MIN,
    PORCUPINE_REGROW_COOLDOWN,
    PORCUPINE_RESPECT_POINTS, PORCUPINE_RESPECT_TICKS,
    PORCUPINE_STEP_TICKS, PORCUPINE_TRACK_MIN, Porcupine,
    PorcupineEngine, PorcupineEvent, PorcupineFields,
    PorcupineSpecies, PorcupineStage,
    porcupine_activity_permille,
    porcupine_habitat_strength,
};
pub use armadillo::{
    ARMADILLO_ADULT_CAP, ARMADILLO_ADULT_TICKS,
    ARMADILLO_BURROW_CAP, ARMADILLO_BURROW_MIN,
    ARMADILLO_DEN_TICKS, ARMADILLO_DIG_TICKS,
    ARMADILLO_ESCORT_POINTS, ARMADILLO_ESCORT_TICKS,
    ARMADILLO_FORAGE_DENSITY_MIN,
    ARMADILLO_JUVENILE_TICKS, ARMADILLO_LEAP_GRACE_TICKS,
    ARMADILLO_LEAP_TICKS, ARMADILLO_MAX,
    ARMADILLO_PAID_COOLDOWN, ARMADILLO_POPULATION_CAP,
    ARMADILLO_PUP_TICKS, ARMADILLO_RESPECT_POINTS,
    ARMADILLO_RESPECT_TICKS, ARMADILLO_ROLL_COOLDOWN,
    ARMADILLO_ROLL_MIN, ARMADILLO_ROLL_TICKS,
    ARMADILLO_STARTLE_COOLDOWN, ARMADILLO_STEP_TICKS,
    ARMADILLO_TORPOR_RECOVERY, ARMADILLO_TRACK_MIN,
    Armadillo, ArmadilloEngine, ArmadilloEvent,
    ArmadilloFields, ArmadilloSpecies, ArmadilloStage,
    armadillo_activity_permille,
    armadillo_habitat_strength,
};
pub use platypus::{
    PLATYPUS_ADULT_CAP, PLATYPUS_ADULT_TICKS,
    PLATYPUS_BREEDING_TICKS, PLATYPUS_BURROW_CAP,
    PLATYPUS_BURROW_MIN, PLATYPUS_CHEW_TICKS,
    PLATYPUS_CREEK_COOLDOWN, PLATYPUS_CREEK_MIN,
    PLATYPUS_DIVE_TICKS, PLATYPUS_EGG_TICKS,
    PLATYPUS_ESCORT_POINTS, PLATYPUS_ESCORT_TICKS,
    PLATYPUS_FLEE_COOLDOWN, PLATYPUS_FLEE_GRACE_TICKS,
    PLATYPUS_FLEE_TICKS, PLATYPUS_FORAGE_DENSITY_MIN,
    PLATYPUS_HIDDEN_TICKS, PLATYPUS_JUVENILE_TICKS,
    PLATYPUS_MAX, PLATYPUS_PAID_COOLDOWN,
    PLATYPUS_POPULATION_CAP, PLATYPUS_POUCH_CHEW_MIN,
    PLATYPUS_POUCH_MAX, PLATYPUS_PUGGLE_TICKS,
    PLATYPUS_READ_POINTS, PLATYPUS_READ_TICKS,
    PLATYPUS_SPUR_PENALTY, PLATYPUS_SPUR_TICKS,
    PLATYPUS_STEP_TICKS, PLATYPUS_TORPOR_RECOVERY,
    PLATYPUS_TRACK_MIN, Platypus, PlatypusEngine,
    PlatypusEvent, PlatypusFields, PlatypusSpecies,
    PlatypusStage, platypus_activity_permille,
    platypus_habitat_strength,
};
pub use pangolin::{
    PANGOLIN_ADULT_CAP, PANGOLIN_ADULT_TICKS,
    PANGOLIN_BREEDING_TICKS, PANGOLIN_BURROW_CAP,
    PANGOLIN_BURROW_MIN, PANGOLIN_CURL_COOLDOWN,
    PANGOLIN_CURL_MIN_TICKS, PANGOLIN_FEED_TICKS,
    PANGOLIN_FORAGE_DENSITY_MIN, PANGOLIN_GUARD_POINTS,
    PANGOLIN_GUARD_TICKS, PANGOLIN_JUVENILE_TICKS,
    PANGOLIN_MAX, PANGOLIN_MEETING_COOLDOWN,
    PANGOLIN_MEETING_MIN, PANGOLIN_MOUND_CAP,
    PANGOLIN_MOUND_FEED_MIN, PANGOLIN_MOUND_THIN,
    PANGOLIN_PAID_COOLDOWN, PANGOLIN_POPULATION_CAP,
    PANGOLIN_PUP_TICKS, PANGOLIN_RAIN_RECOVERY,
    PANGOLIN_SCENT_RADIUS, PANGOLIN_STEP_TICKS,
    PANGOLIN_TORPOR_RECOVERY, PANGOLIN_TRACK_MIN,
    PANGOLIN_UNCURL_CALM_TICKS, Pangolin, PangolinEngine,
    PangolinEvent, PangolinFields, PangolinSpecies,
    PangolinStage, pangolin_activity_permille,
    pangolin_habitat_strength, pangolin_scents_head,
};
pub use chameleon::{
    CHAMELEON_ADULT_CAP, CHAMELEON_ADULT_TICKS,
    CHAMELEON_AIM_TICKS, CHAMELEON_BREEDING_TICKS,
    CHAMELEON_CAMO_MAX, CHAMELEON_COLD_RECOVERY,
    CHAMELEON_EGG_TICKS, CHAMELEON_FLUSH_COOLDOWN,
    CHAMELEON_FLUSH_TICKS, CHAMELEON_GATHERING_COOLDOWN,
    CHAMELEON_GATHERING_MIN, CHAMELEON_HATCHLING_TICKS,
    CHAMELEON_JUVENILE_TICKS, CHAMELEON_MAX,
    CHAMELEON_PAID_COOLDOWN, CHAMELEON_PERCH_CAP,
    CHAMELEON_PERCH_DENSITY_MIN, CHAMELEON_PERCH_MIN,
    CHAMELEON_POPULATION_CAP, CHAMELEON_SHED_MIN,
    CHAMELEON_STEP_TICKS, CHAMELEON_STRIKE_POINTS,
    CHAMELEON_SWARM_AIM_MIN, CHAMELEON_SWARM_CAP,
    CHAMELEON_SWARM_THIN, CHAMELEON_TORPOR_RECOVERY,
    CHAMELEON_WATCH_TICKS, Chameleon, ChameleonEngine,
    ChameleonEvent, ChameleonFields, ChameleonSpecies,
    ChameleonStage, chameleon_activity_permille,
    chameleon_flushes, chameleon_habitat_strength,
};
pub use axolotl::{
    AXOLOTL_ADULT_CAP, AXOLOTL_ADULT_TICKS,
    AXOLOTL_AIM_TICKS, AXOLOTL_BED_AIM_MIN,
    AXOLOTL_BED_CAP, AXOLOTL_BED_THIN,
    AXOLOTL_BREEDING_TICKS, AXOLOTL_COLD_RECOVERY,
    AXOLOTL_EGG_TICKS, AXOLOTL_GATHERING_COOLDOWN,
    AXOLOTL_GATHERING_MIN, AXOLOTL_GULP_POINTS,
    AXOLOTL_HEAT_RECOVERY, AXOLOTL_JUVENILE_TICKS,
    AXOLOTL_LARVA_TICKS, AXOLOTL_MAX,
    AXOLOTL_PAID_COOLDOWN, AXOLOTL_POPULATION_CAP,
    AXOLOTL_REEDBED_CAP, AXOLOTL_REEDBED_DENSITY_MIN,
    AXOLOTL_REEDBED_MIN, AXOLOTL_REGROWTH_MAX,
    AXOLOTL_STARTLE_COOLDOWN, AXOLOTL_STARTLE_TICKS,
    AXOLOTL_STEP_TICKS, AXOLOTL_TORPOR_RECOVERY,
    AXOLOTL_TRACE_MIN, AXOLOTL_WATCH_TICKS, Axolotl,
    AxolotlEngine, AxolotlEvent, AxolotlFields,
    AxolotlSpecies, AxolotlStage,
    axolotl_activity_permille, axolotl_habitat_strength,
    axolotl_startles,
};
pub use capybara::{
    CAPYBARA_ADULT_CAP, CAPYBARA_ADULT_TICKS,
    CAPYBARA_ALARM_COOLDOWN, CAPYBARA_BOUT_POINTS,
    CAPYBARA_BOUT_TICKS, CAPYBARA_BREEDING_TICKS,
    CAPYBARA_COHESION_MIN, CAPYBARA_COLD_RECOVERY,
    CAPYBARA_FLEE_TICKS, CAPYBARA_FREEZE_TICKS,
    CAPYBARA_GATHERING_COOLDOWN, CAPYBARA_GATHERING_MIN,
    CAPYBARA_JUVENILE_TICKS, CAPYBARA_LAWN_CAP,
    CAPYBARA_LAWN_GRAZE_MIN, CAPYBARA_LAWN_THIN,
    CAPYBARA_MAX, CAPYBARA_PAID_COOLDOWN,
    CAPYBARA_PARASITE_MAX, CAPYBARA_POPULATION_CAP,
    CAPYBARA_PUP_TICKS, CAPYBARA_SPRING_CAP,
    CAPYBARA_SPRING_MIN, CAPYBARA_STEP_TICKS,
    CAPYBARA_TORPOR_RECOVERY, CAPYBARA_TRACE_MIN,
    CAPYBARA_WATCH_TICKS, Capybara, CapybaraBehavior,
    CapybaraCoat, CapybaraEngine, CapybaraEvent,
    CapybaraFields, CapybaraStage,
    capybara_activity_permille, capybara_alarms,
    capybara_habitat_strength,
};
pub use meerkat::{
    MEERKAT_ADULT_CAP, MEERKAT_ADULT_TICKS,
    MEERKAT_ALARM_COOLDOWN, MEERKAT_BELLY_MAX,
    MEERKAT_BOLT_HOLE_CAP, MEERKAT_BREEDING_TICKS,
    MEERKAT_COLD_RECOVERY, MEERKAT_DIGGING_MIN,
    MEERKAT_FLEE_TICKS, MEERKAT_FREEZE_TICKS,
    MEERKAT_GATHERING_COOLDOWN, MEERKAT_GATHERING_MIN,
    MEERKAT_GRUB_CAP, MEERKAT_GRUB_DIG_MIN,
    MEERKAT_GRUB_THIN, MEERKAT_HUDDLE_RECOVERY,
    MEERKAT_JUVENILE_TICKS, MEERKAT_MAX,
    MEERKAT_MOUND_CAP, MEERKAT_MOUND_MIN,
    MEERKAT_PAID_COOLDOWN, MEERKAT_POPULATION_CAP,
    MEERKAT_PUP_TICKS, MEERKAT_SHIFT_TICKS,
    MEERKAT_STEP_TICKS, MEERKAT_SUN_TICKS,
    MEERKAT_UNDERGROUND_AERIAL,
    MEERKAT_UNDERGROUND_TERRESTRIAL,
    MEERKAT_WATCH_POINTS, MEERKAT_WATCH_TICKS,
    MEERKAT_WITNESS_TICKS, Meerkat, MeerkatAlarm,
    MeerkatBehavior, MeerkatCoat, MeerkatEngine,
    MeerkatEvent, MeerkatFields, MeerkatStage,
    meerkat_activity_permille, meerkat_alarm,
    meerkat_habitat_strength, meerkat_sentinel_target,
};
pub use kangaroo::{
    KANGAROO_ADULT_CAP, KANGAROO_ADULT_TICKS,
    KANGAROO_BELLY_MAX, KANGAROO_BOUT_COOLDOWN,
    KANGAROO_BOUT_POINTS, KANGAROO_BOUT_TICKS,
    KANGAROO_BREEDING_TICKS, KANGAROO_FLEE_TICKS,
    KANGAROO_ALERT_TICKS, KANGAROO_GATHERING_COOLDOWN,
    KANGAROO_GATHERING_MIN, KANGAROO_GRASS_CAP,
    KANGAROO_GRASS_GRAZE_MIN, KANGAROO_GRASS_THIN,
    KANGAROO_HOP_RANGE, KANGAROO_HUDDLE_RECOVERY,
    KANGAROO_JOEY_TICKS, KANGAROO_JUVENILE_TICKS,
    KANGAROO_MAX, KANGAROO_PAID_COOLDOWN,
    KANGAROO_POPULATION_CAP, KANGAROO_SHADE_CAP,
    KANGAROO_SHADE_MIN, KANGAROO_STEP_TICKS,
    KANGAROO_THUMP_COOLDOWN, KANGAROO_TRAIL_MIN,
    KANGAROO_WITNESS_TICKS, Kangaroo, KangarooBehavior,
    KangarooCoat, KangarooEngine, KangarooEvent,
    KangarooFields, KangarooStage,
    kangaroo_activity_permille, kangaroo_habitat_strength,
    kangaroo_thump,
};
pub use wombat::{
    WOMBAT_ADULT_CAP, WOMBAT_ADULT_TICKS, WOMBAT_ALARM_COOLDOWN,
    WOMBAT_BELLY_MAX, WOMBAT_BLOCK_TICKS, WOMBAT_BREEDING_TICKS,
    WOMBAT_BURROW_CAP, WOMBAT_BURROW_TICKS,
    WOMBAT_CONFIDENCE_MIN, WOMBAT_DIGGING_MIN,
    WOMBAT_GATHERING_COOLDOWN, WOMBAT_GATHERING_MIN,
    WOMBAT_JOEY_TICKS, WOMBAT_JUVENILE_TICKS, WOMBAT_MARK_FRESH,
    WOMBAT_MARK_POINTS, WOMBAT_MARK_TICKS, WOMBAT_MAX,
    WOMBAT_PAID_COOLDOWN, WOMBAT_POPULATION_CAP, WOMBAT_POST_CAP,
    WOMBAT_ROOT_CAP, WOMBAT_ROOT_DIG_MIN, WOMBAT_ROOT_THIN,
    WOMBAT_STEP_TICKS, WOMBAT_TORPOR_RECOVERY,
    WOMBAT_WITNESS_TICKS, Wombat, WombatBehavior, WombatCoat,
    WombatEngine, WombatEvent, WombatFields, WombatStage,
    wombat_activity_permille, wombat_alarm,
    wombat_habitat_strength,
};
pub use echidna::{
    ECHIDNA_ADULT_CAP, ECHIDNA_ADULT_TICKS, ECHIDNA_ALARM_COOLDOWN,
    ECHIDNA_BELLY_MAX, ECHIDNA_BOUT_POINTS, ECHIDNA_BOUT_TICKS,
    ECHIDNA_BREEDING_TICKS, ECHIDNA_CONFIDENCE_MIN,
    ECHIDNA_COVER_CAP, ECHIDNA_CURLING_TICKS, ECHIDNA_CURLED_TICKS,
    ECHIDNA_FLICK_TICKS, ECHIDNA_GATHERING_COOLDOWN,
    ECHIDNA_GATHERING_MIN, ECHIDNA_JUVENILE_TICKS, ECHIDNA_MAX,
    ECHIDNA_MOUND_CAP, ECHIDNA_MOUND_FLICK_MIN,
    ECHIDNA_MOUND_RICH, ECHIDNA_PAID_COOLDOWN, ECHIDNA_PIT_MIN,
    ECHIDNA_POPULATION_CAP, ECHIDNA_PUGGLE_TICKS,
    ECHIDNA_SENSE_DAY, ECHIDNA_SENSE_NIGHT,
    ECHIDNA_SENSE_TWILIGHT, ECHIDNA_STEP_TICKS,
    ECHIDNA_TEAR_TICKS, ECHIDNA_TORPOR_RECOVERY,
    ECHIDNA_UNCURL_TICKS, ECHIDNA_WITNESS_TICKS, Echidna,
    EchidnaBehavior, EchidnaCoat, EchidnaEngine, EchidnaEvent,
    EchidnaFields, EchidnaStage, echidna_activity_permille,
    echidna_alarm, echidna_habitat_strength, echidna_mound_call,
    echidna_sense_range,
};
pub use koala::{
    KOALA_ADULT_CAP, KOALA_ADULT_TICKS, KOALA_ALARM_COOLDOWN,
    KOALA_BELLY_MAX, KOALA_BELLOW_TICKS, KOALA_BITE_TICKS,
    KOALA_BOUT_POINTS, KOALA_BREEDING_TICKS, KOALA_CLIMB_TICKS,
    KOALA_CONFIDENCE_MIN, KOALA_FAVOURITE_CAP, KOALA_FEED_TICKS,
    KOALA_FREEZE_TICKS, KOALA_GATHERING_COOLDOWN,
    KOALA_GATHERING_MIN, KOALA_JOEY_TICKS, KOALA_JUVENILE_TICKS,
    KOALA_LITTER_MIN, KOALA_MARK_FRESH, KOALA_MARK_TICKS,
    KOALA_MAX, KOALA_PAID_COOLDOWN, KOALA_POPULATION_CAP,
    KOALA_SLEEP_TICKS, KOALA_STEP_TICKS, KOALA_TORPOR_RECOVERY,
    KOALA_TOXIN_MAX, KOALA_TOXIN_PER_BITE, KOALA_TOXIN_SLEEP,
    KOALA_TOXIN_WAKE, KOALA_TREE_CAP, KOALA_TREE_LEAF_MIN,
    KOALA_TREE_RICH, KOALA_WITNESS_TICKS, Koala, KoalaBehavior,
    KoalaCoat, KoalaEngine, KoalaEvent, KoalaFields, KoalaStage,
    koala_activity_permille, koala_alarm, koala_detox_rate,
    koala_habitat_strength, koala_tree_call,
};
pub use bilby::{
    BILBY_POPULATION_CAP, BILBY_ADULT_CAP, BILBY_JOEY_TICKS, BILBY_JUVENILE_TICKS, BILBY_ADULT_TICKS, BILBY_STEP_TICKS, BILBY_DESCEND_TICKS, BILBY_DIG_TICKS, BILBY_PIT_TICKS, BILBY_GRUNT_TICKS, BILBY_BURROW_TICKS, BILBY_UNDERGROUND_TICKS, BILBY_SCATTER_TICKS, BILBY_WITNESS_TICKS, BILBY_GATHERING_MIN, BILBY_GATHERING_COOLDOWN, BILBY_ALARM_COOLDOWN, BILBY_PIT_MIN, BILBY_MAX, BILBY_PATCH_SEED_MIN, BILBY_PATCH_RICH, BILBY_PATCH_CAP, BILBY_HOME_PATCH_CAP, BILBY_BURROW_OPEN, BILBY_BOUT_POINTS, BILBY_PAID_COOLDOWN, BILBY_FROST_RECOVERY, BILBY_BREEDING_TICKS, BILBY_BELLY_MAX, BILBY_CONFIDENCE_MIN, BILBY_HEAT_MAX, BILBY_HEAT_FLUSH_AT, BILBY_HEAT_COOL, BILBY_HEAT_PER_PIT,
    Bilby, BilbyBehavior, BilbyCoat, BilbyEngine, BilbyEvent,
    BilbyFields, BilbyStage, bilby_activity_permille,
    bilby_alarm, bilby_cooling_rate, bilby_habitat_strength,
    bilby_patch_call,
};
pub use quokka::{
    QUOKKA_POPULATION_CAP, QUOKKA_ADULT_CAP, QUOKKA_JOEY_TICKS, QUOKKA_JUVENILE_TICKS, QUOKKA_ADULT_TICKS, QUOKKA_STEP_TICKS, QUOKKA_APPROACH_TICKS, QUOKKA_BROWSE_TICKS, QUOKKA_BITE_TICKS, QUOKKA_GRIN_TICKS, QUOKKA_SHADE_TICKS, QUOKKA_COVER_REST_TICKS, QUOKKA_SCATTER_TICKS, QUOKKA_WITNESS_TICKS, QUOKKA_GATHERING_MIN, QUOKKA_GATHERING_COOLDOWN, QUOKKA_ALARM_COOLDOWN, QUOKKA_PRUNED_MIN, QUOKKA_MAX, QUOKKA_SHRUB_LEAF_MIN, QUOKKA_SHRUB_RICH, QUOKKA_SHRUB_CAP, QUOKKA_HOME_SHRUB_CAP, QUOKKA_COVER_OPEN, QUOKKA_BOUT_POINTS, QUOKKA_PAID_COOLDOWN, QUOKKA_FROST_RECOVERY, QUOKKA_BREEDING_TICKS, QUOKKA_BELLY_MAX, QUOKKA_CONFIDENCE_MIN, QUOKKA_HEAT_MAX, QUOKKA_HEAT_FLUSH_AT, QUOKKA_HEAT_COOL, QUOKKA_HEAT_PER_BITE, QUOKKA_TAIL_FAT_MAX,
    Quokka, QuokkaBehavior, QuokkaCoat, QuokkaEngine, QuokkaEvent,
    QuokkaFields, QuokkaStage, quokka_activity_permille,
    quokka_alarm, quokka_cooling_rate, quokka_habitat_strength,
    quokka_shrub_call,
};
pub use sugar_glider::{
    SUGAR_GLIDER_POPULATION_CAP, SUGAR_GLIDER_ADULT_CAP, SUGAR_GLIDER_JOEY_TICKS, SUGAR_GLIDER_JUVENILE_TICKS, SUGAR_GLIDER_ADULT_TICKS, SUGAR_GLIDER_STEP_TICKS, SUGAR_GLIDER_CLIMB_TICKS, SUGAR_GLIDER_GLIDE_CELLS, SUGAR_GLIDER_GLIDE_DROP, SUGAR_GLIDER_HEIGHT_MAX, SUGAR_GLIDER_LICK_TICKS, SUGAR_GLIDER_LICK_STEP_TICKS, SUGAR_GLIDER_BARK_TICKS, SUGAR_GLIDER_NEST_TICKS, SUGAR_GLIDER_TORPOR_TICKS, SUGAR_GLIDER_TEMP_AWAKE, SUGAR_GLIDER_TEMP_TORPOR, SUGAR_GLIDER_TEMP_READY, SUGAR_GLIDER_SCATTER_TICKS, SUGAR_GLIDER_WITNESS_TICKS, SUGAR_GLIDER_GATHERING_MIN, SUGAR_GLIDER_GATHERING_COOLDOWN, SUGAR_GLIDER_ALARM_COOLDOWN, SUGAR_GLIDER_WEEPING_MIN, SUGAR_GLIDER_MAX, SUGAR_GLIDER_SAP_MIN, SUGAR_GLIDER_SAP_RICH, SUGAR_GLIDER_TREE_CAP, SUGAR_GLIDER_HOME_TREE_CAP, SUGAR_GLIDER_NEST_OPEN, SUGAR_GLIDER_BOUT_POINTS, SUGAR_GLIDER_PAID_COOLDOWN, SUGAR_GLIDER_FROST_RECOVERY, SUGAR_GLIDER_BREEDING_TICKS, SUGAR_GLIDER_BELLY_MAX, SUGAR_GLIDER_CONFIDENCE_MIN, SUGAR_GLIDER_HEAT_MAX, SUGAR_GLIDER_HEAT_FLUSH_AT, SUGAR_GLIDER_HEAT_COOL, SUGAR_GLIDER_HEAT_PER_LICK, SUGAR_GLIDER_FAT_MAX,
    SugarGlider, SugarGliderBehavior, SugarGliderCoat,
    SugarGliderEngine, SugarGliderEvent, SugarGliderFields,
    SugarGliderStage, sugar_glider_activity_permille,
    sugar_glider_alarm, sugar_glider_cooling_rate,
    sugar_glider_habitat_strength, sugar_glider_sap_tree_call,
};
pub use cricket::{
    CRICKET_ADULT_CAP, CRICKET_ADULT_TICKS, CRICKET_EGG_TICKS,
    CRICKET_SING_DENSITY_MIN, CRICKET_NYMPH_TICKS,
    CRICKET_JUVENILE_TICKS, CRICKET_MAX, CRICKET_LISTEN_TICKS,
    CRICKET_POPULATION_CAP, CRICKET_CHORUS_COOLDOWN,
    CRICKET_CHORUS_MIN, CRICKET_HUSH_TICKS,
    CRICKET_STEP_TICKS, CRICKET_SONG_MIN,
    CRICKET_SING_TEMP_MIN_MILLI, Cricket, CricketEngine,
    CricketEvent, CricketFields, CricketSpecies, CricketStage,
    cricket_activity_permille, cricket_chirps_per_minute,
    cricket_dolbear_temp_c, cricket_habitat_strength,
};
pub use owl::{
    OWL_ADULT_CAP, OWL_ADULT_TICKS, OWL_EGG_TICKS,
    OWL_STOOP_DENSITY_MIN, OWL_OWLET_TICKS,
    OWL_FLEDGLING_TICKS, OWL_MAX, OWL_WATCH_TICKS,
    OWL_POPULATION_CAP, OWL_PARLIAMENT_COOLDOWN,
    OWL_PARLIAMENT_MIN, OWL_FLUSH_TICKS,
    OWL_STEP_TICKS, OWL_SHADOW_MIN,
    OWL_PREY_NOISE_FULL, Owl, OwlEngine,
    OwlEvent, OwlFields, OwlSpecies, OwlStage,
    owl_activity_permille, owl_hearing_permille,
    owl_prey_noise, owl_habitat_strength,
};
pub use deer::{
    DEER_ADULT_CAP, DEER_ADULT_TICKS, DEER_HIDDEN_TICKS,
    DEER_BROWSE_DENSITY_MIN, DEER_FAWN_TICKS,
    DEER_YEARLING_TICKS, DEER_MAX, DEER_COMPANY_TICKS,
    DEER_POPULATION_CAP, DEER_HERD_COOLDOWN,
    DEER_HERD_MIN, DEER_STARTLE_TICKS,
    DEER_STEP_TICKS, DEER_TRAIL_MIN,
    DEER_OWLS_FULL, Deer, DeerEngine,
    DeerEvent, DeerFields, DeerSpecies, DeerStage,
    deer_activity_permille, deer_alert_permille,
    deer_antler_points, deer_owls_overhead,
    deer_habitat_strength,
};
pub use fox::{
    FOX_ADULT_CAP, FOX_ADULT_TICKS, FOX_EARTH_TICKS,
    FOX_COVER_DENSITY_MIN, FOX_CUB_TICKS,
    FOX_YOUNGSTER_TICKS, FOX_MAX, FOX_SHADOW_TICKS,
    FOX_POPULATION_CAP, FOX_SKULK_COOLDOWN,
    FOX_SKULK_MIN, FOX_BOLT_TICKS,
    FOX_STEP_TICKS, FOX_CACHE_MIN,
    FOX_DEER_FULL, Fox, FoxEngine,
    FoxEvent, FoxFields, FoxSpecies, FoxStage,
    fox_activity_permille, fox_stalk_permille,
    fox_brush_plume, fox_prey_deer,
    fox_habitat_strength,
};
pub use rabbit::{
    RABBIT_ADULT_CAP, RABBIT_ADULT_TICKS,
    RABBIT_WARREN_TICKS, RABBIT_COVER_DENSITY_MIN,
    RABBIT_KIT_TICKS, RABBIT_YOUNGSTER_TICKS,
    RABBIT_MAX, RABBIT_STILLNESS_TICKS,
    RABBIT_POPULATION_CAP, RABBIT_COLONY_COOLDOWN,
    RABBIT_COLONY_MIN, RABBIT_BOLT_TICKS,
    RABBIT_FREEZE_TICKS, RABBIT_STEP_TICKS,
    RABBIT_LAWN_MIN, RABBIT_FOX_FULL, Rabbit,
    RabbitEngine, RabbitEvent, RabbitFields,
    RabbitSpecies, RabbitStage,
    rabbit_activity_permille, rabbit_alarm_permille,
    rabbit_ear_span, rabbit_danger_foxes,
    rabbit_habitat_strength,
};
pub use trophic::{
    TROPHIC_DISTURB_COOLDOWN, TROPHIC_DISTURB_MIN,
    TROPHIC_FRAGILE_BALANCE, TROPHIC_FRAGILE_TICKS,
    TROPHIC_GROUPS, TROPHIC_HARMONY_BALANCE,
    TROPHIC_HARMONY_DIVERSITY, TROPHIC_HARMONY_TICKS,
    TROPHIC_HOTSPOT_MIN, TROPHIC_KEYSTONE_COOLDOWN,
    TROPHIC_LEVELS, TROPHIC_RECOVERY_BALANCE,
    TROPHIC_SPLAT_RADIUS, TrophicCensus, TrophicEngine,
    TrophicEvent, TrophicGroup, TrophicLevel,
    TrophicSighting, TrophicState,
    trophic_balance_permille, trophic_harmony_points,
    trophic_keystone, trophic_ratio_score, trophic_state,
};
pub use frost::{
    FROST_BREAKTHROUGH_CHILL_MILLI,
    FROST_BREAKTHROUGH_STAMINA, FROST_CRACK_BREAK,
    FROST_CRACK_WARN, FROST_CREAK_COOLDOWN,
    FROST_CROSSING_MIN, FROST_FREEZE_OVER_CELLS,
    FROST_FREEZE_SKIN_MILLI, FROST_HEAVY_LEN,
    FROST_HOLE_TICKS, FROST_ICE_MAX, FROST_LAYER_CREDIT,
    FROST_MELT_SKIN_MILLI, FROST_REFREEZE_COOLDOWN,
    FROST_SLIDE_MIN, FROST_SLIDE_MOMENTUM_MIN,
    FROST_THIN_MAX, FrostEngine, FrostEvent, FrostFields,
    FrostState, IceClass, frost_crossing_points,
    frost_load_stress, frost_skin_milli,
};
pub use beaver::{
    BEAVER_ALARM_COOLDOWN, BEAVER_ALARM_RADIUS,
    BEAVER_BURN_TICKS, BEAVER_CROSSING_MIN,
    BEAVER_DAM_COMPLETE, BEAVER_DAM_MAX,
    BEAVER_GNAW_WORK, BEAVER_BUILD_WORK,
    BEAVER_HIDE_TICKS, BEAVER_LEAK_BREAK,
    BEAVER_LEAK_PRESSURE, BEAVER_LOGS_PER_TREE,
    BEAVER_PLAN_MAX, BEAVER_POND_MAX,
    BEAVER_PREDATOR_RADIUS, BEAVER_STILL_COOLDOWN,
    BEAVER_STILL_MAX, BEAVER_STILL_MIN,
    BEAVER_STILL_POINTS, BEAVER_STILL_TICKS,
    BEAVER_SURGE_DAMAGE, BEAVER_SURGE_PRESSURE,
    BEAVER_SURGE_TICKS, BEAVER_WITNESS_POINTS,
    BEAVER_WITNESS_RADIUS, BeaverEngine, BeaverEvent,
    BeaverFields, BeaverState, beaver_crossing_points,
    beaver_pond_target, beaver_pressure,
    beaver_workers,
};
pub use aurora::{
    AURORA_CHARGE_MAX, AURORA_CHARGE_MIN,
    AURORA_CORONA_POINTS, AURORA_CROSSING_MIN,
    AURORA_DISCHARGE_POINTS, AURORA_DISCHARGE_STAMINA,
    AURORA_FIRST_LIGHT_CELLS, AURORA_HUSH_TICKS,
    AURORA_INTENSITY_MAX, AURORA_KP_PERIOD,
    AURORA_SUBSTORM_KP, AURORA_SUBSTORM_PERIOD,
    AURORA_SUBSTORM_WINDOW, AURORA_WITNESS_COOLDOWN,
    AURORA_WITNESS_MIN, AURORA_WITNESS_POINTS,
    AURORA_WITNESS_TICKS, AuroraEngine, AuroraEvent,
    AuroraFields, AuroraHue, AuroraState,
    aurora_charge_rate, aurora_crossing_points,
    aurora_kp, aurora_visibility,
};
pub use badger::{
    BADGER_ALARM_COOLDOWN, BADGER_ALARM_RADIUS,
    BADGER_DIG_TICKS, BADGER_EMERGE_STAGGER,
    BADGER_ENTRANCES_MAX, BADGER_ENTRANCES_START,
    BADGER_HIDE_TICKS, BADGER_LATRINES,
    BADGER_MUSK_MAX, BADGER_PATH_FOLLOW_MIN,
    BADGER_PATH_MIN, BADGER_PLAY_POINTS,
    BADGER_PREDATOR_RADIUS, BADGER_TERRITORY_RADIUS,
    BADGER_TOUR_POINTS, BADGER_WATCH_MAX,
    BADGER_WATCH_MIN, BADGER_WITNESS_COOLDOWN,
    BADGER_WITNESS_POINTS, BADGER_WITNESS_TICKS,
    Badger, BadgerEngine, BadgerEvent, BadgerFields,
    BadgerRole, BadgerState, badger_clan,
    badger_comes_out, badger_feast, badger_path_points,
};
pub use bat::{
    BAT_ALARM_COOLDOWN, BAT_ALARM_RADIUS,
    BAT_DRINK_SPOTS, BAT_ECHO_POINTS, BAT_ECHO_STRONG,
    BAT_ECHO_TICKS, BAT_EMERGE_STAGGER, BAT_FLEDGE_TICKS,
    BAT_HIDE_TICKS, BAT_LANE_FOLLOW_MIN, BAT_LANE_MIN,
    BAT_PREDATOR_RADIUS, BAT_PULSE_EVERY,
    BAT_TERRITORY_RADIUS, BAT_TOUR_POINTS, BAT_WATCH_MAX,
    BAT_WATCH_MIN, BAT_WITNESS_COOLDOWN,
    BAT_WITNESS_POINTS, BAT_WITNESS_TICKS, Bat, BatEngine,
    BatEvent, BatFields, BatRole, BatState, bat_colony,
    bat_comes_out, bat_feast, bat_flies, bat_lane_points,
};
pub use otter::{
    OTTER_ALARM_COOLDOWN, OTTER_ALARM_RADIUS,
    OTTER_FISHING_HOLES, OTTER_HIDE_TICKS, OTTER_ICE_SEAL,
    OTTER_LANE_FOLLOW_MIN, OTTER_LANE_MIN,
    OTTER_PREDATOR_RADIUS, OTTER_ROMP_STAGGER,
    OTTER_SPLASH_POINTS, OTTER_SPLASH_TICKS,
    OTTER_TERRITORY_RADIUS, OTTER_TOUR_POINTS,
    OTTER_WAKE_STRONG, OTTER_WATCH_MAX, OTTER_WATCH_MIN,
    OTTER_WEAN_TICKS, OTTER_WITNESS_COOLDOWN,
    OTTER_WITNESS_POINTS, OTTER_WITNESS_TICKS, Otter,
    OtterEngine, OtterEvent, OtterFields, OtterMood,
    OtterRole, OtterState, otter_comes_out, otter_family,
    otter_lane_points, otter_rain_bonus,
};
pub use wolf::{
    WOLF_ALARM_COOLDOWN, WOLF_ALARM_RADIUS, WOLF_CHORUS_POINTS,
    WOLF_CHORUS_TICKS, WOLF_GATHER_STAGGER, WOLF_HIDE_TICKS,
    WOLF_HOWL_TICKS, WOLF_HUNGER_FEED, WOLF_HUNGER_HUNT,
    WOLF_HUNTING_GROUNDS, WOLF_MARKED_POINTS, WOLF_MARKED_TICKS,
    WOLF_PREDATOR_RADIUS, WOLF_SCENT_POSTS, WOLF_SCENT_STRONG,
    WOLF_STAMINA_MAX, WOLF_TAKEDOWN_POINTS, WOLF_TERRITORY_RADIUS,
    WOLF_TOUR_POINTS, WOLF_TRAIL_FOLLOW_MIN, WOLF_TRAIL_MIN,
    WOLF_WATCH_MAX, WOLF_WATCH_MIN, WOLF_WEAN_TICKS,
    WOLF_WITNESS_COOLDOWN, Wolf, WolfEngine, WolfEvent,
    WolfFields, WolfMood, WolfRole, WolfState, wolf_comes_out,
    wolf_pack, wolf_scent_carries, wolf_trail_points,
};
pub use lynx::{
    LYNX_ALARM_COOLDOWN, LYNX_ALARM_RADIUS, LYNX_CACHE_POINTS,
    LYNX_CACHE_TICKS, LYNX_CIRCUIT_FOLLOW_MIN, LYNX_CIRCUIT_MIN,
    LYNX_COVERTS, LYNX_FEED_TICKS, LYNX_HIDE_TICKS,
    LYNX_HUNGER_FEED, LYNX_HUNGER_HUNT, LYNX_PLAY_POINTS,
    LYNX_PLAY_TICKS, LYNX_POUNCE_POINTS, LYNX_PREDATOR_RADIUS,
    LYNX_SCRAPE_FRESH, LYNX_SCRAPE_POINTS, LYNX_SCRAPE_POSTS,
    LYNX_SCRAPE_TICKS, LYNX_SNOWSHOE_MIN, LYNX_STALK_TICKS,
    LYNX_TERRITORY_RADIUS, LYNX_TOUR_POINTS, LYNX_WATCH_MAX,
    LYNX_WATCH_MIN, LYNX_WITNESS_COOLDOWN, LYNX_WOLF_RADIUS,
    Lynx, LynxEngine, LynxEvent, LynxFields, LynxMood, LynxRole,
    LynxState, lynx_circuit_points, lynx_comes_out,
    lynx_household, lynx_scrape_holds, lynx_snow_speed,
};
pub use bear::{
    BEAR_ALARM_COOLDOWN, BEAR_ALARM_RADIUS, BEAR_EMERGENCE_POINTS,
    BEAR_EMERGENCE_TICKS, BEAR_EMERGENCE_WINDOW, BEAR_FEED_TICKS,
    BEAR_FISHING_POINTS, BEAR_GROUNDS, BEAR_GROUND_BERRY,
    BEAR_GROUND_DIGGING, BEAR_GROUND_FISHING, BEAR_HIDE_TICKS,
    BEAR_HUNGER_FEED, BEAR_HUNGER_FORAGE, BEAR_PACK_YIELD,
    BEAR_PATH_FOLLOW_MIN, BEAR_PATH_MIN, BEAR_PLAY_POINTS,
    BEAR_PLAY_TICKS, BEAR_PREDATOR_RADIUS, BEAR_RIVAL_RADIUS,
    BEAR_RUB_TREES, BEAR_SETTLE_TICKS, BEAR_SIGN_FRESH,
    BEAR_SIGN_POINTS, BEAR_SIGN_TICKS, BEAR_SNOW_MIN,
    BEAR_STIR_COOLDOWN, BEAR_STIR_TICKS, BEAR_TERRITORY_RADIUS,
    BEAR_TOUR_POINTS, BEAR_WATCH_MAX, BEAR_WATCH_MIN,
    BEAR_WITNESS_COOLDOWN, Bear, BearEngine, BearEvent,
    BearFields, BearMood, BearRole, BearState, bear_comes_out,
    bear_family, bear_fat_gain, bear_feed_ticks, bear_mild,
    bear_path_points, bear_sign_holds, bear_snow_speed,
    bear_starting_fat,
};
pub use squirrel::{
    Cache, CacheState, SQUIRREL_ALARM_COOLDOWN,
    SQUIRREL_ALARM_RADIUS, SQUIRREL_BARK_POINTS,
    SQUIRREL_BARK_RADIUS, SQUIRREL_BURY_POINTS,
    SQUIRREL_BURY_TICKS, SQUIRREL_CACHE_CAP, SQUIRREL_DIG_TICKS,
    SQUIRREL_FORGET_PERCENT, SQUIRREL_FREEZE_TICKS,
    SQUIRREL_HIDE_TICKS, SQUIRREL_MAST_ACORN, SQUIRREL_MAST_HAZEL,
    SQUIRREL_MAST_PINECONE, SQUIRREL_PREDATOR_RADIUS,
    SQUIRREL_RETRIEVAL_GAP, SQUIRREL_RETRIEVAL_POINTS,
    SQUIRREL_ROUTE_FOLLOW_MIN, SQUIRREL_ROUTE_MIN,
    SQUIRREL_SIGN_FRESH, SQUIRREL_SIGN_POINTS, SQUIRREL_SIGN_TICKS,
    SQUIRREL_SNOW_MIN, SQUIRREL_TERRITORY_RADIUS,
    SQUIRREL_TOUR_POINTS, SQUIRREL_TREES, SQUIRREL_WATCH_MAX,
    SQUIRREL_WATCH_MIN, SQUIRREL_WITNESS_COOLDOWN, Squirrel,
    SquirrelEngine, SquirrelEvent, SquirrelFields, SquirrelMood,
    SquirrelRole, SquirrelState, squirrel_comes_out,
    squirrel_dig_holds, squirrel_family, squirrel_gather_ticks,
    squirrel_mast_name, squirrel_mast_rate, squirrel_route_points,
    squirrel_speed,
};
pub use mole::{
    MOLE_ALARM_COOLDOWN, MOLE_ALARM_RADIUS, MOLE_DEEP_POINTS,
    MOLE_DEEP_RADIUS, MOLE_DEEP_TICKS, MOLE_EAT_TICKS,
    MOLE_ESCAPE_PERCENT, MOLE_FLOOD_COLLAPSE, MOLE_GROUNDS,
    MOLE_HAUL_POINTS, MOLE_HIDE_TICKS, MOLE_HILL_EVERY,
    MOLE_HILL_POINTS, MOLE_HILL_TICKS, MOLE_LARDER_CAP,
    MOLE_MEAL_GAP, MOLE_MOIST_MIN, MOLE_PREDATOR_RADIUS,
    MOLE_RUN_FOLLOW_MIN, MOLE_RUN_MIN, MOLE_SIGN_FRESH,
    MOLE_SIGN_POINTS, MOLE_SIGN_TICKS, MOLE_TERRITORY_RADIUS,
    MOLE_TOUR_POINTS, MOLE_WATCH_MAX, MOLE_WATCH_MIN,
    MOLE_WITNESS_COOLDOWN, MOLE_WORM_BRANDLING, MOLE_WORM_LOB,
    MOLE_WORM_REDHEAD, MoleAnimal, MoleEngine, MoleEvent, MoleFields,
    MoleEngineState, MoleMood, MoleRole, Worm, WormState, mole_dig_ticks,
    mole_digs, mole_family, mole_heave_holds, mole_run_points,
    mole_speed, mole_worm_name, mole_worm_rate,
};
pub use crane::{
    CRANE_ALARM_COOLDOWN, CRANE_ALARM_RADIUS, CRANE_BUGLE_GAP,
    CRANE_CIRCLE_TICKS, CRANE_DANCE_POINTS, CRANE_DANCE_TICKS,
    CRANE_DEPART_FAT, CRANE_DEPART_TICKS, CRANE_FLUSH_POINTS,
    CRANE_FLUSH_TICKS, CRANE_GROUNDS, CRANE_GROUND_MARSH,
    CRANE_GROUND_MEADOW, CRANE_GROUND_STUBBLE,
    CRANE_LANE_FOLLOW_MIN, CRANE_LANE_MIN, CRANE_LEADER_ROTATE,
    CRANE_PREDATOR_RADIUS, CRANE_SIGN_FRESH, CRANE_SIGN_POINTS,
    CRANE_SIGN_TICKS, CRANE_SKEIN_POINTS,
    CRANE_TERRITORY_RADIUS, CRANE_TOUR_POINTS,
    CRANE_VIGILANCE_RADIUS, CRANE_WATCH_MAX, CRANE_WATCH_MIN,
    CRANE_WITNESS_COOLDOWN, CraneBird, CraneEngine,
    CraneEngineState, CraneEvent, CraneFields, CraneMood,
    CraneRole, crane_bugle_carries, crane_family, crane_feed_rate,
    crane_flies, crane_flight_gap, crane_flight_speed,
    crane_ground_name, crane_lane_points,
};
pub use weasel::{
    WEASEL_ALARM_COOLDOWN, WEASEL_ALARM_RADIUS,
    WEASEL_DANCE_POINTS, WEASEL_DANCE_TICKS, WEASEL_DIVE_POINTS,
    WEASEL_DIVE_TICKS, WEASEL_ERMINE_POINTS, WEASEL_ERMINE_WHITE,
    WEASEL_GROUNDS, WEASEL_GROUND_HEDGEROW, WEASEL_GROUND_MARSH,
    WEASEL_GROUND_MEADOW, WEASEL_GROUND_WALL,
    WEASEL_GROUND_WARREN, WEASEL_GROUND_WOODPILE,
    WEASEL_HIDE_TICKS, WEASEL_LARDER_MAX,
    WEASEL_PREDATOR_RADIUS, WEASEL_RUN_FOLLOW_MIN, WEASEL_RUN_MIN,
    WEASEL_SIGN_FRESH, WEASEL_SIGN_POINTS, WEASEL_SIGN_TICKS,
    WEASEL_TERRITORY_RADIUS, WEASEL_TOUR_POINTS,
    WEASEL_VIGILANCE_RADIUS, WEASEL_WATCH_MAX, WEASEL_WATCH_MIN,
    WEASEL_WITNESS_COOLDOWN, Weasel, WeaselCoat, WeaselEngine,
    WeaselEngineState, WeaselEvent, WeaselFields, WeaselMood,
    WeaselRole, weasel_activity, weasel_bound_gap, weasel_camo,
    weasel_coat_target, weasel_family, weasel_ground_name,
    weasel_hunt_chance, weasel_hunts, weasel_prey_name,
    weasel_run_points,
};
pub use boar::{
    BOAR_ALARM_RADIUS, BOAR_CHARGE_COOLDOWN, BOAR_CHARGE_POINTS,
    BOAR_CHARGE_RADIUS, BOAR_FARROW_TICKS, BOAR_GROUNDS,
    BOAR_GROUND_BEECH, BOAR_GROUND_OAK, BOAR_GROUND_ORCHARD,
    BOAR_GROUND_REED, BOAR_GROUND_ROOT_MEADOW, BOAR_GROUND_WORM,
    BOAR_HIDE_TICKS, BOAR_MUD_CAKED, BOAR_PIGLET_POINTS,
    BOAR_REGROWTH_TICKS, BOAR_RUB_TICKS, BOAR_SIGN_FRESH,
    BOAR_SIGN_POINTS, BOAR_SIGN_TICKS, BOAR_STAND_RADIUS,
    BOAR_TELEGRAPH_TICKS, BOAR_TERRITORY_RADIUS,
    BOAR_TOUR_POINTS, BOAR_TRAIL_FOLLOW_MIN, BOAR_TRAIL_MIN,
    BOAR_WALLOW_POINTS, BOAR_WALLOW_TICKS, BOAR_WATCH_MAX,
    BOAR_WATCH_MIN, BOAR_WITNESS_COOLDOWN, Boar, BoarEngine,
    BoarEngineState, BoarEvent, BoarFields, BoarMood, BoarRole,
    boar_activity, boar_food_name, boar_forages,
    boar_ground_name, boar_heat_rate, boar_root_chance,
    boar_sounder, boar_trail_points,
};
pub use ant::{
    ANT_ALARM_COOLDOWN, ANT_ALARM_RADIUS, ANT_ALARM_TICKS,
    ANT_APHID_POINTS, ANT_COLUMN_POINTS, ANT_FLIGHT_COOLDOWN,
    ANT_FLIGHT_TICKS, ANT_HARVEST_TICKS, ANT_MOUND_SOUND,
    ANT_MOVE_EVERY, ANT_NUPTIAL_POINTS, ANT_SIGN_FRESH,
    ANT_SIGN_POINTS, ANT_SIGN_TICKS, ANT_STATIONS,
    ANT_STATION_APHID, ANT_STATION_FRUIT, ANT_STATION_HONEYDEW,
    ANT_STATION_PREY, ANT_STATION_RESIN, ANT_STATION_SEED,
    ANT_SWARM_POINTS, ANT_TERRITORY_RADIUS, ANT_TOUR_POINTS,
    ANT_TRAIL_FOLLOW_MIN, ANT_TRAIL_MIN, ANT_WATCH_MAX,
    ANT_WATCH_MIN, ANT_WITNESS_COOLDOWN, Ant, AntEngine,
    AntEngineState, AntEvent, AntFields, AntMood, AntRole,
    ant_activity, ant_colony, ant_food_name, ant_forages,
    ant_harvest_chance, ant_station_name, ant_trail_points,
    ant_warmth_rate,
};
pub use heron::{
    HERON_ALARM_COOLDOWN, HERON_ALARM_RADIUS, HERON_ALARM_TICKS,
    HERON_COURTSHIP_POINTS, HERON_FEEDING_POINTS, HERON_FLIGHT_EVERY,
    HERON_ICE_CLOSES, HERON_LANE_FOLLOW_MIN, HERON_LANE_MIN,
    HERON_NEST_SOUND, HERON_SIGN_FRESH, HERON_SIGN_POINTS,
    HERON_SIGN_TICKS, HERON_STALK_TICKS, HERON_STATIONS,
    HERON_STATION_FROG, HERON_STATION_MARSH, HERON_STATION_MEADOW,
    HERON_STATION_POND, HERON_STATION_REED, HERON_STATION_RIFFLE,
    HERON_STEP_EVERY, HERON_STRIKE_POINTS, HERON_TERRITORY_RADIUS,
    HERON_TOUR_POINTS, HERON_WATCH_MAX, HERON_WATCH_MIN,
    HERON_WITNESS_COOLDOWN, Heron, HeronEngine, HeronEngineState,
    HeronEvent, HeronFields, HeronMood, HeronRole, heron_activity,
    heron_family, heron_feeds, heron_lane_points,
    heron_patience_rate, heron_prey_name, heron_station_name,
    heron_strike_chance,
};
pub use thermal::{
    AMBIENT_MAX_MILLI, AMBIENT_MIN_MILLI, BASK_SUN_MIN,
    BODY_START_MILLI, EXTREME_DRAIN_PER_TICK, HOT_MAX_MILLI,
    SLUGGISH_MAX_MILLI, SWEET_BONUS_CAP, SWEET_MIN_STREAK,
    THERMAL_WARN_COOLDOWN, TORPID_MAX_MILLI, ThermalEngine,
    ThermalEvent, ThermalZone, WARM_MAX_MILLI,
    WARM_REFUEL_PER_TICK, front_delta_milli,
    season_base_milli,
};
pub use scent::{
    DANGER_SCENT_REFLEX_FILL, DANGER_SCENT_WARN, DANGER_WARN_COOLDOWN,
    PREY_SCENT_ALERT, PREY_SCENT_BOLT, SCENT_CHANNELS, SNIFF_COOLDOWN,
    SNIFF_MIN_STRENGTH, ScentChannel, ScentEngine, ScentEvent, ScentSample,
    SCENT_SCALE, ScentSource, ScentTrackBonus, TRACK_BONUS_CAP,
    TRACK_MIN_STEPS,
    direction_arrow,
};
pub use interrupts::{InterruptQueue, PendingInterrupt};
pub use in_game_upgrade::*;
pub use laser::*;
pub use menu::*;
pub use meteor::*;
pub use misc::*;
pub use particle::*;
pub use particles::{ParticleEngine, MAX_PARTICLES, REDUCED_MOTION_DENSITY};
pub mod bestiary;
pub mod flow_field;
pub use flow_field::*;
pub mod floating_text;
pub mod quest;
pub mod replay;
pub mod rivals;
pub mod seed;
pub use floating_text::FloatingText;
pub use planet::*;
pub use power_up::*;
pub use power_up_type::*;
pub use run_director::{ComboMeter, RunDirector, ScoreLedger, ScoreSource};
pub use quest::*;
pub use replay::{
    Highlight, HighlightKind, MAX_REPLAY_FRAMES, REPLAY_SPEEDS, REPLAY_STORE_FILE,
    ReplayAction, ReplayFrame, ReplayInput, ReplayRecording, ReplaySlot, ReplaySnapshot,
    ReplayStore, ReplayTheater, RivalFrame, SHARE_CODE_PREFIX, decode_share_code,
    encode_share_code, replay_event,
};
pub use rivals::{
    Rival, RivalBoard, RivalDirector, RivalEvent, RivalPersonality,
};
pub use seed::{
    BONUS_TTL_TICKS, POISON_TTL_TICKS, RunFingerprint, SEED_CODE_PREFIX, SEED_STORE_FILE,
    SeedCode, SeedEntry, SeedEntryInput, SeedInput, SeedRecord, SeedStore, TICKS_PER_SECOND,
    challenge_seed, derive_seed, is_challenge_mode, parse_seed_input, seed_hud_label,
    seed_short_id, seed_summary_lines, splitmix64,
};
pub use save_state::*;
pub use saw::*;
pub use shop_item::*;
pub use statistics::*;
pub use theme::*;
pub use time_of_day::*;
pub use tournament::*;
pub use turret::*;
pub use weather::*;
pub mod artifact;
pub mod bounty;
pub mod companion;
pub mod craftable_item;
pub mod crop;
pub mod egg;
pub mod equipment;
pub mod faction;
pub mod fish;
pub mod hero_class;
pub mod resource;
pub mod stock;
pub use artifact::Artifact;
pub use bounty::{Bounty, BountyType};
pub use companion::{Companion, CompanionType};
pub use craftable_item::CraftableItem;
pub use crop::Crop;
pub use egg::EggType;
pub use equipment::Equipment;
pub use faction::Faction;
pub use fish::Fish;
pub use hero_class::HeroClass;
pub use resource::Resource;
pub mod real_estate;
pub mod vehicle;
pub use real_estate::Property;
pub use stock::Stock;
pub use vehicle::Vehicle;
pub mod spell;
pub use spell::SpellType;
pub mod dungeon;
