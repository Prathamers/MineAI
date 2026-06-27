use bevy::prelude::*;

#[derive(Component)]
pub struct MobData {
    pub speed: f32,
    pub health: i32,
    pub target_pos: Option<Vec3>,
    pub velocity: Vec3,
    pub state_timer: f32,
    pub half_height: f32,
}

#[derive(Component, PartialEq, Eq)]
pub enum MobState {
    Idle,
    Wander,
    Flee,
    Attack,
}

pub mod zombie;
pub mod pig;
pub mod ironolem;
pub mod villagers;
pub mod creeper;

pub struct MobPlugin;

impl Plugin for MobPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            zombie::zombie_ai_system,
            pig::pig_ai_system,
            ironolem::ironolem_ai_system,
            villagers::villager_ai_system,
            creeper::creeper_ai_system,
            mob_movement_system,
        ));
    }
}

// Shared movement system (gravity and velocity application)
fn mob_movement_system(
    time: Res<Time>,
    world_map: Res<crate::world::WorldMap>,
    mut query: Query<(&mut Transform, &mut MobData)>,
) {
    let dt = time.delta_seconds();
    
    for (mut transform, mut data) in query.iter_mut() {
        let cx = (transform.translation.x / 16.0).floor();
        let cz = (transform.translation.z / 16.0).floor();
        if !world_map.chunks.contains_key(&crate::world::ChunkPos { x: cx as i32, z: cz as i32 }) {
            // Freeze if chunk is unloaded to avoid falling into the void
            data.velocity = Vec3::ZERO;
            continue;
        }

        // Gravity
        data.velocity.y -= 25.0 * dt;
        
        // Horizontal movement
        if let Some(target) = data.target_pos {
            let dist_to_target = Vec2::new(target.x, target.z).distance(Vec2::new(transform.translation.x, transform.translation.z));
            
            if dist_to_target < 0.1 {
                // Reached target, stop shaking
                data.target_pos = None;
                data.velocity.x = 0.0;
                data.velocity.z = 0.0;
            } else {
                let dir = (target - transform.translation).normalize_or_zero();
                
                let next_x = transform.translation.x + dir.x * data.speed * dt;
                let next_z = transform.translation.z + dir.z * data.speed * dt;
            let feet_y = transform.translation.y - data.half_height;
            let block_y = (feet_y + 0.1).floor() as i32;
            let next_block_x = next_x.floor() as i32;
            let next_block_z = next_z.floor() as i32;

            if world_map.get_block_global(next_block_x, block_y, next_block_z) != crate::voxel::BlockType::Air 
               || world_map.get_block_global(next_block_x, block_y + 1, next_block_z) != crate::voxel::BlockType::Air {
                data.velocity.x = 0.0;
                data.velocity.z = 0.0;
                data.target_pos = None;
            } else {
                data.velocity.x = dir.x * data.speed;
                data.velocity.z = dir.z * data.speed;
                
                // Mobs are modeled facing +Z, so to make +Z point in `dir`, 
                // we tell Bevy (which uses -Z as forward) to look at `-dir`.
                if dir.length_squared() > 0.001 {
                    transform.look_to(-dir, Vec3::Y);
                }
            }
            }
        } else {
            data.velocity.x = 0.0;
            data.velocity.z = 0.0;
        }

        let block_x = transform.translation.x.floor() as i32;
        let block_z = transform.translation.z.floor() as i32;
        let mut ground_y = 0.0;
        let start_y = (transform.translation.y - data.half_height + 0.1).floor() as i32;
        for y in (0..=start_y).rev() {
            if world_map.get_block_global(block_x, y, block_z) != crate::voxel::BlockType::Air {
                ground_y = (y + 1) as f32;
                break;
            }
        }

        // Basic collision stop
        if transform.translation.y < ground_y + data.half_height && data.velocity.y < 0.0 {
            transform.translation.y = ground_y + data.half_height;
            data.velocity.y = 0.0;
        }

        transform.translation += data.velocity * dt;
    }
}
