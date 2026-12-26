use super::Command;

#[test]
fn test_from_string_north() {
    assert_eq!(Command::from_string("north"), Ok(Command::MoveNorth));
    assert_eq!(Command::from_string("n"), Ok(Command::MoveNorth));
    assert_eq!(Command::from_string("up"), Ok(Command::MoveNorth));
}

#[test]
fn test_from_string_south() {
    assert_eq!(Command::from_string("south"), Ok(Command::MoveSouth));
    assert_eq!(Command::from_string("s"), Ok(Command::MoveSouth));
    assert_eq!(Command::from_string("down"), Ok(Command::MoveSouth));
}

#[test]
fn test_from_string_west() {
    assert_eq!(Command::from_string("west"), Ok(Command::MoveWest));
    assert_eq!(Command::from_string("w"), Ok(Command::MoveWest));
    assert_eq!(Command::from_string("left"), Ok(Command::MoveWest));
}

#[test]
fn test_from_string_east() {
    assert_eq!(Command::from_string("east"), Ok(Command::MoveEast));
    assert_eq!(Command::from_string("e"), Ok(Command::MoveEast));
    assert_eq!(Command::from_string("right"), Ok(Command::MoveEast));
}

#[test]
fn test_from_string_unknown() {
    assert!(Command::from_string("invalid").is_err());
    assert!(Command::from_string("").is_err());
}
