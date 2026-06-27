use bevy::prelude::*;
use crate::voxel::BlockType;

pub const HOTBAR_SIZE: usize = 9;
pub const INVENTORY_SIZE: usize = 27;

#[derive(Component, Clone)]
pub struct Inventory {
    pub hotbar: [(Option<BlockType>, u32); HOTBAR_SIZE],
    pub selected_slot: usize,
    pub items: [(Option<BlockType>, u32); INVENTORY_SIZE],
    pub is_open: bool,
    pub crafting_grid: [(Option<BlockType>, u32); 4],
    pub held_item: (Option<BlockType>, u32),
}

impl Default for Inventory {
    fn default() -> Self {
        let mut inv = Self {
            hotbar: [(None, 0); HOTBAR_SIZE],
            selected_slot: 0,
            items: [(None, 0); INVENTORY_SIZE],
            is_open: false,
            crafting_grid: [(None, 0); 4],
            held_item: (None, 0),
        };
        // Give some starting items
        inv.hotbar[0] = (Some(BlockType::Dirt), 64);
        inv.hotbar[1] = (Some(BlockType::Stone), 64);
        inv.hotbar[2] = (Some(BlockType::Wood), 64);
        inv.hotbar[3] = (Some(BlockType::Sand), 64);
        inv
    }
}

impl Inventory {
    pub fn add_item(&mut self, block: BlockType, mut count: u32) -> u32 {
        // Try hotbar first
        for slot in self.hotbar.iter_mut() {
            if slot.0 == Some(block) && slot.1 < 64 {
                let space = 64 - slot.1;
                let add = space.min(count);
                slot.1 += add;
                count -= add;
                if count == 0 { return 0; }
            }
        }
        // Try inventory next
        for slot in self.items.iter_mut() {
            if slot.0 == Some(block) && slot.1 < 64 {
                let space = 64 - slot.1;
                let add = space.min(count);
                slot.1 += add;
                count -= add;
                if count == 0 { return 0; }
            }
        }
        // Empty hotbar slot
        for slot in self.hotbar.iter_mut() {
            if slot.0.is_none() {
                slot.0 = Some(block);
                let add = 64.min(count);
                slot.1 += add;
                count -= add;
                if count == 0 { return 0; }
            }
        }
        // Empty inventory slot
        for slot in self.items.iter_mut() {
            if slot.0.is_none() {
                slot.0 = Some(block);
                let add = 64.min(count);
                slot.1 += add;
                count -= add;
                if count == 0 { return 0; }
            }
        }
        count
    }

    pub fn get_selected_block(&self) -> Option<BlockType> {
        self.hotbar[self.selected_slot].0
    }

    pub fn consume_selected(&mut self) {
        let slot = &mut self.hotbar[self.selected_slot];
        if slot.1 > 0 {
            slot.1 -= 1;
            if slot.1 == 0 {
                slot.0 = None;
            }
        }
    }
}
