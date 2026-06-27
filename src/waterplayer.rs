use bevy::prelude::*;
use crate::world::WorldMap;
use crate::player::PlayerController;

pub fn check_in_water(pos: Vec3, world_map: &WorldMap) -> bool {
    let mut in_water = false;
    let px = pos.x.floor() as i32;
    let pz = pos.z.floor() as i32;
    let py_feet = (pos.y - 1.62 + 0.1).floor() as i32;
    let py_head = (pos.y + 0.1).floor() as i32;
    for y in py_feet..=py_head {
        if world_map.get_block_global(px, y, pz) == crate::voxel::BlockType::Water {
            in_water = true;
            break;
        }
    }
    in_water
}

pub fn apply_water_physics(controller: &mut PlayerController, dt: f32) {
    controller.velocity.y -= 5.0 * dt;
    controller.velocity.y *= (1.0 - 5.0 * dt).max(0.0);
}
