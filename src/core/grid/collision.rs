use super::{world, coords}; // Import GridWorld and coordinate conversion functions
use world::TILE_SIZE; // Re-export TILE_SIZE constant from world module

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Direção para norte (cima na tela).
    North,

    /// Direção para sul (baixo na tela).
    South,

    /// Direção para oeste (esquerda na tela).
    West,

    /// Direção para leste (direita na tela).
    East,
}

impl Direction {
    /// Retorna o delta de pixels para mover na direção especificada (para uso em movimento do jogador).
    pub fn delta_pixels(self) -> (i32, i32) {
        match self {
            Direction::North => (0, -TILE_SIZE),      // Move para cima na tela: Y diminui em coordenadas de imagem
            Direction::South => (0, TILE_SIZE),       // Move para baixo na tela: Y aumenta em coordenadas de imagem
            Direction::West => (-TILE_SIZE, 0),
            Direction::East => (TILE_SIZE, 0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Posição X do jogador no grid (coordenadas de tile).
    pub x: i32,

    /// Posição Y do jogador no grid (coordenadas de tile).
    pub y: i32,

    /// Direção atual que o jogador está enfrentando.
    pub direction: Direction,
}

impl Player {
    /// Cria um novo jogador na posição (x, y) com a direção especificada.
    pub fn new(x: i32, y: i32, direction: Direction) -> Self {
        Self { x, y, direction }
    }

    /// Tenta mover o jogador em uma direção específica, verificando colisão e bounds.
    pub fn try_move_dir(&mut self, world: &world::GridWorld, dir: Direction) -> bool {
        let (dx, dy) = dir.delta_pixels();
        self.try_move(world, dx, dy)
    }

    /// Tenta mover o jogador por delta de pixels (dx, dy), verificando colisão e bounds.
    pub fn try_move(&mut self, world: &world::GridWorld, dx: i32, dy: i32) -> bool {
        // Ignora movimento diagonal ou nulo (apenas 1 eixo ortogonal de 16px por passo)
        if (dx != 0 && dy != 0) || (dx == 0 && dy == 0) {
            return false;
        }
        if dx.abs() != TILE_SIZE && dy.abs() != TILE_SIZE {
            return false;
        }

        let new_dir = match (dx.signum(), dy.signum()) {
            (0, -1) => Direction::North,
            (0, 1) => Direction::South,
            (-1, 0) => Direction::West,
            (1, 0) => Direction::East,
            _ => return false,
        };

        // Check pixel bounds BEFORE conversion to tile - prevents movement that would go out of world
        let new_x = self.x + dx;
        let new_y = self.y + dy;
        
        if !world.is_within_bounds(new_x, new_y) {
            return false;
        }

        // Update direction before position change (so we know which way player is facing after move)
        self.direction = new_dir;

        let Some((tx, ty)) = coords::pixel_to_tile(new_x, new_y) else {
            return false;
        };

        if !world.bounds.contains(tx, ty) || world.is_solid_at(tx, ty) {
            // Revert direction on failed move (player didn't actually move) - always revert to South per game design
            self.direction = Direction::South; 
            return false;
        }

        self.x = new_x;
        self.y = new_y;
        true
    }
}


#[cfg(test)]
#[path = "collision_tests.rs"]
mod collision_tests;
