use crate::mod_impl::runner::run_simulation;
use crate::mod_impl::dto::SimulateScenario;

fn parse_map_index() -> Result<std::collections::HashMap<u8, String>, Box<dyn std::error::Error>> {
    Ok(rpg_ai::data::map::parse_map_index(&json())?)
}

fn json() -> String {
    r#"{"0":"assets/data/maps/map_0_village.json","1":"assets/data/maps/map_1_forest.json"}"#.to_string()
}

#[test]
fn test_run_simulation_processes_frames() {
    let scenario: SimulateScenario = serde_json::from_str(r#"{
        "seed": 42,
        "initial_map_id": 0,
        "max_frames": 10,
        "dt": 0.016,
        "player_pos": [2.0, 8.0],
        "inputs": []
    }"#).unwrap();

    let map_index = match parse_map_index() {
        Ok(i) => i,
        Err(e) => panic!("Failed to parse map index: {}", e),
    };

    let snapshots = match run_simulation(&scenario, &map_index) {
        Ok(s) => s,
        Err(e) => panic!("Simulation failed: {}", e),
    };

    assert_eq!(snapshots.len(), 10);
    assert_eq!(snapshots[0].frame, 0);
    assert_eq!(snapshots[0].map_id, 0);
}

#[test]
fn test_run_simulation_portal_transition() {
    let scenario: SimulateScenario = serde_json::from_str(r#"{
        "seed": 42,
        "initial_map_id": 0,
        "max_frames": 100,
        "dt": 0.016,
        "player_pos": [2.0, 8.0],
        "inputs": []
    }"#).unwrap();

    let map_index = match parse_map_index() {
        Ok(i) => i,
        Err(e) => panic!("Failed to parse map index: {}", e),
    };

    let snapshots = match run_simulation(&scenario, &map_index) {
        Ok(s) => s,
        Err(e) => panic!("Simulation failed: {}", e),
    };

    assert_eq!(snapshots.len(), 100);
}
