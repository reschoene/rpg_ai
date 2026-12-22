#[cfg(test)]
mod tests {
    use crate::data::map::map_portals::{parse_map_index, parse_map_with_portals};

    #[test]
    fn test_parse_map_with_portals_valid() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_ok());
        let map = result.unwrap();
        assert_eq!(map.width, 3);
        assert_eq!(map.height, 2);
        assert_eq!(map.spawn.x, 1);
        assert_eq!(map.spawn.y, 0);
        assert_eq!(map.grid.len(), 6);
        assert_eq!(map.portals.len(), 1);
    }

    #[test]
    fn test_parse_map_with_portals_missing_width() {
        let json = r#"{"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_width_not_number() {
        let json = r#"{"width":"abc","height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_zero_width() {
        let json = r#"{"width":0,"height":2,"spawn":{"x":0,"y":0},"grid":[]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_missing_spawn() {
        let json = r#"{"width":3,"height":2,"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_not_object() {
        let json = r#"{"width":3,"height":2,"spawn":"abc","grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_missing_x() {
        let json = r#"{"width":3,"height":2,"spawn":{"y":0},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_missing_y() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_x_not_number() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":"abc","y":0},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_y_not_number() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":"abc"},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_invalid_grid_count() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_invalid_tile_id() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[9,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_outside_bounds() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":3,"y":0},"grid":[0,0,0,0,0,0]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_spawn_on_blocked_tile() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[2,2,2,2,2,2]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_missing_x() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"y":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_missing_y() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_missing_target_map_id() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_missing_target_x() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_missing_target_y() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_negative_x() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":-1,"y":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_negative_y() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":-1,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_outside_bounds() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":3,"y":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_negative_target_x() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":-1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_negative_target_y() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[0,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":1,"target_y":-1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_with_portals_portal_on_non_walkable_tile() {
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[2,0,0,0,0,0],"portals":[{"x":0,"y":0,"target_map_id":1,"target_x":1,"target_y":1}]}"#;
        let result = parse_map_with_portals(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_index_valid() {
        let json = r#"{"0":"map0.json","1":"map1.json"}"#;
        let result = parse_map_index(json);

        assert!(result.is_ok());
        let index = result.unwrap();
        assert_eq!(index.len(), 2);
        assert_eq!(index.get(&0), Some(&"map0.json".to_string()));
        assert_eq!(index.get(&1), Some(&"map1.json".to_string()));
    }

    #[test]
    fn test_parse_map_index_missing_field() {
        let json = r#"{"0":"map0.json"}"#;
        let result = parse_map_index(json);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_parse_map_index_not_object() {
        let json = r#"[1,2,3]"#;
        let result = parse_map_index(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_index_invalid_key() {
        let json = r#"{"abc":"map.json"}"#;
        let result = parse_map_index(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_index_value_not_string() {
        let json = r#"{"0":123}"#;
        let result = parse_map_index(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_index_empty_path() {
        let json = r#"{"0":""}"#;
        let result = parse_map_index(json);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_map_index_whitespace_path() {
        let json = r#"{"0":"   }"#;
        let result = parse_map_index(json);

        assert!(result.is_err());
    }

}
