use super::map::parse_map;

#[test]
fn valid_2x2() {
    let json = r#"{"width":2,"height":2,"spawn":{"x":0,"y":1},"grid":[0,0,0,0]}"#;
    assert!(parse_map(json).is_ok());
}

#[test]
fn valid_30x17() {
    let grid: Vec<u8> = vec![0u8; 510];
    let json_str = serde_json::to_string(&serde_json::json!({ "width": 30, "height": 17, "spawn": {"x": 5, "y": 3}, "grid": grid })).unwrap();
    assert!(parse_map(&json_str).is_ok());
}

#[test]
fn valid_5x3() {
    let grid: Vec<u8> = vec![0u8; 15];
    let json_str = serde_json::to_string(&serde_json::json!({ "width": 5, "height": 3, "spawn": {"x": 2, "y": 1}, "grid": grid })).unwrap();
    assert!(parse_map(&json_str).is_ok());
}

#[test]
fn invalid_json() {
    let json = r#"{"width":"2","height":2,"spawn":{"x":0,"y":1},"grid":[0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn deserialize_json_error() {
    let json = r#"not valid json"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn zero_dimensions() {
    let json = r#"{"width":0,"height":5,"spawn":{"x":0,"y":2},"grid":[]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn wrong_grid_count() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn unknown_tile_id() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,2,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_out_of_bounds() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":10,"y":-2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_on_wall() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":2},"grid":[1,1,1,1,1,1,1,1,1]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_missing_x_field() {
    let json = r#"{"width":5,"height":3,"spawn":{"y":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_missing_y_field() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_x_not_number() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":"two","y":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_y_not_number() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":2,"y":"two"},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_not_object() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn height_not_number() {
    let json = r#"{"width":5,"height":"three","spawn":{"x":2,"y":1},"grid":[0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn grid_not_array() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":2,"y":1},"grid":"not an array"}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn height_zero() {
    let json = r#"{"width":5,"height":0,"spawn":{"x":2,"y":1},"grid":[]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_not_object_error() {
    let json = r#"{"width":5,"height":3,"spawn":"not an object","grid":[0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_x_missing_field() {
    let json = r#"{"width":5,"height":3,"spawn":{"y":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_y_missing_field() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":2},"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn missing_width_field() {
    let json = r#"{"height":5,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn missing_height_field() {
    let json = r#"{"width":5,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn missing_spawn_field() {
    let json = r#"{"width":5,"height":3,"grid":[0,0,0,0,0,0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn missing_grid_field() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":1}}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn tile_not_number_in_grid() {
    let json = r#"{"width":2,"height":2,"spawn":{"x":0,"y":1},"grid":[0,"a",0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_at_exact_width_boundary() {
    let json = r#"{"width":2,"height":2,"spawn":{"x":2,"y":1},"grid":[0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}

#[test]
fn spawn_at_exact_height_boundary() {
    let json = r#"{"width":2,"height":2,"spawn":{"x":1,"y":2},"grid":[0,0,0,0]}"#;
    assert!(parse_map(json).is_err());
}
