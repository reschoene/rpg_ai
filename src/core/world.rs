use crate::core::{command::Command, event::GameEvent, grid::collision::Player};
use super::rng::SeededRng;
use crate::core::grid::world as grid_world; // Import GridWorld and pixel_to_tile


#[derive(Debug)]
pub struct WorldState {
    pub grid: grid_world::GridWorld,
    pub player: Player,
    pub rng: SeededRng,
    pub elapsed_time: f32,
}

impl Default for WorldState {
    fn default() -> Self {
        Self::new()
    }
}

/// Cria novo estado do jogo com mundo vazio e jogador no centro.
impl WorldState {
    /// Inicializa o mundo com player no tile central mais próximo possível (X=144, Y=80).
    pub fn new() -> Self {
        let world = grid_world::GridWorld::new();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::default(),
            elapsed_time: 0.0,
        }
    }

    /// Cria novo estado com seed fixo para testes determinísticos.
    pub fn with_seed(seed: u64) -> Self {
        let world = grid_world::GridWorld::new();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::from_seed(seed),
            elapsed_time: 0.0,
        }
    }
}

/// Processa comandos de movimento por frame e atualiza posição do jogador.
impl WorldState {
    /// Simula um tick da simulação em tempo real. Atualiza `elapsed_time`, processa comandos via try_move(), e emite eventos (`PlayerMoved` ou `MovementBlocked`).
    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        self.elapsed_time += dt;

        let mut events = Vec::new();

        for &command in commands {
            match command {
                Command::MoveNorth => {
                    if !self.player.try_move(&self.grid, 0, -16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveSouth => {
                    if !self.player.try_move(&self.grid, 0, 16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveWest => {
                    if !self.player.try_move(&self.grid, -16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveEast => {
                    if !self.player.try_move(&self.grid, 16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
            }
        }

        events
    }
}

