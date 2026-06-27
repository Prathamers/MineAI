use bevy::prelude::*;
use super::{MobData, MobState};
use crate::player::PlayerController;
use std::f32::consts::PI;

#[derive(Component)]
pub struct Zombie;

pub fn zombie_ai_system(
    time: Res<Time>,
    mut query: Query<(&mut MobState, &mut MobData, &Transform), With<Zombie>>,
    player_query: Query<&Transform, (With<PlayerController>, Without<Zombie>)>,
) {
    let dt = time.delta_seconds();
    let player_pos = player_query.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);

    for (mut state, mut data, transform) in query.iter_mut() {
        data.state_timer -= dt;
        
        let dist = transform.translation.distance(player_pos);
        if dist < 1.5 {
            // Reached player, stop moving so we don't clip into camera
            *state = MobState::Attack;
            data.target_pos = None;
            data.velocity.x = 0.0;
            data.velocity.z = 0.0;
        } else if dist < 20.0 {
            *state = MobState::Attack;
            data.target_pos = Some(player_pos);
        } else {
            if data.state_timer <= 0.0 {
                data.state_timer = 3.0 + rand::random::<f32>() * 2.0;
                if *state == MobState::Idle {
                    *state = MobState::Wander;
                    let angle = rand::random::<f32>() * PI * 2.0;
                    data.target_pos = Some(transform.translation + Vec3::new(angle.cos() * 5.0, 0.0, angle.sin() * 5.0));
                } else {
                    *state = MobState::Idle;
                    data.target_pos = None;
                }
            }
        }
    }
}
