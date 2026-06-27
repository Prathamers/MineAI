use bevy::prelude::*;
use super::{MobData, MobState};
use crate::player::PlayerController;
use crate::world::WorldMap;
use std::f32::consts::PI;

#[derive(Component)]
pub struct Creeper {
    pub explode_timer: f32,
}

pub fn creeper_ai_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut MobState, &mut MobData, &mut Creeper, &Transform)>,
    player_query: Query<&Transform, With<PlayerController>>,
    mut world_map: ResMut<WorldMap>,
) {
    let dt = time.delta_seconds();
    let player_pos = player_query.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);

    for (entity, mut state, mut data, mut creeper, transform) in query.iter_mut() {
        data.state_timer -= dt;
        
        let dist = transform.translation.distance(player_pos);
        if dist < 3.0 {
            *state = MobState::Attack;
            data.target_pos = None;
            data.velocity.x = 0.0;
            data.velocity.z = 0.0;
            creeper.explode_timer += dt;
            
            if creeper.explode_timer > 1.5 {
                // Explode!
                let cx = transform.translation.x.floor() as i32;
                let cy = transform.translation.y.floor() as i32;
                let cz = transform.translation.z.floor() as i32;
                let radius = 3;
                let mut chunk_updates = Vec::new();

                for x in -radius..=radius {
                    for y in -radius..=radius {
                        for z in -radius..=radius {
                            if x*x + y*y + z*z <= radius*radius {
                                if let Some((c_ent, chunk)) = world_map.set_block_global(cx + x, cy + y, cz + z, crate::voxel::BlockType::Air) {
                                    chunk_updates.push((c_ent, chunk));
                                }
                            }
                        }
                    }
                }

                // Queue updates
                for (c_ent, _) in chunk_updates {
                    world_map.chunk_updates_queue.insert(c_ent);
                }

                // Despawn creeper
                commands.entity(entity).despawn();
            }
        } else if dist < 15.0 {
            *state = MobState::Attack;
            data.target_pos = Some(player_pos);
            creeper.explode_timer = 0.0;
        } else {
            creeper.explode_timer = 0.0;
            if data.state_timer <= 0.0 {
                data.state_timer = 3.0 + rand::random::<f32>() * 2.0;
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
