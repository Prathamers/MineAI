use crate::voxel::BlockType;

#[derive(Clone)]
pub struct Recipe {
    pub input: Vec<Option<BlockType>>, // 2x2 grid (4 slots)
    pub output: (BlockType, u32),
}

pub fn get_recipes() -> Vec<Recipe> {
    vec![
        // 1 Wood -> 4 Planks
        Recipe {
            input: vec![
                Some(BlockType::Wood), None,
                None, None,
            ],
            output: (BlockType::Planks, 4),
        },
        // 2 Planks -> 4 Sticks
        Recipe {
            input: vec![
                Some(BlockType::Planks), None,
                Some(BlockType::Planks), None,
            ],
            output: (BlockType::Stick, 4),
        },
        // 3 Planks, 2 Sticks -> 1 Wooden Pickaxe
        // Note: Our grid is 2x2, so we can't do normal pickaxe shape. Let's adapt it to 2x2.
        // Planks  Planks
        // Stick   Stick
        Recipe {
            input: vec![
                Some(BlockType::Planks), Some(BlockType::Planks),
                Some(BlockType::Stick), Some(BlockType::Stick),
            ],
            output: (BlockType::WoodenPickaxe, 1),
        },
    ]
}

pub fn check_recipe(grid: &[Option<BlockType>; 4]) -> Option<(BlockType, u32)> {
    let recipes = get_recipes();
    
    // Simple exact match (ignoring rotation/translation for now)
    for recipe in recipes {
        let mut matches = true;
        for i in 0..4 {
            if recipe.input[i] != grid[i] {
                matches = false;
                break;
            }
        }
        if matches {
            return Some(recipe.output);
        }
    }
    None
}
