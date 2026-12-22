#[cfg(test)]
mod tests {
    use crate::data::tiles::{TileDef, load_tile_defs};
    use std::sync::atomic::{AtomicU32, Ordering};

    static TEST_COUNTER: AtomicU32 = AtomicU32::new(0);

    fn create_temp_json(content: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
        let temp_dir = std::env::temp_dir();
        let counter = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let filename = format!("rpg_ai_tiles_test_{}_{}.json", std::process::id(), counter);
        let path = temp_dir.join(filename);

        std::fs::write(&path, content)?;
        Ok(path)
    }

    #[test]
    fn test_deserialize_valid_floor() {
        let json = r#"{"kind": "floor", "is_wall": false, "sprite_index": 0}"#;
        let def: TileDef = serde_json::from_str(json).unwrap();

        assert_eq!(def.kind, "floor");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, Some(0));
    }

    #[test]
    fn test_deserialize_valid_wall() {
        let json = r#"{"kind": "wall", "is_wall": true, "sprite_index": 1}"#;
        let def: TileDef = serde_json::from_str(json).unwrap();

        assert_eq!(def.kind, "wall");
        assert!(def.is_wall);
        assert_eq!(def.sprite_index, Some(1));
    }

    #[test]
    fn test_deserialize_optional_sprite_none() {
        let json = r#"{"kind": "floor", "is_wall": false}"#;
        let def: TileDef = serde_json::from_str(json).unwrap();

        assert_eq!(def.kind, "floor");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, None);
    }

    #[test]
    fn test_deserialize_empty_array() {
        let json = r#"[]"#;

        let defs: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(defs.is_ok());
        let defs = defs.unwrap();
        assert_eq!(defs.len(), 0);
    }

    #[test]
    fn test_deserialize_invalid_object() {
        let json = r#"{"kind": "floor"}"#;

        let result: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_syntax_error() {
        let json = r#"{"kind": "floor", is_wall: true}"#;

        let result: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_missing_kind() {
        let json = r#"{"is_wall": true, "sprite_index": 1}"#;

        let result: Result<TileDef, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_invalid_kind_value() {
        let json = r#"{"kind": "", "is_wall": false, "sprite_index": 0}"#;

        let def: TileDef = serde_json::from_str(json).unwrap();
        assert_eq!(def.kind, "");
    }

    #[test]
    fn test_deserialize_large_sprite_index() {
        let json = r#"{"kind": "floor", "is_wall": false, "sprite_index": 255}"#;

        let def: TileDef = serde_json::from_str(json).unwrap();
        assert_eq!(def.sprite_index, Some(255));
    }

    #[test]
    fn test_deserialize_zero_values() {
        let json = r#"{"kind": "", "is_wall": false, "sprite_index": 0}"#;

        let def: TileDef = serde_json::from_str(json).unwrap();
        assert_eq!(def.kind, "");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, Some(0));
    }

    #[test]
    fn test_deserialize_is_wall_true_for_floor() {
        let json = r#"{"kind": "floor", "is_wall": true, "sprite_index": 0}"#;

        let def: TileDef = serde_json::from_str(json).unwrap();
        assert_eq!(def.kind, "floor");
        assert!(def.is_wall);
    }

    #[test]
    fn test_deserialize_is_wall_false_for_wall() {
        let json = r#"{"kind": "wall", "is_wall": false, "sprite_index": 1}"#;

        let def: TileDef = serde_json::from_str(json).unwrap();
        assert_eq!(def.kind, "wall");
        assert!(!def.is_wall);
    }

    #[test]
    fn test_to_tile_method() {
        let def = TileDef {
            kind: "floor".to_string(),
            is_wall: false,
            sprite_index: Some(5),
        };

        let tile = def.to_tile(42);

        assert_eq!(tile.id, 42);
        assert!(!tile.is_wall);
        assert_eq!(tile.sprite_index, Some(5));
    }

    #[test]
    fn test_to_tile_method_with_none_sprite() {
        let def = TileDef {
            kind: "wall".to_string(),
            is_wall: true,
            sprite_index: None,
        };

        let tile = def.to_tile(100);

        assert_eq!(tile.id, 100);
        assert!(tile.is_wall);
        assert_eq!(tile.sprite_index, None);
    }

    #[test]
    fn test_load_tile_defs_from_file() {
        let json_content = r#"[{"kind": "floor", "is_wall": false}, {"kind": "wall", "is_wall": true, "sprite_index": 1}]"#;

        match create_temp_json(json_content) {
            Ok(temp_path) => {
                let result = load_tile_defs(&temp_path.to_string_lossy());

                assert!(result.is_ok(), "load_tile_defs should succeed: {:?}", result.err());
                match result {
                    Ok(defs) => {
                        assert_eq!(defs.len(), 2);
                        assert!(!defs[0].is_wall);
                        assert!(defs[1].is_wall);
                    }
                    Err(e) => panic!("load_tile_defs should succeed: {:?}", e),
                }
            },
            Err(e) => panic!("Failed to create temp file: {}", e),
        }
    }

    #[test]
    fn test_load_tile_defs_file_not_found() {
        let nonexistent_path = "/nonexistent/path/to/tiles.json";

        match load_tile_defs(nonexistent_path) {
            Err(_) => {},
            Ok(_) => panic!("load_tile_defs should return error for missing file"),
        }
    }

    #[test]
    fn test_load_tile_defs_invalid_json() {
        let invalid_json = r#"[{"kind": "floor"}"#;

        match create_temp_json(invalid_json) {
            Ok(temp_path) => {
                let result = load_tile_defs(&temp_path.to_string_lossy());
                assert!(result.is_err());
            },
            Err(e) => panic!("Failed to create temp file: {}", e),
        }
    }

}
