use crate::core::grid::collision::Direction;
use crate::core::grid::coords::TILE_SIZE;
use crate::core::grid::tile_grid::TileGrid;
use crate::core::grid::tile_grid::Tile;
use crate::core::portal::FadeState;
use crate::core::portal::Portal;
use crate::core::portal::PortalSystem;
use crate::core::rng::SeededRng;
use crate::core::world::Player;
use crate::core::world::WorldState;
use crate::data::map::MapDataWithPortals;
use crate::data::tiles::{load_tile_defs, TileDef};

pub fn new(portals: Vec<Portal>) -> WorldState {
    WorldState {
        grid: TileGrid::default(),
        player: Player::new(144, 80, Direction::South),
        rng: SeededRng::default(),
        elapsed_time: 0.0,
        portals: PortalSystem::new(portals),
        tile_defs: Vec::new(),
        error_popup: None,
        error_popup_timer: 0.0,
    }
}

pub fn with_seed(seed: u64, portals: Vec<Portal>) -> WorldState {
    WorldState {
        grid: TileGrid::default(),
        player: Player::new(144, 80, Direction::South),
        rng: SeededRng::from_seed(seed),
        elapsed_time: 0.0,
        portals: PortalSystem::new(portals),
        tile_defs: Vec::new(),
        error_popup: None,
        error_popup_timer: 0.0,
    }
}

pub fn with_map(raw_map_json: &str) -> Result<WorldState, String> {
    let map_data = crate::data::map::parse_map_with_portals(raw_map_json)?;
    let tile_defs = load_tile_defs("assets/data/tiles.json").unwrap_or_default();
    from_map_data(map_data, &tile_defs)
}

pub fn from_map_data(
    map_data: MapDataWithPortals,
    tile_defs: &[TileDef],
) -> Result<WorldState, String> {
    let mut world = TileGrid::new(map_data.width, map_data.height);

    for (i, &tile_id_u8) in map_data.grid.iter().enumerate() {
        let x = i % map_data.width as usize;
        let y = i / map_data.width as usize;

        let tile = match tile_defs.get(tile_id_u8 as usize) {
            Some(def) => def.to_tile(tile_id_u8 as u32),
            None => Tile {
                id: tile_id_u8 as u32,
                is_wall: tile_id_u8 >= 2,
                sprite_index: Some(tile_id_u8 * 8),
            },
        };

        world.tiles[x + y * map_data.width as usize] = tile;
    }

    let spawn_x_pixels = map_data.spawn.x as i32 * TILE_SIZE;
    let spawn_y_pixels = map_data.spawn.y as i32 * TILE_SIZE;

    let player = Player::new(spawn_x_pixels, spawn_y_pixels, Direction::South);

    let portals = map_data.portals;
    let portal_objs = portals.into_iter().map(|p| Portal {
        x: p.x,
        y: p.y,
        target_map_id: p.target_map_id,
        target_x: p.target_x,
        target_y: p.target_y,
    }).collect();

    Ok(WorldState {
        grid: world,
        player,
        rng: SeededRng::default(),
        elapsed_time: 0.0,
        portals: PortalSystem::new(portal_objs),
        tile_defs: tile_defs.to_vec(),
        error_popup: None,
        error_popup_timer: 0.0,
    })
}

fn build_world_from_map_data(
    data: &MapDataWithPortals,
    tile_defs: &[TileDef],
) -> TileGrid {
    let mut world = TileGrid::new(data.width, data.height);

    for (i, &tile_id_u8) in data.grid.iter().enumerate() {
        let x = i % data.width as usize;
        let y = i / data.width as usize;

        let tile = match tile_defs.get(tile_id_u8 as usize) {
            Some(def) => def.to_tile(tile_id_u8 as u32),
            None => Tile {
                id: tile_id_u8 as u32,
                is_wall: tile_id_u8 >= 2,
                sprite_index: Some(tile_id_u8 * 8),
            },
        };

        world.tiles[x + y * data.width as usize] = tile;
    }

    world
}

pub fn apply_map_transition(
    state: &mut WorldState,
    data: MapDataWithPortals,
    portal_target: Option<(i32, i32)>,
) {
    let world = build_world_from_map_data(&data, &state.tile_defs);
    state.grid = world;
    let spawn_x = (data.spawn.x as i32) * TILE_SIZE;
    let spawn_y = (data.spawn.y as i32) * TILE_SIZE;
    let target_x = portal_target.map(|(x, _)| x * TILE_SIZE).unwrap_or(spawn_x);
    let target_y = portal_target.map(|(_, y)| y * TILE_SIZE).unwrap_or(spawn_y);
    state.player = Player::new(target_x, target_y, Direction::South);
    state.portals = PortalSystem::new(
        data.portals.into_iter().map(|p| Portal {
            x: p.x,
            y: p.y,
            target_map_id: p.target_map_id,
            target_x: p.target_x,
            target_y: p.target_y,
        }).collect(),
    );
    state.portals.fade_state = FadeState::Idle;
    state.portals.fade_alpha = 0.0;
    state.portals.can_trigger = true;
    state.portals.just_teleported = true;
}

pub fn set_error_popup(state: &mut WorldState, msg: String) {
    state.portals.cancel_transition();
    state.error_popup = Some(msg);
    state.error_popup_timer = state.elapsed_time;
}

pub fn get_error_popup(state: &WorldState) -> Option<&str> {
    let Some(msg) = &state.error_popup else {
        return None;
    };
    if state.elapsed_time - state.error_popup_timer < 3.0 {
        Some(msg)
    } else {
        None
    }
}

pub fn is_error_popup_active(state: &WorldState) -> bool {
    if state.error_popup.is_some() {
        state.elapsed_time - state.error_popup_timer < 3.0
    } else {
        false
    }
}
