use crate::chunk::{Chunk, CHUNK_SIZE_X, CHUNK_SIZE_Y, CHUNK_SIZE_Z, MobSpawn, MobSpawnType};
use crate::voxel::BlockType;
use noise::{NoiseFn, Perlin};

#[derive(Clone)]
pub struct WorldGenerator {
    terrain_noise: Perlin,
    biome_noise: Perlin,
    cave_noise: Perlin,
    seed: u32,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            terrain_noise: Perlin::new(seed),
            biome_noise: Perlin::new(seed.wrapping_add(1)),
            cave_noise: Perlin::new(seed.wrapping_add(2)),
            seed,
        }
    }

    pub fn generate_chunk(&self, chunk_x: i32, chunk_z: i32) -> Chunk {
        let mut chunk = Chunk::new();
        let scale = 0.01;
        let biome_scale = 0.005;
        let cave_scale = 0.05;

        for x in 0..CHUNK_SIZE_X {
            for z in 0..CHUNK_SIZE_Z {
                let world_x = (chunk_x * CHUNK_SIZE_X as i32 + x as i32) as f64;
                let world_z = (chunk_z * CHUNK_SIZE_Z as i32 + z as i32) as f64;
                
                // Determine Biome
                let b_noise = self.biome_noise.get([world_x * biome_scale, world_z * biome_scale]);
                let (top_block, sub_block) = if b_noise < -0.2 {
                    (BlockType::Sand, BlockType::Sand) // Desert
                } else if b_noise > 0.3 {
                    (BlockType::Snow, BlockType::Dirt) // Tundra
                } else {
                    (BlockType::Grass, BlockType::Dirt) // Forest/Plains
                };

                // Base terrain height
                let noise_val = self.terrain_noise.get([world_x * scale, world_z * scale]);
                
                // Map noise from [-1, 1] to [40, 80]
                let mut height = (40.0 + (noise_val + 1.0) * 20.0) as usize;
                
                // Water level
                let water_level = 45;
                height = height.clamp(0, CHUNK_SIZE_Y - 1);

                for y in 0..CHUNK_SIZE_Y {
                    let world_y = y as f64;

                    if y > height {
                        if y <= water_level {
                            chunk.set_block(x, y, z, BlockType::Water);
                        } else {
                            chunk.set_block(x, y, z, BlockType::Air);
                        }
                    } else {
                        // Caves
                        let c_noise = self.cave_noise.get([world_x * cave_scale, world_y * cave_scale, world_z * cave_scale]);
                        if c_noise > 0.4 && y < height - 5 { // Don't cave right at surface
                            chunk.set_block(x, y, z, BlockType::Air);
                            continue;
                        }

                        if y == height && y >= water_level {
                            chunk.set_block(x, y, z, top_block);
                        } else if y > height.saturating_sub(4) {
                            chunk.set_block(x, y, z, sub_block);
                        } else {
                            // Ores
                            if y < 15 && self.cave_noise.get([world_x * 0.1, world_y * 0.1, world_z * 0.1]) > 0.7 {
                                chunk.set_block(x, y, z, BlockType::DiamondOre);
                            } else if y < 40 && self.terrain_noise.get([world_x * 0.1, world_y * 0.1, world_z * 0.1]) > 0.6 {
                                chunk.set_block(x, y, z, BlockType::IronOre);
                            } else if y < 60 && self.biome_noise.get([world_x * 0.1, world_y * 0.1, world_z * 0.1]) > 0.5 {
                                chunk.set_block(x, y, z, BlockType::CoalOre);
                            } else {
                                chunk.set_block(x, y, z, BlockType::Stone);
                            }
                        }
                    }
                }

                // Surface Decorators and Structures
                if height >= water_level && height < CHUNK_SIZE_Y - 10 {
                    if (world_x as i32) % 40 == 0 && (world_z as i32) % 40 == 0 {
                        let is_village = self.cave_noise.get([world_x as f64 * 0.02, world_z as f64 * 0.02]) > 0.4;
                        if is_village && top_block == BlockType::Grass {
                            for i in 0..7 {
                                chunk.mob_spawns.push(MobSpawn {
                                    mob_type: MobSpawnType::Villager,
                                    x: (x + i) as i32 % 16,
                                    y: height as i32 + 1,
                                    z: (z + i) as i32 % 16,
                                });
                            }
                            chunk.mob_spawns.push(MobSpawn {
                                mob_type: MobSpawnType::IronGolem,
                                x: x as i32,
                                y: height as i32 + 1,
                                z: z as i32,
                            });
                        }
                    }
                    
                    let dec_noise = self.terrain_noise.get([world_x as f64 * 0.5, world_z as f64 * 0.5]);
                    
                    // Procedural Village Layout (small houses)
                    let is_village_center = self.cave_noise.get([world_x * 0.02, world_z * 0.02]) > 0.4;
                    
                    if is_village_center && top_block == BlockType::Grass && dec_noise > 0.6 {
                        // Build a small 5x5 house
                        if x > 2 && x < CHUNK_SIZE_X - 3 && z > 2 && z < CHUNK_SIZE_Z - 3 {
                            for hx in 0..5 {
                                for hz in 0..5 {
                                    for hy in 1..=4 {
                                        // Walls
                                        if hx == 0 || hx == 4 || hz == 0 || hz == 4 {
                                            // Leave a door
                                            if !(hx == 2 && hz == 0 && hy <= 2) {
                                                chunk.set_block(x - 2 + hx, height + hy, z - 2 + hz, BlockType::Wood);
                                            }
                                        } else if hy == 4 {
                                            // Roof
                                            chunk.set_block(x - 2 + hx, height + hy, z - 2 + hz, BlockType::Wood);
                                        } else {
                                            // Inside
                                            if hx == 3 && hz == 3 && hy == 1 {
                                                chunk.set_block(x - 2 + hx, height + hy, z - 2 + hz, BlockType::Bed);
                                            } else {
                                                chunk.set_block(x - 2 + hx, height + hy, z - 2 + hz, BlockType::Air);
                                            }
                                        }
                                    }
                                }
                            }
                        }

                    } else if top_block == BlockType::Grass {
                        
                        // Add Pig, Zombie, Creeper
                        let mob_noise = self.biome_noise.get([world_x * 0.9, world_z * 0.9]);
                        if mob_noise > 0.99 {
                            chunk.mob_spawns.push(MobSpawn {
                                mob_type: MobSpawnType::Creeper,
                                x: world_x as i32,
                                y: height as i32 + 1,
                                z: world_z as i32,
                            });
                        } else if mob_noise > 0.97 {
                            chunk.mob_spawns.push(MobSpawn {
                                mob_type: MobSpawnType::Zombie,
                                x: world_x as i32,
                                y: height as i32 + 1,
                                z: world_z as i32,
                            });
                        } else if mob_noise < -0.97 {
                            chunk.mob_spawns.push(MobSpawn {
                                mob_type: MobSpawnType::Pig,
                                x: world_x as i32,
                                y: height as i32 + 1,
                                z: world_z as i32,
                            });
                        }

                        if dec_noise > 0.75 { // Tree
                        // Trunk
                        for h in 1..=4 {
                            chunk.set_block(x, height + h, z, BlockType::Wood);
                        }
                        // Leaves (simple cross)
                        if x > 0 && x < CHUNK_SIZE_X - 1 && z > 0 && z < CHUNK_SIZE_Z - 1 {
                            chunk.set_block(x, height + 5, z, BlockType::Leaves);
                            chunk.set_block(x - 1, height + 4, z, BlockType::Leaves);
                            chunk.set_block(x + 1, height + 4, z, BlockType::Leaves);
                            chunk.set_block(x, height + 4, z - 1, BlockType::Leaves);
                            chunk.set_block(x, height + 4, z + 1, BlockType::Leaves);
                        }
                        }
                    } else if top_block == BlockType::Sand && dec_noise > 0.8 { // Cactus
                        for h in 1..=3 {
                            chunk.set_block(x, height + h, z, BlockType::Cactus);
                        }
                    }
                }
            }
        }

        chunk
    }
}
