use super::map::parse_map;
use super::map_portals::{parse_map_index, parse_map_with_portals};

#[test]
fn valid_portal_2x2() {
    let json = r#"{"name":"test","width":2,"height":2,"spawn":{"x":0,"y":1},"grid":[0,0,0,0],"portals":[{"x":1,"y":1,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_ok());
    let map = result.unwrap();
    assert_eq!(map.portals.len(), 1);
    assert_eq!(map.portals[0].x, 1);
    assert_eq!(map.portals[0].y, 1);
    assert_eq!(map.portals[0].target_map_id, 1);
    assert_eq!(map.portals[0].target_x, 0);
    assert_eq!(map.portals[0].target_y, 0);
}

#[test]
fn valid_map_index() {
    let json = r#"{"0":"maps/0.json","1":"maps/1.json"}"#;
    let result = parse_map_index(json);
    assert!(result.is_ok());
    let index = result.unwrap();
    assert_eq!(index.len(), 2);
    assert_eq!(index.get(&0), Some(&"maps/0.json".to_string()));
    assert_eq!(index.get(&1), Some(&"maps/1.json".to_string()));
}

#[test]
fn map_index_invalid_key() {
    let json = r#"{"abc":"maps/abc.json"}"#;
    assert!(parse_map_index(json).is_err());
}

#[test]
fn map_index_empty_path() {
    let json = r#"{"0":""}"#;
    assert!(parse_map_index(json).is_err());
}

#[test]
fn map_index_out_of_range_u8() {
    let json = r#"{"256":"maps/256.json"}"#;
    assert!(parse_map_index(json).is_err());
}

#[test]
fn map_index_invalid_json() {
    assert!(parse_map_index("not json").is_err());
}

#[test]
fn portal_out_of_bounds_x() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":10,"y":1,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("outside map bounds"));
}

#[test]
fn portal_out_of_bounds_y() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":1,"y":10,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("outside map bounds"));
}

#[test]
fn portal_on_wall() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[2,2,2,2,2,2,2,2,2,2,2,2,2,2,2],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("blocked tile"));
}

#[test]
fn portal_on_wall_at_spawn() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[2,2,2,2,2,2,2,2,2,2,2,2,2,2,2],"portals":[{"x":1,"y":1,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("blocked tile"));
}

#[test]
fn portal_invalid_target_x() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":1,"y":1,"target_map_id":1,"target_x":-5,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("invalid target coordinates"));
}

#[test]
fn portal_invalid_target_y() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":1,"y":1,"target_map_id":1,"target_x":0,"target_y":-5}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("invalid target coordinates"));
}

#[test]
fn portal_multiple_valid() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0},{"x":4,"y":2,"target_map_id":2,"target_x":1,"target_y":1}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_ok());
    let map = result.unwrap();
    assert_eq!(map.portals.len(), 2);
}

#[test]
fn portal_missing_name() {
    let json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("name"));
}

#[test]
fn portal_missing_portals_field() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("portals"));
}

#[test]
fn portal_missing_target_map_id() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
}

#[test]
fn portal_missing_target_x() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
}

#[test]
fn portal_missing_target_y() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
}

#[test]
fn portal_zero_width() {
    let json = r#"{"name":"test","width":0,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("Width must be greater"));
}

#[test]
fn portal_zero_height() {
    let json = r#"{"name":"test","width":5,"height":0,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("Height must be greater"));
}

#[test]
fn portal_grid_count_mismatch() {
    let json = r#"{"name":"test","width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":0,"target_y":0}]}"#;
    let result = parse_map_with_portals(json);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("Grid count"));
}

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

#[test]
fn valid_5x3() {
    let grid: Vec<u8> = vec![0u8; 15];
    let json_str = serde_json::to_string(&serde_json::json!({ "width": 5, "height": 3, "spawn": {"x": 2, "y": 1}, "grid": grid })).unwrap();
    assert!(parse_map(&json_str).is_ok());
}
