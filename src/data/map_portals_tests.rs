#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::data::map::map_portals::parse_map_with_portals;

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
        let json = r#"{"width":3,"height":2,"spawn":{"x":1,"y":0},"grid":[64,0,0,0,0,0]}"#;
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
}
