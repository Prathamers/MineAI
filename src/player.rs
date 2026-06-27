use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use std::f32::consts::FRAC_PI_2;

use crate::world::WorldMap;
use crate::inventory::Inventory;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Spectator,
}

#[derive(Component)]
pub struct PlayerController {
    pub speed: f32,
    pub sensitivity: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub velocity: Vec3,
    pub is_grounded: bool,
    pub gamemode: GameMode,
}

impl Default for PlayerController {
    fn default() -> Self {
        Self {
            speed: 5.0, // Walking speed
            sensitivity: 0.002,
            pitch: 0.0,
            yaw: 0.0,
            velocity: Vec3::ZERO,
            is_grounded: false,
            gamemode: GameMode::Survival,
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
           .add_systems(Update, (player_move, player_look, player_interaction));
    }
}

fn setup_player(mut commands: Commands) {
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 100.0, 0.0).looking_at(Vec3::new(1.0, 100.0, 0.0), Vec3::Y),
            ..default()
        },
        PlayerController::default(),
        Inventory::default(),
    ));
}

fn player_move(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    world_map: Res<WorldMap>,
    mut query: Query<(&mut Transform, &mut PlayerController)>,
) {
    for (mut transform, mut controller) in query.iter_mut() {
        if keys.pressed(KeyCode::F3) && keys.just_pressed(KeyCode::F4) {
            controller.gamemode = match controller.gamemode {
                GameMode::Survival => GameMode::Spectator,
                GameMode::Spectator => GameMode::Survival,
            };
            controller.velocity = Vec3::ZERO;
        }

        let mut direction = Vec3::ZERO;
        
        // Flatten forward/right to ignore pitch
        let mut forward = *transform.forward();
        let mut right = *transform.right();
        
        if controller.gamemode == GameMode::Survival {
            forward.y = 0.0;
            right.y = 0.0;
        }

        forward = forward.normalize_or_zero();
        right = right.normalize_or_zero();

        if keys.pressed(KeyCode::KeyW) { direction += forward; }
        if keys.pressed(KeyCode::KeyS) { direction -= forward; }
        if keys.pressed(KeyCode::KeyD) { direction += right; }
        if keys.pressed(KeyCode::KeyA) { direction -= right; }
        
        if controller.gamemode == GameMode::Spectator {
            if keys.pressed(KeyCode::Space) { direction += Vec3::Y; }
            if keys.pressed(KeyCode::ShiftLeft) { direction -= Vec3::Y; }
        }
        
        if direction != Vec3::ZERO {
            direction = direction.normalize();
        }

        // Ensure the chunk we are in is loaded before applying any physics
        let chunk_x = (transform.translation.x / 16.0).floor() as i32;
        let chunk_z = (transform.translation.z / 16.0).floor() as i32;
        if !world_map.chunks.contains_key(&crate::world::ChunkPos { x: chunk_x, z: chunk_z }) {
            controller.velocity = Vec3::ZERO;
            return;
        }

        if controller.gamemode == GameMode::Spectator {
            let speed_mult = if keys.pressed(KeyCode::ControlLeft) { 3.0 } else { 1.0 };
            transform.translation += direction * controller.speed * 5.0 * speed_mult * time.delta_seconds();
            continue;
        }

        let mut pos = transform.translation;

        // Check if in water using the new module
        let in_water = crate::waterplayer::check_in_water(pos, &world_map);

        // Sprint
        let speed_mult = if keys.pressed(KeyCode::ControlLeft) { 1.8 } else { 1.0 };
        let water_speed_mult = if in_water { 0.4 } else { 1.0 };

        // Apply horizontal velocity
        controller.velocity.x = direction.x * controller.speed * speed_mult * water_speed_mult;
        controller.velocity.z = direction.z * controller.speed * speed_mult * water_speed_mult;

        // Jump or swim
        if in_water {
            if keys.pressed(KeyCode::Space) {
                controller.velocity.y = 4.0;
            }
        } else if keys.just_pressed(KeyCode::Space) && controller.is_grounded {
            controller.velocity.y = 8.0;
        }

        let mut full_dt = time.delta_seconds();
        if full_dt > 0.1 { full_dt = 0.1; } // Clamp dt to prevent spiral of death
        
        let hw = 0.3;  // half-width of player AABB
        let player_height = 1.62; // eye height
        let eps = 0.001; // tiny buffer

        // Calculate steps
        let max_step = 0.016; // roughly 60hz
        let steps = (full_dt / max_step).ceil() as usize;
        let dt = full_dt / (steps as f32).max(1.0);

        for _ in 0..steps {
            controller.is_grounded = false;

            if in_water {
                crate::waterplayer::apply_water_physics(&mut controller, dt);
            } else {
                crate::playergrounded::apply_gravity(&mut controller, dt);
            }

            let eye_height = 1.62;
            let head_height = 0.18; // total height = 1.8

            crate::playergrounded::update_grounded_and_collide(
                &mut controller,
                &mut pos,
                &world_map,
                dt,
                hw,
                eye_height,
                head_height,
                eps,
            );
        }

        transform.translation = pos;
    }
}

