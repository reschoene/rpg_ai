// src/data/tiles_tests.rs - Testes completos para desserialização de TileDef (extraídos e expandidos)

mod tests {
    use crate::data::tiles::{TileDef, load_tile_defs};
    
    // Create a temporary file for testing load_tile_defs function using std library only
    fn create_temp_json(content: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
        let temp_dir = std::env::temp_dir();
        let filename = format!("rpg_ai_tiles_test_{}.json", std::process::id());
        let path = temp_dir.join(filename);
        
        // Write to file and get the path (file will be cleaned up by OS on reboot or manually)
        std::fs::write(&path, content)?;
        Ok(path)
    }

    #[test]
    fn test_deserialize_valid_floor() {
        let json = r#"{"kind": "floor", "is_wall": false, "sprite_index": 0}"#;
        let def: TileDef = serde_json::from_str(json).expect("valid floor");
        
        assert_eq!(def.kind, "floor");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, Some(0));
    }

    #[test]
    fn test_deserialize_valid_wall() {
        let json = r#"{"kind": "wall", "is_wall": true, "sprite_index": 1}"#;
        let def: TileDef = serde_json::from_str(json).expect("valid wall");
        
        assert_eq!(def.kind, "wall");
        assert!(def.is_wall);
        assert_eq!(def.sprite_index, Some(1));
    }

    #[test]
    fn test_deserialize_optional_sprite_none() {
        // Test optional field with None value (missing sprite_index)
        let json = r#"{"kind": "floor", "is_wall": false}"#;
        let def: TileDef = serde_json::from_str(json).expect("valid floor without sprite");
        
        assert_eq!(def.kind, "floor");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, None); // Optional field is None when not provided
    }

    #[test]
    fn test_deserialize_empty_array() {
        let json = r#"[]"#;
        
        // Should deserialize to empty Vec<TileDef> (not error)
        let defs: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(defs.is_ok());
        let defs = defs.expect("empty array");
        assert_eq!(defs.len(), 0);
    }

    #[test]
    fn test_deserialize_invalid_object() {
        // Object instead of array should fail deserialization to Vec<TileDef>
        let json = r#"{"kind": "floor"}"#;
        
        let result: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_syntax_error() {
        // Syntactically broken JSON should fail deserialization
        let json = r#"{"kind": "floor", is_wall: true}"#; // missing quotes on key
        
        let result: Result<Vec<TileDef>, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_missing_kind() {
        // Missing required field 'kind' should fail deserialization
        let json = r#"{"is_wall": true, "sprite_index": 1}"#;
        
        let result: Result<TileDef, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_invalid_kind_value() {
        // Empty string for kind should be valid (serde doesn't validate content)
        let json = r#"{"kind": "", "is_wall": false, "sprite_index": 0}"#;
        
        let def: TileDef = serde_json::from_str(json).expect("valid with empty kind");
        assert_eq!(def.kind, ""); // Empty string is technically valid JSON
    }

    #[test]
    fn test_deserialize_large_sprite_index() {
        // Test optional field with large value (u8 max)
        let json = r#"{"kind": "floor", "is_wall": false, "sprite_index": 255}"#;
        
        let def: TileDef = serde_json::from_str(json).expect("valid with u8 max");
        assert_eq!(def.sprite_index, Some(255));
    }

    #[test]
    fn test_deserialize_zero_values() {
        // Test edge case with zero values for all fields
        let json = r#"{"kind": "", "is_wall": false, "sprite_index": 0}"#;
        
        let def: TileDef = serde_json::from_str(json).expect("valid zeros");
        assert_eq!(def.kind, "");
        assert!(!def.is_wall);
        assert_eq!(def.sprite_index, Some(0));
    }

    #[test]
    fn test_deserialize_is_wall_true_for_floor() {
        // Test unexpected is_wall value: floor tile with is_wall = true (should still deserialize)
        let json = r#"{"kind": "floor", "is_wall": true, "sprite_index": 0}"#;
        
        let def: TileDef = serde_json::from_str(json).expect("valid floor with unexpected is_wall");
        assert_eq!(def.kind, "floor");
        assert!(def.is_wall); // The value is stored as-is (no validation)
    }

    #[test]
    fn test_deserialize_is_wall_false_for_wall() {
        // Test unexpected is_wall value: wall tile with is_wall = false (should still deserialize)
        let json = r#"{"kind": "wall", "is_wall": false, "sprite_index": 1}"#;
        
        let def: TileDef = serde_json::from_str(json).expect("valid wall with unexpected is_wall");
        assert_eq!(def.kind, "wall");
        assert!(!def.is_wall); // The value is stored as-is (no validation)
    }

    #[test]
    fn test_to_tile_method() {
        // Test the to_tile method which converts TileDef to Tile struct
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
        // Test to_tile with optional sprite_index = None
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
        // Test load_tile_defs function with valid JSON file
        let json_content = r#"[{"kind": "floor", "is_wall": false}, {"kind": "wall", "is_wall": true, "sprite_index": 1}]"#;
        
        match create_temp_json(json_content) {
            Ok(temp_path) => {
                // Convert PathBuf to &str for function call (Path implements Display which gives path string)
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
        // Test load_tile_defs with non-existent file (should return error from fs::read_to_string)
        let nonexistent_path = "/nonexistent/path/to/tiles.json";
        
        match load_tile_defs(nonexistent_path) {
            Err(_) => {}, // Expected to fail gracefully
            Ok(_) => panic!("load_tile_defs should return error for missing file"),
        }
    }

}
