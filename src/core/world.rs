// src/core/world.rs - Estado funcional do mundo com simulação contínua (ZERO imports de macroquad)

use std::io::Write;
use crate::core::{command::Command, event::GameEvent, grid::collision::Player, grid::world::GridWorld};
use super::rng::SeededRng;

/// Estado central do jogo: conecta Grid e Player para simulação em tempo real.
#[derive(Debug)]
pub struct WorldState {
    pub grid: GridWorld,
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
        let world = GridWorld::new();
        
        // Player inicializado em tile central: X=9*16=144px (mais próximo do centro 160), 
        // Y=5*16=80px (centro vertical de mundo com altura 176px)
        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::default(), // Seed aleatório para runtime normal
            elapsed_time: 0.0,
        }
    }

    /// Cria novo estado com seed fixo para testes determinísticos.
    pub fn with_seed(seed: u64) -> Self {
        let world = GridWorld::new();
        
        // Player inicializado em tile central (aproximadamente pixel 144, 80)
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
    /// Simula um tick da simulação em tempo real.
    /// 
    /// - Atualiza `elapsed_time` com o delta time fornecido.
    /// - Para cada comando, tenta mover o jogador usando a lógica existente de colisão.
    /// - Emite eventos apropriados (`PlayerMoved` ou `MovementBlocked`).
    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        // Atualiza tempo decorrido
        self.elapsed_time += dt;

        let mut events = Vec::new();

        // Debug: escreve coordenadas do player em arquivo log a cada tick
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/tmp/rpg_debug.log") {
            
            writeln!(file, "Tick {}: Player at ({}, {})", 
                     self.elapsed_time.round(),
                     self.player.x, 
                     self.player.y).ok();
        }

        for &command in commands {
            match command {
                Command::MoveNorth => {
                    if !self.player.try_move(&self.grid, 0, -16) {
                        // Movimento bloqueado ou inválido
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        // Sucesso: emite evento com nova posição do jogador
                        let _ = crate::core::grid::world::GridWorld::pixel_to_tile(
                            self.player.x, 
                            self.player.y - 16
                        );

                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
                
                Command::MoveSouth => {
                    if !self.player.try_move(&self.grid, 0, 16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        let _ = crate::core::grid::world::GridWorld::pixel_to_tile(
                            self.player.x, 
                            self.player.y + 16
                        );

                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
                
                Command::MoveWest => {
                    if !self.player.try_move(&self.grid, -16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        let _ = crate::core::grid::world::GridWorld::pixel_to_tile(
                            self.player.x - 16, 
                            self.player.y
                        );

                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
                
                Command::MoveEast => {
                    if !self.player.try_move(&self.grid, 16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        let _ = crate::core::grid::world::GridWorld::pixel_to_tile(
                            self.player.x + 16, 
                            self.player.y
                        );

                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
            }
        }

        events
    }
}
