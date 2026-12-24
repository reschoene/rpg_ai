use super::dto::{FrameSnapshot, InputBatch, SimulateScenario};
use rpg_ai::bin_simulate_common::{
    Command, Direction, GameEvent, SeededRng, WorldState, parse_map_with_portals,
};
use std::collections::HashMap;

pub fn run_simulation(
    scenario: &SimulateScenario,
    map_index: &HashMap<u8, String>,
) -> Result<Vec<FrameSnapshot>, String> {
    let map_0_path = map_index.get(&0).ok_or("Map 0 not found")?;
    let map_0_json = std::fs::read_to_string(map_0_path)
        .map_err(|e| format!("Failed to read initial map: {}", e))?;

    let mut world = WorldState::with_map(&map_0_json)?;
    let rng = SeededRng::from_seed(scenario.seed);
    world.rng = rng;

    if let Some(pos) = scenario.player_pos {
        world.player.x = pos[0] as i32;
        world.player.y = pos[1] as i32;
    }

    let mut snapshots = Vec::new();
    let mut tracker = super::tracker::MapTransitionTracker::new(5);

    for frame in 0..scenario.max_frames {
        let elapsed_time = world.elapsed_time;

        let commands = parse_commands(&scenario.inputs, frame)?;
        let tick_events = world.tick(scenario.dt, &commands);

        let events: Vec<String> = tick_events
            .iter()
            .map(|e| match e {
                GameEvent::PlayerMoved { x: _, y: _ } => "PlayerMoved".to_string(),
                GameEvent::MovementBlocked => "MovementBlocked".to_string(),
                GameEvent::PortalTriggered { .. } => "PortalTriggered".to_string(),
            })
            .collect();

        let mut violations: Vec<String> = Vec::new();

        let portal_blocking = world.portals.is_blocking_movement();
        let player_dir = match world.player.direction {
            Direction::North => "up".to_string(),
            Direction::South => "down".to_string(),
            Direction::West => "left".to_string(),
            Direction::East => "right".to_string(),
        };

        for event in &tick_events {
            if let GameEvent::PortalTriggered { target_map_id, target_x: _, target_y: _ } = event {
                if let Some(path) = map_index.get(target_map_id) {
                    let target_json = std::fs::read_to_string(path)
                        .map_err(|e| format!("Failed to read target map: {}", e))?;
                    match parse_map_with_portals(&target_json) {
                        Ok(map_data) => {
                            world.apply_map_transition(map_data);
                        }
                        Err(e) => {
                            world.set_error_popup(e);
                        }
                    }
                } else {
                    world.set_error_popup(format!("Map {} not found", target_map_id));
                }
                let bounce_violation = tracker.record_and_check(frame);
                if let Some(bounce_msg) = bounce_violation {
                    violations.push(bounce_msg);
                }
            }
        }

        for violation in world.check_invariants() {
            violations.push(format!("{:?}: {}", violation.kind, violation.detail));
        }

        let map_id = if let Some(pending) = world.portals.pending {
            pending.target_map_id
        } else {
            0
        };

        snapshots.push(FrameSnapshot {
            frame,
            elapsed_time,
            map_id,
            player_pos: [world.player.x as f32, world.player.y as f32],
            player_dir,
            portal_blocking,
            events,
            violations,
        });
    }

    Ok(snapshots)
}

fn parse_commands(
    inputs: &[InputBatch],
    current_frame: u32,
) -> Result<Vec<Command>, String> {
    let mut commands = Vec::new();
    for batch in inputs {
        if current_frame >= batch.start_frame && current_frame <= batch.end_frame {
            for cmd_str in &batch.commands {
                commands.push(Command::from_string(cmd_str)?);
            }
        }
    }
    Ok(commands)
}

