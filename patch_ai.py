import re

villagers_content = """use bevy::prelude::*;
use super::{MobData, MobState, zombie::Zombie};
use std::f32::consts::PI;
use crate::voxel::BlockType;

#[derive(Component)]
pub struct Villager;

pub fn villager_ai_system(
    time: Res<Time>,
    time_cycle: Res<crate::time::DayNightCycle>,
    world_map: Res<crate::world::WorldMap>,
    mut query: Query<(&mut MobState, &mut MobData, &Transform), With<Villager>>,
    zombie_query: Query<&Transform, With<Zombie>>,
) {
    let dt = time.delta_seconds();
    let is_night = time_cycle.time_of_day > 0.4 && time_cycle.time_of_day < 0.9; // Roughly night time

    for (mut state, mut data, transform) in query.iter_mut() {
        data.state_timer -= dt;
        
        let mut nearest_zombie = None;
        let mut min_dist = 15.0;
        
        for z_transform in zombie_query.iter() {
            let dist = transform.translation.distance(z_transform.translation);
            if dist < min_dist {
                min_dist = dist;
                nearest_zombie = Some(z_transform.translation);
            }
        }

        if let Some(z_pos) = nearest_zombie {
            *state = MobState::Flee;
            let dir = (transform.translation - z_pos).normalize_or_zero();
            data.target_pos = Some(transform.translation + dir * 5.0);
        } else if is_night {
            // Find nearest bed
            let mut nearest_bed = None;
            let mut min_bed_dist = 20.0;
            let px = transform.translation.x as i32;
            let py = transform.translation.y as i32;
            let pz = transform.translation.z as i32;
            
            for bx in (px - 15)..=(px + 15) {
                for by in (py - 5)..=(py + 5) {
                    for bz in (pz - 15)..=(pz + 15) {
                        if world_map.get_block_global(bx, by, bz) == BlockType::Bed {
                            let b_pos = Vec3::new(bx as f32, by as f32, bz as f32);
                            let dist = transform.translation.distance(b_pos);
                            if dist < min_bed_dist {
                                min_bed_dist = dist;
                                nearest_bed = Some(b_pos);
                            }
                        }
                    }
                }
            }

            if let Some(bed_pos) = nearest_bed {
                if min_bed_dist > 2.0 {
                    *state = MobState::Wander;
                    data.target_pos = Some(bed_pos);
                } else {
                    *state = MobState::Idle;
                    data.target_pos = None;
                }
            } else {
                // If no bed, just wander normally
                if data.state_timer <= 0.0 {
                    data.state_timer = 3.0 + rand::random::<f32>() * 3.0;
                    if *state == MobState::Idle {
                        *state = MobState::Wander;
                        let angle = rand::random::<f32>() * PI * 2.0;
                        data.target_pos = Some(transform.translation + Vec3::new(angle.cos() * 4.0, 0.0, angle.sin() * 4.0));
                    } else {
                        *state = MobState::Idle;
                        data.target_pos = None;
                    }
                }
            }
        } else {
            if data.state_timer <= 0.0 {
                data.state_timer = 3.0 + rand::random::<f32>() * 3.0;
                if *state == MobState::Idle {
                    *state = MobState::Wander;
                    let angle = rand::random::<f32>() * PI * 2.0;
                    data.target_pos = Some(transform.translation + Vec3::new(angle.cos() * 4.0, 0.0, angle.sin() * 4.0));
                } else {
                    *state = MobState::Idle;
                    data.target_pos = None;
                }
            }
        }
    }
}
"""

with open('src/mobs/villagers.rs', 'w') as f:
    f.write(villagers_content)


ironolem_content = """use bevy::prelude::*;
use super::{MobData, MobState, zombie::Zombie};
use std::f32::consts::PI;
use crate::voxel::BlockType;

#[derive(Component)]
pub struct IronGolem;

pub fn ironolem_ai_system(
    time: Res<Time>,
    world_map: Res<crate::world::WorldMap>,
    mut query: Query<(&mut MobState, &mut MobData, &Transform), With<IronGolem>>,
    zombie_query: Query<&Transform, With<Zombie>>,
) {
    let dt = time.delta_seconds();

    for (mut state, mut data, transform) in query.iter_mut() {
        data.state_timer -= dt;
        
        // Find nearest zombie
        let mut nearest_zombie = None;
        let mut min_dist = 20.0;
        
        for z_transform in zombie_query.iter() {
            let dist = transform.translation.distance(z_transform.translation);
            if dist < min_dist {
                min_dist = dist;
                nearest_zombie = Some(z_transform.translation);
            }
        }

        if let Some(target) = nearest_zombie {
            *state = MobState::Attack;
            data.target_pos = Some(target);
        } else {
            if data.state_timer <= 0.0 {
                data.state_timer = 4.0 + rand::random::<f32>() * 2.0;
                if *state == MobState::Idle {
                    *state = MobState::Wander;
                    
                    // Find nearest bed (village center)
                    let mut nearest_bed = None;
                    let mut min_bed_dist = 40.0;
                    let px = transform.translation.x as i32;
                    let py = transform.translation.y as i32;
                    let pz = transform.translation.z as i32;
                    
                    for bx in (px - 30)..=(px + 30) {
                        for by in (py - 10)..=(py + 10) {
                            for bz in (pz - 30)..=(pz + 30) {
                                if world_map.get_block_global(bx, by, bz) == BlockType::Bed {
                                    let b_pos = Vec3::new(bx as f32, by as f32, bz as f32);
                                    let dist = transform.translation.distance(b_pos);
                                    if dist < min_bed_dist {
                                        min_bed_dist = dist;
                                        nearest_bed = Some(b_pos);
                                    }
                                }
                            }
                        }
                    }

                    let angle = rand::random::<f32>() * PI * 2.0;
                    let wander_target = transform.translation + Vec3::new(angle.cos() * 6.0, 0.0, angle.sin() * 6.0);
                    
                    if let Some(bed_pos) = nearest_bed {
                        // Clamp wander target to be within 15 blocks of the bed
                        let dist_to_bed = wander_target.distance(bed_pos);
                        if dist_to_bed > 15.0 {
                            let dir_to_bed = (bed_pos - wander_target).normalize_or_zero();
                            data.target_pos = Some(bed_pos - dir_to_bed * 14.0); // Stay just inside 15 blocks
                        } else {
                            data.target_pos = Some(wander_target);
                        }
                    } else {
                        data.target_pos = Some(wander_target);
                    }
                } else {
                    *state = MobState::Idle;
                    data.target_pos = None;
                }
            }
        }
    }
}
"""

with open('src/mobs/ironolem.rs', 'w') as f:
    f.write(ironolem_content)

print("AI patched successfully")
