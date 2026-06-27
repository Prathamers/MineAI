use bevy::prelude::*;
use crate::world::WorldMap;
use crate::player::PlayerController;

pub fn apply_gravity(controller: &mut PlayerController, dt: f32) {
    controller.velocity.y -= 25.0 * dt;
    if controller.velocity.y < -50.0 {
        controller.velocity.y = -50.0;
    }
}

pub fn update_grounded_and_collide(
    controller: &mut PlayerController,
    pos: &mut Vec3,
    world_map: &WorldMap,
    dt: f32,
    hw: f32,
    eye_height: f32,
    head_height: f32,
    eps: f32,
) {
    // --- Y-axis ---
    let next_y = pos.y + controller.velocity.y * dt;
    let min_x = (pos.x - hw + eps).floor() as i32;
    let max_x = (pos.x + hw - eps).floor() as i32;
    let min_z = (pos.z - hw + eps).floor() as i32;
    let max_z = (pos.z + hw - eps).floor() as i32;

    if controller.velocity.y < 0.0 {
        let by = (next_y - eye_height).floor() as i32;
        let mut hit = false;
        for bx in min_x..=max_x {
            for bz in min_z..=max_z {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.y = (by + 1) as f32 + eye_height;
            controller.velocity.y = 0.0;
            controller.is_grounded = true;
        } else {
            pos.y = next_y;
        }
    } else if controller.velocity.y > 0.0 {
        let by = (next_y + head_height).floor() as i32;
        let mut hit = false;
        for bx in min_x..=max_x {
            for bz in min_z..=max_z {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.y = by as f32 - head_height - eps;
            controller.velocity.y = 0.0;
        } else {
            pos.y = next_y;
        }
    } else {
        pos.y = next_y;
    }

    // --- X-axis ---
    let next_x = pos.x + controller.velocity.x * dt;
    let min_y = (pos.y - eye_height + eps).floor() as i32;
    let max_y = (pos.y + head_height - eps).floor() as i32;
    let min_z = (pos.z - hw + eps).floor() as i32;
    let max_z = (pos.z + hw - eps).floor() as i32;

    if controller.velocity.x > 0.0 {
        let bx = (next_x + hw).floor() as i32;
        let mut hit = false;
        for by in min_y..=max_y {
            for bz in min_z..=max_z {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.x = bx as f32 - hw - eps;
            controller.velocity.x = 0.0;
        } else {
            pos.x = next_x;
        }
    } else if controller.velocity.x < 0.0 {
        let bx = (next_x - hw).floor() as i32;
        let mut hit = false;
        for by in min_y..=max_y {
            for bz in min_z..=max_z {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.x = (bx + 1) as f32 + hw + eps;
            controller.velocity.x = 0.0;
        } else {
            pos.x = next_x;
        }
    } else {
        pos.x = next_x;
    }

    // --- Z-axis ---
    let next_z = pos.z + controller.velocity.z * dt;
    let min_x = (pos.x - hw + eps).floor() as i32;
    let max_x = (pos.x + hw - eps).floor() as i32;

    if controller.velocity.z > 0.0 {
        let bz = (next_z + hw).floor() as i32;
        let mut hit = false;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.z = bz as f32 - hw - eps;
            controller.velocity.z = 0.0;
        } else {
            pos.z = next_z;
        }
    } else if controller.velocity.z < 0.0 {
        let bz = (next_z - hw).floor() as i32;
        let mut hit = false;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                if world_map.get_block_global(bx, by, bz).is_solid() {
                    hit = true;
                }
            }
        }
        if hit {
            pos.z = (bz + 1) as f32 + hw + eps;
            controller.velocity.z = 0.0;
        } else {
            pos.z = next_z;
        }
    } else {
        pos.z = next_z;
    }
}
