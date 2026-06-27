use bevy::prelude::*;
use super::{MobData, MobState, zombie::Zombie};
use std::f32::consts::PI;
use crate::voxel::BlockType;

#[derive(Component)]
pub struct Villager;

pub fn villager_ai_system(
    time: Res<Time>,
    time_cycle: Res<crate::time::DayNightCycle>,
    world_map: Res<crate::world::WorldMap>,
    mut query: Query<(&mut MobState, &mut MobData, &mut Transform), (With<Villager>, Without<Zombie>)>,
    zombie_query: Query<&Transform, With<Zombie>>,
) {
    let dt = time.delta_seconds();
    let is_night = time_cycle.time_of_day > 0.4 && time_cycle.time_of_day < 0.9; // Roughly night time

    for (mut state, mut data, mut transform) in query.iter_mut() {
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
                    // Stand up just in case
                    transform.rotation = Quat::IDENTITY;
                } else {
                    *state = MobState::Idle;
                    data.target_pos = None;
                    // Snap to bed and lie down
                    transform.translation.x = bed_pos.x;
                    transform.translation.z = bed_pos.z;
                    transform.rotation = Quat::from_rotation_x(-PI / 2.0);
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
            // Stand up during the day
            if transform.rotation != Quat::IDENTITY && data.velocity.length_squared() < 0.001 {
                transform.rotation = Quat::IDENTITY;
            }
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
