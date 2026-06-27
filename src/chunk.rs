use crate::voxel::BlockType;

pub const CHUNK_SIZE_X: usize = 16;
pub const CHUNK_SIZE_Y: usize = 256;
pub const CHUNK_SIZE_Z: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub enum MobSpawnType {
    Villager,
    IronGolem,
    Pig,
    Zombie,
    Creeper,
}

#[derive(Clone, Debug)]
pub struct MobSpawn {
    pub mob_type: MobSpawnType,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone)]
pub struct Chunk {
    pub blocks: Box<[BlockType; CHUNK_SIZE_X * CHUNK_SIZE_Y * CHUNK_SIZE_Z]>,
    pub mob_spawns: Vec<MobSpawn>,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            blocks: Box::new([BlockType::Air; CHUNK_SIZE_X * CHUNK_SIZE_Y * CHUNK_SIZE_Z]),
            mob_spawns: Vec::new(),
        }
    }

    #[inline]
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockType {
        if x >= CHUNK_SIZE_X || y >= CHUNK_SIZE_Y || z >= CHUNK_SIZE_Z {
            return BlockType::Air;
        }
        self.blocks[x + y * CHUNK_SIZE_X + z * CHUNK_SIZE_X * CHUNK_SIZE_Y]
    }

    #[inline]
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block: BlockType) {
        if x < CHUNK_SIZE_X && y < CHUNK_SIZE_Y && z < CHUNK_SIZE_Z {
            self.blocks[x + y * CHUNK_SIZE_X + z * CHUNK_SIZE_X * CHUNK_SIZE_Y] = block;
        }
    }
}
