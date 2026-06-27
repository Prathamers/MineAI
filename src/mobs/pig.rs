use bevy::prelude::*;
use super::{MobData, MobState};
use std::f32::consts::PI;

#[derive(Component)]
pub struct Pig;

pub fn pig_ai_system(
    time: Res<Time>,
    mut query: Query<(&mut MobState, &mut MobData, &Transform), With<Pig>>,
) {
    let dt = time.delta_seconds();

    for (mut state, mut data, transform) in query.iter_mut() {
        data.state_timer -= dt;
        
        // Pigs just wander
        if data.state_timer <= 0.0 {
            data.state_timer = 2.0 + rand::random::<f32>() * 3.0;
            if *state == MobState::Idle {
                *state = MobState::Wander;
                let angle = rand::random::<f32>() * PI * 2.0;
                data.target_pos = Some(transform.translation + Vec3::new(angle.cos() * 3.0, 0.0, angle.sin() * 3.0));
            } else {
                *state = MobState::Idle;
                data.target_pos = None;
            }
        }
    }
}