fn player_look(
    mut mouse_events: EventReader<MouseMotion>,
    mut query: Query<(&mut Transform, &mut PlayerController)>,
) {
    for (mut transform, mut controller) in query.iter_mut() {
        for ev in mouse_events.read() {
            controller.yaw -= ev.delta.x * controller.sensitivity;
            controller.pitch -= ev.delta.y * controller.sensitivity;

            // Clamp pitch to avoid flipping
            controller.pitch = controller.pitch.clamp(-FRAC_PI_2 + 0.01, FRAC_PI_2 - 0.01);

            transform.rotation = Quat::from_axis_angle(Vec3::Y, controller.yaw)
                * Quat::from_axis_angle(Vec3::X, controller.pitch);
        }
    }
}

fn player_interaction(
    mouse_input: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut world_map: ResMut<WorldMap>,
    mut query: Query<(&Transform, &mut Inventory), With<PlayerController>>,
) {
    let (transform, mut inventory) = if let Ok(q) = query.get_single_mut() {
        q
    } else {
        return;
    };

    let left_click = mouse_input.just_pressed(MouseButton::Left);
    let right_click = mouse_input.just_pressed(MouseButton::Right);

    if keys.just_pressed(KeyCode::Digit1) { inventory.selected_slot = 0; }
    if keys.just_pressed(KeyCode::Digit2) { inventory.selected_slot = 1; }
    if keys.just_pressed(KeyCode::Digit3) { inventory.selected_slot = 2; }
    if keys.just_pressed(KeyCode::Digit4) { inventory.selected_slot = 3; }
    if keys.just_pressed(KeyCode::Digit5) { inventory.selected_slot = 4; }
    if keys.just_pressed(KeyCode::Digit6) { inventory.selected_slot = 5; }
    if keys.just_pressed(KeyCode::Digit7) { inventory.selected_slot = 6; }
    if keys.just_pressed(KeyCode::Digit8) { inventory.selected_slot = 7; }
    if keys.just_pressed(KeyCode::Digit9) { inventory.selected_slot = 8; }

    if !left_click && !right_click {
        return;
    }

    let origin = transform.translation;
    let forward = transform.forward();
    let reach = 5.0;
    let step = 0.05;
    
    let mut current_dist = 0.0;
    let mut prev_pos = origin;
    let mut hit_pos = None;
    let mut place_pos = None;

    while current_dist < reach {
        let test_pos = origin + forward * current_dist;
        let bx = test_pos.x.floor() as i32;
        let by = test_pos.y.floor() as i32;
        let bz = test_pos.z.floor() as i32;

        if world_map.get_block_global(bx, by, bz).is_solid() {
            hit_pos = Some((bx, by, bz));
            let px = prev_pos.x.floor() as i32;
            let py = prev_pos.y.floor() as i32;
            let pz = prev_pos.z.floor() as i32;
            place_pos = Some((px, py, pz));
            break;
        }

        prev_pos = test_pos;
        current_dist += step;
    }

    let mut chunk_updates = Vec::new();

    if left_click {
        if let Some((x, y, z)) = hit_pos {
            let block_type = world_map.get_block_global(x, y, z);
            if let Some((entity, chunk)) = world_map.set_block_global(x, y, z, crate::voxel::BlockType::Air) {
                chunk_updates.push((entity, chunk));
                inventory.add_item(block_type, 1);
            }
        }
    } else if right_click {
        if let Some((x, y, z)) = place_pos {
            // Prevent placing block inside player's head/body
            let px = transform.translation.x.floor() as i32;
            let py = transform.translation.y.floor() as i32;
            let pz = transform.translation.z.floor() as i32;
            let py_feet = (transform.translation.y - 1.0).floor() as i32; // Assuming head is at py, feet at py-1
            
            let mut overlaps_player = false;
            if x == px && z == pz && (y == py || y == py_feet) {
                overlaps_player = true;
            }

            if !overlaps_player {
                if let Some(block_to_place) = inventory.get_selected_block() {
                    if let Some((entity, chunk)) = world_map.set_block_global(x, y, z, block_to_place) {
                        chunk_updates.push((entity, chunk));
                        inventory.consume_selected();
                    }
                }
            }
        }
    }

    // Apply chunk mesh updates
    for (entity, _) in chunk_updates {
        world_map.chunk_updates_queue.insert(entity);
    }
}
