#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::data::map::map_portals::parse_map_index;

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
