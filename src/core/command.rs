/// Comandos atômicos de movimento para o jogador no grid 2D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    MoveNorth,
    MoveSouth,
    MoveWest,
    MoveEast,
}

impl Command {
    /// Converte string de entrada em Command.
    pub fn from_string(s: &str) -> Result<Self, String> {
        match s {
            "north" | "n" | "up" => Ok(Command::MoveNorth),
            "south" | "s" | "down" => Ok(Command::MoveSouth),
            "west" | "w" | "left" => Ok(Command::MoveWest),
            "east" | "e" | "right" => Ok(Command::MoveEast),
            _ => Err(format!("Unknown command: {}", s)),
        }
    }
}

#[cfg(test)]
mod command_tests;

