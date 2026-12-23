use crate::mod_impl::runner::run_simulation;
use crate::mod_impl::dto::SimulateScenario;
use crate::mod_impl::tracker::MapTransitionTracker;
use std::collections::HashMap;

fn parse_map_index() -> Result<HashMap<u8, String>, Box<dyn std::error::Error>> {
    let json = std::fs::read_to_string("assets/data/maps.json")?;
    Ok(rpg_ai::data::map::parse_map_index(&json)?)
}

#[test]
fn determinism_same_seed_produces_identical_snapshots() {
    let scenario: SimulateScenario =
        match serde_json::from_str(
            r#"{
                "seed": 12345,
                "initial_map_id": 0,
                "max_frames": 10,
                "dt": 0.016,
                "player_pos": null,
                "inputs": [{"start_frame": 0, "end_frame": 10, "commands": ["up"]}]
            }"#,
        ) {
            Ok(v) => v,
            Err(e) => panic!("parsing scenario: {}", e),
        };

    let map_index = match parse_map_index() {
        Ok(v) => v,
        Err(e) => panic!("parsing maps.json: {}", e),
    };

    let snapshots1 = match run_simulation(&scenario, &map_index) {
        Ok(v) => v,
        Err(e) => panic!("simulation 1 returned error: {}", e),
    };
    let snapshots2 = match run_simulation(&scenario, &map_index) {
        Ok(v) => v,
        Err(e) => panic!("simulation 2 returned error: {}", e),
    };

    assert_eq!(snapshots1.len(), snapshots2.len());
    for (s1, s2) in snapshots1.iter().zip(snapshots2.iter()) {
        assert_eq!(s1.frame, s2.frame);
        assert_eq!(s1.elapsed_time, s2.elapsed_time);
        assert_eq!(s1.map_id, s2.map_id);
        assert_eq!(s1.player_pos, s2.player_pos);
        assert_eq!(s1.player_dir, s2.player_dir);
        assert_eq!(s1.portal_blocking, s2.portal_blocking);
        assert_eq!(s1.events, s2.events);
        assert_eq!(s1.violations, s2.violations);
    }
}

#[test]
fn player_out_of_bounds_triggers_invariant_violation() {
    let scenario: SimulateScenario =
        match serde_json::from_str(
            r#"{
                "seed": 1,
                "initial_map_id": 0,
                "max_frames": 5,
                "dt": 0.016,
                "player_pos": [500.0, 500.0],
                "inputs": []
            }"#,
        ) {
            Ok(v) => v,
            Err(e) => panic!("parsing scenario: {}", e),
        };

    let map_index = match parse_map_index() {
        Ok(v) => v,
        Err(e) => panic!("parsing maps.json: {}", e),
    };

    let snapshots = match run_simulation(&scenario, &map_index) {
        Ok(v) => v,
        Err(e) => panic!("simulation returned error: {}", e),
    };

    assert_eq!(snapshots.len(), 5);
    let violations = &snapshots[0].violations;
    assert!(!violations.is_empty(), "violations should not be empty");
    let empty = String::new();
    let first_violation = violations.first().unwrap_or(&empty);
    assert!(first_violation.contains("PlayerInBounds"));
}

#[test]
fn bounce_loop_detected_in_5_frame_window() {
    let mut tracker = MapTransitionTracker::new(5);
    assert_eq!(tracker.record_and_check(0), None);
    assert_eq!(tracker.record_and_check(1), Some("MapBounceLoopDetected: 2 map transitions in 5 frames".to_string()));
}

#[test]
fn single_transition_no_violation() {
    let mut tracker = MapTransitionTracker::new(5);
    assert_eq!(tracker.record_and_check(0), None);
}

#[test]
fn two_transitions_within_window_violation() {
    let mut tracker = MapTransitionTracker::new(5);
    assert_eq!(tracker.record_and_check(0), None);
    assert_eq!(
        tracker.record_and_check(1),
        Some("MapBounceLoopDetected: 2 map transitions in 5 frames".to_string())
    );
}

#[test]
fn three_transitions_violation_each_frame() {
    let mut tracker = MapTransitionTracker::new(5);
    assert_eq!(tracker.record_and_check(0), None);
    assert_eq!(
        tracker.record_and_check(1),
        Some("MapBounceLoopDetected: 2 map transitions in 5 frames".to_string())
    );
    assert_eq!(
        tracker.record_and_check(2),
        Some("MapBounceLoopDetected: 3 map transitions in 5 frames".to_string())
    );
}

#[test]
fn window_sliding_expires_old_transition() {
    let mut tracker = MapTransitionTracker::new(5);
    assert_eq!(tracker.record_and_check(0), None);
    assert_eq!(tracker.record_and_check(1), Some("MapBounceLoopDetected: 2 map transitions in 5 frames".to_string()));
    assert_eq!(tracker.record_and_check(2), Some("MapBounceLoopDetected: 3 map transitions in 5 frames".to_string()));
    assert_eq!(tracker.record_and_check(3), Some("MapBounceLoopDetected: 4 map transitions in 5 frames".to_string()));
    assert_eq!(tracker.record_and_check(4), Some("MapBounceLoopDetected: 5 map transitions in 5 frames".to_string()));
    // Frame 5: deque=[0,1,2,3,4,5], remove 0 -> [1,2,3,4,5], len=5, Some(5)
    assert_eq!(tracker.record_and_check(5), Some("MapBounceLoopDetected: 5 map transitions in 5 frames".to_string()));
    // Frame 6: deque=[1,2,3,4,5,6], remove 1 -> [2,3,4,5,6], len=5, Some(5)
    assert_eq!(tracker.record_and_check(6), Some("MapBounceLoopDetected: 5 map transitions in 5 frames".to_string()));
    // Frame 7: deque=[2,3,4,5,6,7], remove 2 -> [3,4,5,6,7], len=5, Some(5)
    assert_eq!(tracker.record_and_check(7), Some("MapBounceLoopDetected: 5 map transitions in 5 frames".to_string()));
    // Frame 8: deque=[3,4,5,6,7,8], remove 3 -> [4,5,6,7,8], len=5, Some(5)
    assert_eq!(tracker.record_and_check(8), Some("MapBounceLoopDetected: 5 map transitions in 5 frames".to_string()));
}
