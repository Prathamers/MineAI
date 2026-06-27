use bevy::prelude::*;
use super::{MobData, MobState, zombie::Zombie};
use std::f32::consts::PI;
use crate::voxel::BlockType;

#[derive(Component)]
pub struct IronGolem;

pub fn ironolem_ai_system(
    time: Res<Time>,
    world_map: Res<crate::world::WorldMap>,
    mut query: Query<(&mut MobState, &mut MobData, &Transform), (With<IronGolem>, Without<Zombie>)>,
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
