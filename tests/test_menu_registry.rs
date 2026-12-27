use std::collections::HashSet;

use snake_game::game::menu::{
    MENU_ENTRIES, MENU_ENTRY_COUNT, MenuAction, activate, menu_entry, next_selection,
    previous_selection,
};
use snake_game::game::{Difficulty, Game, GameMode, GameState, Theme};
use snake_game::snake::Point;

fn new_game() -> Game {
    Game::new(40, 40, false, 'x', Theme::Classic, Difficulty::Normal)
}

#[test]
fn catalog_labels_are_unique_and_indices_are_stable() {
    let mut labels = HashSet::new();
    for (index, entry) in MENU_ENTRIES.iter().enumerate() {
        assert!(labels.insert(entry.label), "duplicate label: {}", entry.label);
        assert_eq!(menu_entry(index).map(|entry| entry.label), Some(entry.label));
    }
    assert_eq!(menu_entry(MENU_ENTRIES.len()).map(|entry| entry.label), None);
    assert_eq!(MENU_ENTRY_COUNT, MENU_ENTRIES.len());
    assert!(!MENU_ENTRIES.is_empty());

    for (index, label) in [(32, "Vampire Mode"), (42, "Dodgeball Mode"), (83, "Pinball Mode")] {
        assert_eq!(menu_entry(index).map(|entry| entry.label), Some(label));
    }

    let mut modes = Vec::new();
    for entry in MENU_ENTRIES {
        if let MenuAction::Start(mode) = entry.action {
            assert!(!modes.contains(&mode), "duplicate mode: {mode:?}");
            modes.push(mode);
        }
    }
    assert_eq!(modes.len(), GameMode::ALL.len());
    for mode in GameMode::ALL {
        assert!(modes.contains(mode), "missing menu action for {mode:?}");
    }
}

#[test]
fn every_mode_entry_activates_its_registered_mode() {
    for (index, entry) in MENU_ENTRIES.iter().enumerate() {
        let MenuAction::Start(expected_mode) = entry.action else {
            continue;
        };
        let mut game = new_game();
        assert!(activate(&mut game, index), "inactive entry: {}", entry.label);
        assert_eq!(game.mode, expected_mode, "wrong mode for {}", entry.label);
    }
}

