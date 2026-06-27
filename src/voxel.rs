#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockType {
    #[default]
    Air,
    Dirt,
    Grass,
    Stone,
    Sand,
    Wood,
    Leaves,
    Water,
    Snow,
    Cactus,
    CoalOre,
    IronOre,
    DiamondOre,
    Planks,
    Stick,
    WoodenPickaxe,
    Bed,
}

impl BlockType {
    pub fn is_transparent(&self) -> bool {
        match self {
            BlockType::Air | BlockType::Water | BlockType::Leaves | BlockType::Cactus | BlockType::Bed => true,
            _ => false,
        }
    }

    pub fn is_solid(&self) -> bool {
        match self {
            BlockType::Air | BlockType::Water | BlockType::Stick | BlockType::WoodenPickaxe => false,
            _ => true,
        }
    }
}
