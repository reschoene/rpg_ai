use crate::core::grid::{collision::Player, world::GridWorld};

/// Estado do jogo conectando GridWorld e Player para integração final.
#[derive(Debug)]
pub struct GameState {
    pub world: GridWorld,
    pub player: Player,
}

impl Default for GameState {
    fn default() -> Self {
        Self::default_new()
    }
}

impl GameState {
    /// Cria novo estado do jogo com mundo vazio e jogador no centro.
    pub fn new(player_x: i32, player_y: i32) -> Self {
        let world = GridWorld::new();
        
        // Player inicializado em tile central (aproximadamente pixel 80, 80 = tile 5, 5)
        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player {
            x: player_x,
            y: player_y,
            direction: initial_direction,
        };

        GameState { world, player }
    }

    /// Cria novo estado do jogo com mundo vazio e jogador no centro (convenience method).
    pub fn default_new() -> Self {
        Self::new(80, 80)
    }

    /// Processa input de movimento por frame e atualiza posição do jogador.
    pub fn process_input(&mut self) -> bool {
        if let Some(direction) = crate::render::world::read_movement_input() {
            return self.player.try_move_dir(&self.world, direction);
        }
        
        false // Sem input válido neste frame
    }

    /// Retorna referência ao mundo para renderização.
    pub fn world_ref(&self) -> &GridWorld {
        &self.world
    }

    /// Retorna referência ao jogador para renderização.
    pub fn player_ref(&self) -> &Player {
        &self.player
    }
}


#[cfg(test)] #[path = "state_tests.rs"] mod state_tests;
