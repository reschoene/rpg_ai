//! Headless simulation binary for deterministic replay and bug reproduction.
//!
//! Usage:
//!   cargo run --features dev-tools --bin simulate -- <scenario.json>
//!
//! Emits one JSON line per frame to stdout.

mod mod_impl;
pub use mod_impl::dto::{FrameSnapshot, InputBatch, SimulateScenario};
pub use mod_impl::runner::run_simulation;
pub use mod_impl::tracker::MapTransitionTracker;

#[cfg(test)]
#[path = "simulate/runner_tests.rs"]
mod runner_tests;

use rpg_ai::bin_simulate_common::parse_map_index;
use std::collections::HashMap;

fn main() {
    if let Err(e) = cli() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn cli() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        return Err("Usage: simulate <scenario.json>".to_string());
    }
    let scenario_path = &args[1];
    let scenario_json = std::fs::read_to_string(scenario_path)
        .map_err(|e| format!("Failed to read scenario {}: {}", scenario_path, e))?;
    let scenario: SimulateScenario =
        serde_json::from_str(&scenario_json)
            .map_err(|e| format!("Failed to parse scenario: {}", e))?;

    let map_index_json = std::fs::read_to_string("assets/data/maps.json")
        .map_err(|e| format!("Failed to read maps.json: {}", e))?;
    let map_index: HashMap<u8, String> =
        parse_map_index(&map_index_json)
            .map_err(|e| format!("Failed to parse maps.json: {}", e))?;

    let snapshots = run_simulation(&scenario, &map_index)
        .map_err(|e| format!("Simulation error: {}", e))?;

    for snapshot in snapshots {
        println!("{}", serde_json::to_string(&snapshot).map_err(|e| e.to_string())?);
    }

    Ok(())
}
