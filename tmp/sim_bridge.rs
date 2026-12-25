use serde::Deserialize;
use rpg_v0::core::grid::collision::{Direction, Player};
use rpg_v0::core::grid::coords::TILE_SIZE;
use rpg_v0::core::grid::tile_grid::TileGrid;
use rpg_v0::core::world::WorldState;

#[derive(Debug, Deserialize)]
struct Input {
    frame: u32,
    command: String,
}

#[derive(Debug, Deserialize)]
struct Scenario {
    seed: u64,
    width: u32,
    height: u32,
    grid: Vec<u8>,
    spawn: { x: u32, y: u32 },
    portals: Vec<{ x: u32, y: u32, target_map_id: u8, target_x: i32, target_y: i32 }>,
    max_frames: u32,
    dt: f32,
    inputs: Vec<Input>,
}

fn parse_command(cmd: &str) -> Option<rpg_v0::core::command::Command> {
    match cmd {
        "MoveNorth" => Some(rpg_v0::core::command::Command::MoveNorth),
        "MoveSouth" => Some(rpg_v0::core::command::Command::MoveSouth),
        "MoveWest" => Some(rpg_v0::core::command::Command::MoveWest),
        "MoveEast" => Some(rpg_v0::core::command::Command::MoveEast),
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scenario_path = if args.len() > 1 { &args[1] } else { "tmp/repro_bridge.json" };

    let raw = std::fs::read_to_string(scenario_path).expect("Failed to read scenario file");
    let scenario: Scenario = serde_json::from_str(&raw).expect("Failed to parse scenario");

    let tile_defs: Vec<rpg_v0::data::tiles::TileDef> = vec![
        rpg_v0::data::tiles::TileDef { kind: "floor".into(), is_wall: false, sprite_index: Some(0) },
        rpg_v0::data::tiles::TileDef { kind: "wall".into(), is_wall: true, sprite_index: Some(1) },
    ];

    let mut world = WorldState::with_map(&raw).unwrap();

    println!("=== Bridge Movement Simulation ===");
    println!("Spawn: {} {} -> pixels ({}, {})", scenario.spawn.x, scenario.spawn.y,
             scenario.spawn.x * TILE_SIZE, scenario.spawn.y * TILE_SIZE);
    println!("Portals: {:?}", scenario.portals);

    let mut frame = 0u32;
    for input in &scenario.inputs {
        let command = parse_command(&input.command);
        if command.is_none() {
            println!("Frame {}: unknown command '{}'", input.frame, input.command);
            continue;
        }
        let cmds = command.unwrap();

        let events = world.tick(scenario.dt, &[cmds]);
        println!("Frame {}: Player at ({}, {}), events: {:?}", input.frame,
                 world.player.x / TILE_SIZE, world.player.y / TILE_SIZE, events);

        frame += 1;
        if frame >= scenario.max_frames {
            break;
        }
    }

    println!("\n=== Final State ===");
    println!("Player at ({}, {})", world.player.x / TILE_SIZE, world.player.y / TILE_SIZE);

    let violations = world.check_invariants();
    if !violations.is_empty() {
        println!("Invariant violations: {:?}", violations);
    } else {
        println!("All invariants OK");
    }
}
