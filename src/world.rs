use bevy::prelude::*;
use bevy::tasks::block_on;
use bevy::tasks::futures_lite::future;
use bevy::tasks::AsyncComputeTaskPool;
use std::collections::{HashMap, HashSet};
use crate::chunk::{Chunk, CHUNK_SIZE_X, CHUNK_SIZE_Z};
use crate::generator::WorldGenerator;
use crate::meshing::generate_chunk_mesh;
use crate::player::PlayerController;
use crate::chunk::MobSpawnType;
use crate::mobs::{MobData, MobState};
use crate::mobs::zombie::Zombie;
use crate::mobs::pig::Pig;
use crate::mobs::ironolem::IronGolem;
use crate::mobs::villagers::Villager;
use crate::mobs::creeper::Creeper;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

#[derive(Resource)]
pub struct WorldMap {
    pub chunks: HashMap<ChunkPos, (Entity, Chunk)>,
    pub loading_chunks: HashSet<ChunkPos>,
    pub generator: WorldGenerator,
    pub chunk_updates_queue: HashSet<Entity>,
}

#[derive(Component)]
pub struct RemeshTask(pub bevy::tasks::Task<(Entity, Mesh)>);

impl Default for WorldMap {
    fn default() -> Self {
        Self {
            chunks: HashMap::new(),
            loading_chunks: HashSet::new(),
            generator: WorldGenerator::new(1337), // Fixed seed for now
            chunk_updates_queue: HashSet::new(),
        }
    }
}

impl WorldMap {
    pub fn get_block_global(&self, x: i32, y: i32, z: i32) -> crate::voxel::BlockType {
        if y < 0 || y >= crate::chunk::CHUNK_SIZE_Y as i32 {
            return crate::voxel::BlockType::Air;
        }

        let chunk_x = (x as f32 / CHUNK_SIZE_X as f32).floor() as i32;
        let chunk_z = (z as f32 / CHUNK_SIZE_Z as f32).floor() as i32;

        let pos = ChunkPos { x: chunk_x, z: chunk_z };
        if let Some((_, chunk)) = self.chunks.get(&pos) {
            let local_x = (x - chunk_x * CHUNK_SIZE_X as i32) as usize;
            let local_z = (z - chunk_z * CHUNK_SIZE_Z as i32) as usize;
            chunk.get_block(local_x, y as usize, local_z)
        } else {
            crate::voxel::BlockType::Air
        }
    }

    pub fn set_block_global(&mut self, x: i32, y: i32, z: i32, block: crate::voxel::BlockType) -> Option<(Entity, Chunk)> {
        if y < 0 || y >= crate::chunk::CHUNK_SIZE_Y as i32 {
            return None;
        }

        let chunk_x = (x as f32 / CHUNK_SIZE_X as f32).floor() as i32;
        let chunk_z = (z as f32 / CHUNK_SIZE_Z as f32).floor() as i32;
        let pos = ChunkPos { x: chunk_x, z: chunk_z };

        if let Some((entity, chunk)) = self.chunks.get_mut(&pos) {
            let local_x = (x - chunk_x * CHUNK_SIZE_X as i32) as usize;
            let local_z = (z - chunk_z * CHUNK_SIZE_Z as i32) as usize;
            chunk.set_block(local_x, y as usize, local_z, block);
            Some((*entity, chunk.clone()))
        } else {
            None
        }
    }
}

#[derive(Component)]
pub struct ChunkTask(bevy::tasks::Task<(ChunkPos, Mesh, Chunk)>);

pub fn spawn_chunks_system(
    mut commands: Commands,
    mut world_map: ResMut<WorldMap>,
    player_query: Query<&Transform, With<PlayerController>>,
) {
    let render_distance = 4; // Generate a 9x9 grid around player
    let player_transform = if let Ok(t) = player_query.get_single() {
        t
    } else {
        return;
    };

    let player_chunk_x = (player_transform.translation.x / CHUNK_SIZE_X as f32).floor() as i32;
    let player_chunk_z = (player_transform.translation.z / CHUNK_SIZE_Z as f32).floor() as i32;

    let pool = AsyncComputeTaskPool::get();

    for x in -render_distance..=render_distance {
        for z in -render_distance..=render_distance {
            let pos = ChunkPos { 
                x: player_chunk_x + x, 
                z: player_chunk_z + z 
            };

            if !world_map.chunks.contains_key(&pos) && !world_map.loading_chunks.contains(&pos) {
                world_map.loading_chunks.insert(pos);
                
                let generator = world_map.generator.clone();
                let task = pool.spawn(async move {
                    let chunk = generator.generate_chunk(pos.x, pos.z);
                    let mesh = generate_chunk_mesh(&chunk);
                    (pos, mesh, chunk)
                });

                commands.spawn(ChunkTask(task));
            }
        }
    }
    
    // Despawn chunks too far away
    let mut to_remove = Vec::new();
    let despawn_distance = render_distance + 2;
    for (&pos, (entity, _)) in world_map.chunks.iter() {
        if (pos.x - player_chunk_x).abs() > despawn_distance || (pos.z - player_chunk_z).abs() > despawn_distance {
            to_remove.push(pos);
            commands.entity(*entity).despawn();
        }
    }
    for pos in to_remove {
        world_map.chunks.remove(&pos);
    }
}

