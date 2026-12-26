use rpg_ai::core::grid::collision::Rect;
use rpg_ai::core::grid::coords::TILE_SIZE;
use rpg_ai::core::portal::{Portal, PortalSystem};

fn main() {
    let portals = vec![Portal {
        x: 5,
        y: 5,
        target_map_id: 1,
        target_x: 2,
        target_y: 2,
    }];
    let mut system = PortalSystem::new(portals);
    system.can_trigger = true;
    system.just_teleported = true;

    let hitbox = Rect {
        x: (5 * TILE_SIZE) as f32,
        y: (5 * TILE_SIZE) as f32,
        w: TILE_SIZE as f32,
        h: TILE_SIZE as f32,
    };

    println!("Tick 1 (sobre portal, just_teleported=true):");
    let r1 = system.tick(1.0, hitbox);
    println!("  fade_state: {:?}, can_trigger: {}, just_teleported: {}, pending: {:?}, result: {:?}",
        system.fade_state, system.can_trigger, system.just_teleported, system.pending.is_some(), r1);

    println!("Tick 2 (sobre portal, just_teleported={}):", system.just_teleported);
    let r2 = system.tick(1.0, hitbox);
    println!("  fade_state: {:?}, can_trigger: {}, just_teleported: {}, pending: {:?}, result: {:?}",
        system.fade_state, system.can_trigger, system.just_teleported, system.pending.is_some(), r2);

    println!("Tick 3 (afastado, just_teleported={}):", system.just_teleported);
    let far_hitbox = Rect {
        x: (100 * TILE_SIZE) as f32,
        y: (100 * TILE_SIZE) as f32,
        w: TILE_SIZE as f32,
        h: TILE_SIZE as f32,
    };
    system.tick(1.0, far_hitbox);
    println!("  fade_state: {:?}, can_trigger: {}, just_teleported: {}, pending: {:?}",
        system.fade_state, system.can_trigger, system.just_teleported, system.pending.is_some());
    let r3 = system.tick(1.0, far_hitbox);
    println!("  fade_state: {:?}, can_trigger: {}, just_teleported: {}, pending: {:?}, result: {:?}",
        system.fade_state, system.can_trigger, system.just_teleported, system.pending.is_some(), r3);
}