#[test]
fn formerly_misaligned_entries_select_their_visible_modes() {
    let expected = [
        (64, "Event Horizon Mode", GameMode::EventHorizon),
        (71, "Gravity Well", GameMode::GravityWell),
        (72, "Conveyor Mode", GameMode::Conveyor),
        (73, "Firestorm Mode", GameMode::Firestorm),
        (74, "Ice Rink", GameMode::IceRink),
        (75, "Black Hole", GameMode::BlackHole),
        (77, "Turret Battery Mode", GameMode::TurretBattery),
        (162, "Lockdown Mode", GameMode::Lockdown),
        (163, "Pendulum Mode", GameMode::Pendulum),
        (164, "Clockwork Mode", GameMode::Clockwork),
        (165, "Vault Mode", GameMode::Vault),
        (166, "Pressure Plates", GameMode::PressurePlates),
        (167, "Roundabout Mode", GameMode::Roundabout),
        (168, "Cascade Mode", GameMode::Cascade),
        (169, "Windmill Mode", GameMode::Windmill),
        (170, "Booby Traps", GameMode::BoobyTrap),
        (171, "Hornet Nest", GameMode::HornetNest),
        (172, "Spider Web", GameMode::SpiderWeb),
        (173, "Rat Nest", GameMode::RatNest),
        (174, "Locust Swarm", GameMode::LocustSwarm),
        (175, "Hailstorm Mode", GameMode::Hailstorm),
        (176, "Greenhouse Mode", GameMode::Greenhouse),
        (178, "Siren Song", GameMode::Siren),
        (179, "Tumbleweed Mode", GameMode::Tumbleweed),
        (180, "Overgrowth Mode", GameMode::Overgrowth),
        (181, "Knightfall Mode", GameMode::Knightfall),
        (182, "Express Train", GameMode::ExpressTrain),
        (183, "Roomba Rampage", GameMode::Roomba),
        (184, "Lawnmower Mayhem", GameMode::Lawnmower),
        (185, "Forklift Frenzy", GameMode::Forklift),
        (186, "Zamboni Zen", GameMode::Zamboni),
        (187, "Harvester Havoc", GameMode::Harvester),
        (188, "Bulldozer Blitz", GameMode::Bulldozer),
        (189, "Cement Mixer Mayhem", GameMode::CementMixer),
        (190, "Garbage Truck Tussle", GameMode::GarbageTruck),
        (191, "Street Sweeper Sweep", GameMode::StreetSweeper),
        (192, "Fire Truck Frenzy", GameMode::FireTruck),
        (193, "Ambulance Rush", GameMode::Ambulance),
        (194, "Police Patrol", GameMode::PoliceCar),
        (195, "Ice Cream Truck", GameMode::IceCreamTruck),
        (196, "Mail Truck", GameMode::MailTruck),
        (197, "Tow Truck", GameMode::TowTruck),
        (198, "Snowplow", GameMode::Snowplow),
        (199, "Excavator", GameMode::Excavator),
        (200, "Crane", GameMode::Crane),
        (201, "Dump Truck", GameMode::DumpTruck),
        (202, "Asphalt Paver", GameMode::AsphaltPaver),
        (203, "Wheel Loader", GameMode::WheelLoader),
        (204, "Skid Steer Loader", GameMode::SkidSteerLoader),
        (205, "Backhoe Loader", GameMode::BackhoeLoader),
        (206, "Motor Grader", GameMode::MotorGrader),
        (207, "Water Truck", GameMode::WaterTruck),
        (208, "Fuel Tanker", GameMode::FuelTanker),
        (209, "Vacuum Truck", GameMode::VacuumTruck),
        (210, "Concrete Pump", GameMode::ConcretePump),
        (211, "Pile Driver", GameMode::PileDriver),
        (212, "Trencher", GameMode::Trencher),
        (213, "Scraper", GameMode::Scraper),
        (214, "Telehandler", GameMode::Telehandler),
        (215, "Scissor Lift", GameMode::ScissorLift),
        (216, "Boom Lift", GameMode::BoomLift),
        (217, "Sewer Jetter", GameMode::SewerJetter),
        (218, "Directional Drill", GameMode::DirectionalDrill),
        (219, "Hydro Excavator", GameMode::HydroExcavator),
        (220, "Cold Planer", GameMode::ColdPlaner),
        (221, "Slipform Paver", GameMode::SlipformPaver),
        (222, "Line Striper", GameMode::LineStriper),
        (223, "Guardrail Installer", GameMode::GuardrailInstaller),
        (224, "Pothole Patcher", GameMode::PotholePatcher),
        (225, "Crack Sealer", GameMode::CrackSealer),
    ];
    for (index, label, mode) in expected {
        let entry = menu_entry(index).expect("registered menu entry");
        assert_eq!(entry.label, label);
        assert_eq!(entry.action, MenuAction::Start(mode));
    }
}

#[test]
fn navigation_wraps_in_both_directions_and_handles_invalid_selection() {
    let last = MENU_ENTRIES.len() - 1;
    assert_eq!(next_selection(0), 1);
    assert_eq!(next_selection(last - 1), last);
    assert_eq!(next_selection(last), 0);
    assert_eq!(next_selection(usize::MAX), 0);
    assert_eq!(previous_selection(0), last);
    assert_eq!(previous_selection(1), 0);
    assert_eq!(previous_selection(last), last - 1);
    assert_eq!(previous_selection(usize::MAX), last);
}

#[test]
fn special_entries_preserve_screen_specific_setup() {
    let mut game = new_game();
    game.settings_selection = 7;
    assert!(activate(&mut game, 91));
    assert_eq!(game.state, GameState::Settings);
    assert_eq!(game.settings_selection, 7);

    assert!(activate(&mut game, 99));
    assert_eq!(game.state, GameState::Crafting);
    assert_eq!(game.settings_selection, 0);

    game.obstacles.insert(Point {
        x: 2,
        y: 2,
    });
    assert!(activate(&mut game, 98));
    assert_eq!(game.state, GameState::LevelEditor);
    assert_eq!(
        game.editor_cursor,
        Some(Point {
            x: 20,
            y: 20
        })
    );
    assert!(game.obstacles.is_empty());

    game.is_fishing = true;
    game.fishing_progress = 4;
    assert!(activate(&mut game, 108));
    assert_eq!(game.state, GameState::Fishing);
    assert!(!game.is_fishing);
    assert_eq!(game.fishing_progress, 0);

    assert!(activate(&mut game, 226));
    assert_eq!(game.state, GameState::Academy);

    assert!(activate(&mut game, 227));
    assert_eq!(game.state, GameState::SeedEntry);

    assert!(activate(&mut game, 228));
    assert_eq!(game.state, GameState::ReplayTheater);

    assert!(activate(&mut game, 229));
    assert_eq!(game.previous_state, Some(GameState::Menu));
    assert_eq!(game.state, GameState::ConfirmQuit);
    assert!(!activate(&mut game, MENU_ENTRIES.len()));
}