pub fn handle_chunk_tasks(
    mut commands: Commands,
    mut chunk_tasks: Query<(Entity, &mut ChunkTask)>,
    mut world_map: ResMut<WorldMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time_cycle: Res<crate::time::DayNightCycle>,
) {
    let material = materials.add(Color::WHITE);

    for (entity, mut task) in chunk_tasks.iter_mut() {
        if let Some((pos, mesh, chunk)) = block_on(future::poll_once(&mut task.0)) {
            let chunk_entity = commands.spawn(PbrBundle {
                mesh: meshes.add(mesh),
                material: material.clone(),
                transform: Transform::from_xyz(
                    (pos.x * CHUNK_SIZE_X as i32) as f32,
                    0.0,
                    (pos.z * CHUNK_SIZE_Z as i32) as f32,
                ),
                ..default()
            }).id();

            world_map.chunks.insert(pos, (chunk_entity, chunk.clone()));
            world_map.loading_chunks.remove(&pos);

            for spawn in &chunk.mob_spawns {
                let is_day = time_cycle.time_of_day > 0.1 && time_cycle.time_of_day < 0.9;
                
                // Don't spawn hostiles in the day
                if is_day {
                    if spawn.mob_type == MobSpawnType::Zombie || spawn.mob_type == MobSpawnType::Creeper {
                        continue;
                    }
                }

                let pos = Vec3::new(spawn.x as f32 + 0.5, spawn.y as f32, spawn.z as f32 + 0.5);
                let mut half_height = 0.9;
                match spawn.mob_type {
                    MobSpawnType::Pig => half_height = 0.4,
                    MobSpawnType::IronGolem => half_height = 1.25,
                    _ => {}
                }

                let mut e = commands.spawn((
                    MobState::Idle,
                    MobData {
                        speed: 3.0,
                        health: 20,
                        target_pos: None,
                        velocity: Vec3::ZERO,
                        state_timer: 0.0,
                        half_height,
                    },
                ));
                match spawn.mob_type {
                    MobSpawnType::Zombie => {
                        e.insert((
                            Zombie,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.1, 0.5, 0.1));
                            let cloth = materials.add(Color::srgb(0.2, 0.2, 0.8));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.6, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.8, 0.3)), material: cloth.clone(), transform: Transform::from_xyz(0.0, 0.9, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.4, 0.9, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.4, 0.9, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(-0.15, 0.35, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(0.15, 0.35, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Pig => {
                        e.insert((
                            Pig,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.9, 0.5, 0.5));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.5, 1.0)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.5, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.4, 0.4)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.7, 0.6), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.15, 0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.15, 0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.15, -0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.15, -0.4), ..default() });
                        });
                    }
                    MobSpawnType::IronGolem => {
                        e.insert((
                            IronGolem,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.8, 0.8, 0.8));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.6, 0.6)), material: mat.clone(), transform: Transform::from_xyz(0.0, 2.3, -0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(1.2, 1.2, 0.7)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.4, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.3, 1.8, 0.3)), material: mat.clone(), transform: Transform::from_xyz(-0.75, 1.1, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.3, 1.8, 0.3)), material: mat.clone(), transform: Transform::from_xyz(0.75, 1.1, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.4)), material: mat.clone(), transform: Transform::from_xyz(-0.25, 0.4, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.4)), material: mat.clone(), transform: Transform::from_xyz(0.25, 0.4, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Villager => {
                        e.insert((
                            Villager,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let skin = materials.add(Color::srgb(0.8, 0.6, 0.4));
                            let cloth = materials.add(Color::srgb(0.4, 0.3, 0.2));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: skin.clone(), transform: Transform::from_xyz(0.0, 1.7, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.1, 0.2, 0.1)), material: skin.clone(), transform: Transform::from_xyz(0.0, 1.55, 0.25), ..default() }); // Nose
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.9, 0.4)), material: cloth.clone(), transform: Transform::from_xyz(0.0, 0.95, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.3, 0.3)), material: skin.clone(), transform: Transform::from_xyz(0.0, 0.9, 0.2), ..default() }); // Folded arms
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(-0.15, 0.35, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(0.15, 0.35, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Creeper => {
                        e.insert((
                            Creeper { explode_timer: 0.0 },
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.2, 0.8, 0.2));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.45, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.8, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.2, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.2, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.2, -0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.2, -0.2), ..default() });
                        });
                    }
                }
            }

            commands.entity(entity).despawn(); // Remove the task entity
        }
    }
}

pub fn spawn_remesh_tasks(
    mut commands: Commands,
    mut world_map: ResMut<WorldMap>,
) {
    if world_map.chunk_updates_queue.is_empty() {
        return;
    }

    let pool = AsyncComputeTaskPool::get();
    let updates: Vec<Entity> = world_map.chunk_updates_queue.drain().collect();

    for entity in updates {
        // Find chunk data
        let mut target_chunk = None;
        for (_, (c_ent, chunk)) in world_map.chunks.iter() {
            if *c_ent == entity {
                target_chunk = Some(chunk.clone());
                break;
            }
        }

        if let Some(chunk) = target_chunk {
            let task = pool.spawn(async move {
                let mesh = generate_chunk_mesh(&chunk);
                (entity, mesh)
            });
            commands.spawn(RemeshTask(task));
        }
    }
}

pub fn handle_remesh_tasks(
    mut commands: Commands,
    mut remesh_tasks: Query<(Entity, &mut RemeshTask)>,
    mut query_handles: Query<&mut Handle<Mesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (task_entity, mut task) in remesh_tasks.iter_mut() {
        if let Some((chunk_entity, mesh)) = block_on(future::poll_once(&mut task.0)) {
            if let Ok(mut mesh_handle) = query_handles.get_mut(chunk_entity) {
                *mesh_handle = meshes.add(mesh);
            }
            commands.entity(task_entity).despawn();
        }
    }
}
