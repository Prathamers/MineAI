use bevy::prelude::*;
use crate::inventory::{Inventory, HOTBAR_SIZE, INVENTORY_SIZE};
use crate::voxel::BlockType;
use crate::player::PlayerController;
use crate::crafting;

#[derive(Component)]
pub struct HotbarUI;

#[derive(Component)]
pub struct HotbarSlotUI(pub usize);

#[derive(Component)]
pub struct InventoryUI;

#[derive(Component)]
pub struct InventorySlotUI(pub usize);

#[derive(Component)]
pub struct CraftingSlotUI(pub usize);

#[derive(Component)]
pub struct CraftingOutputUI;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui)
           .add_systems(Update, (update_hotbar_ui, toggle_inventory, update_inventory_ui, handle_inventory_clicks));
    }
}

fn setup_ui(mut commands: Commands) {
    // Crosshair
    commands.spawn(NodeBundle {
        style: Style {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
            ..default()
        },
        ..default()
    }).with_children(|parent| {
        parent.spawn(TextBundle::from_section(
            "+",
            TextStyle {
                font_size: 40.0,
                color: Color::WHITE,
                ..default()
            }
        ));
    });

    // Hotbar container
    commands.spawn((NodeBundle {
        style: Style {
            width: Val::Percent(100.0),
            height: Val::Px(60.0),
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ..default()
    }, HotbarUI)).with_children(|parent| {
        for i in 0..HOTBAR_SIZE {
            parent.spawn((ButtonBundle {
                style: Style {
                    width: Val::Px(50.0),
                    height: Val::Px(50.0),
                    margin: UiRect::all(Val::Px(2.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                background_color: Color::srgba(0.2, 0.2, 0.2, 0.8).into(),
                border_color: Color::BLACK.into(),
                ..default()
            }, HotbarSlotUI(i))).with_children(|slot_parent| {
                slot_parent.spawn(TextBundle::from_section(
                    "",
                    TextStyle { font_size: 20.0, color: Color::WHITE, ..default() }
                ));
            });
        }
    });

    // Inventory container (hidden by default)
    commands.spawn((NodeBundle {
        style: Style {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            display: Display::None,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        background_color: Color::srgba(0.0, 0.0, 0.0, 0.5).into(),
        ..default()
    }, InventoryUI)).with_children(|parent| {
        
        // Crafting Grid
        parent.spawn(NodeBundle {
            style: Style {
                width: Val::Px(200.0),
                height: Val::Px(100.0),
                margin: UiRect::bottom(Val::Px(20.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ..default()
        }).with_children(|crafting_parent| {
            // 2x2 grid
            crafting_parent.spawn(NodeBundle {
                style: Style {
                    display: Display::Grid,
                    grid_template_columns: vec![GridTrack::px(50.0), GridTrack::px(50.0)],
                    grid_template_rows: vec![GridTrack::px(50.0), GridTrack::px(50.0)],
                    ..default()
                },
                ..default()
            }).with_children(|grid| {
                for i in 0..4 {
                    grid.spawn((ButtonBundle {
                        style: Style {
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            margin: UiRect::all(Val::Px(2.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        background_color: Color::srgba(0.3, 0.3, 0.3, 0.9).into(),
                        border_color: Color::BLACK.into(),
                        ..default()
                    }, CraftingSlotUI(i))).with_children(|slot_parent| {
                        slot_parent.spawn(TextBundle::from_section("", TextStyle { font_size: 20.0, color: Color::WHITE, ..default() }));
                    });
                }
            });

            // Arrow
            crafting_parent.spawn(TextBundle::from_section(" -> ", TextStyle { font_size: 30.0, color: Color::WHITE, ..default() }));

            // Output
            crafting_parent.spawn((ButtonBundle {
                style: Style {
                    width: Val::Px(50.0),
                    height: Val::Px(50.0),
                    margin: UiRect::all(Val::Px(2.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                background_color: Color::srgba(0.4, 0.4, 0.4, 0.9).into(),
                border_color: Color::BLACK.into(),
                ..default()
            }, CraftingOutputUI)).with_children(|slot_parent| {
                slot_parent.spawn(TextBundle::from_section("", TextStyle { font_size: 20.0, color: Color::WHITE, ..default() }));
            });
        });

        // Main Inventory Grid (3x9)
        parent.spawn(NodeBundle {
            style: Style {
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(50.0); 9],
                grid_template_rows: vec![GridTrack::px(50.0); 3],
                ..default()
            },
            ..default()
        }).with_children(|grid| {
            for i in 0..INVENTORY_SIZE {
                grid.spawn((ButtonBundle {
                    style: Style {
                        width: Val::Px(46.0),
                        height: Val::Px(46.0),
                        margin: UiRect::all(Val::Px(2.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    background_color: Color::srgba(0.2, 0.2, 0.2, 0.9).into(),
                    border_color: Color::BLACK.into(),
                    ..default()
                }, InventorySlotUI(i))).with_children(|slot_parent| {
                    slot_parent.spawn(TextBundle::from_section("", TextStyle { font_size: 20.0, color: Color::WHITE, ..default() }));
                });
            }
        });
    });
}

fn toggle_inventory(
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Inventory, With<PlayerController>>,
    mut ui_query: Query<&mut Style, With<InventoryUI>>,
) {
    if keys.just_pressed(KeyCode::KeyE) {
        if let Ok(mut inv) = query.get_single_mut() {
            inv.is_open = !inv.is_open;
            if let Ok(mut style) = ui_query.get_single_mut() {
                if inv.is_open {
                    style.display = Display::Flex;
                } else {
                    style.display = Display::None;
                }
            }
        }
    }
}

fn update_hotbar_ui(
    inventory_query: Query<&Inventory, With<PlayerController>>,
    mut slot_query: Query<(&HotbarSlotUI, &mut BorderColor, &mut BackgroundColor, &Children)>,
    mut text_query: Query<&mut Text>,
) {
    let inventory = if let Ok(i) = inventory_query.get_single() { i } else { return; };

    for (slot_ui, mut border, mut bg, children) in slot_query.iter_mut() {
        let i = slot_ui.0;
        let (block, count) = inventory.hotbar[i];

        if inventory.selected_slot == i {
            *border = Color::WHITE.into();
        } else {
            *border = Color::BLACK.into();
        }

        if let Some(b) = block {
            *bg = block_color(b).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) {
                    text.sections[0].value = format!("{}", count);
                }
            }
        } else {
            *bg = Color::srgba(0.2, 0.2, 0.2, 0.8).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) {
                    text.sections[0].value = "".to_string();
                }
            }
        }
    }
}

fn update_inventory_ui(
    inventory_query: Query<&Inventory, With<PlayerController>>,
    mut slot_query: Query<(&InventorySlotUI, &mut BackgroundColor, &Children)>,
    mut craft_in_query: Query<(&CraftingSlotUI, &mut BackgroundColor, &Children), Without<InventorySlotUI>>,
    mut craft_out_query: Query<(&CraftingOutputUI, &mut BackgroundColor, &Children), (Without<InventorySlotUI>, Without<CraftingSlotUI>)>,
    mut text_query: Query<&mut Text>,
) {
    let inventory = if let Ok(i) = inventory_query.get_single() { i } else { return; };
    if !inventory.is_open { return; }

    for (slot_ui, mut bg, children) in slot_query.iter_mut() {
        let i = slot_ui.0;
        let (block, count) = inventory.items[i];
        if let Some(b) = block {
            *bg = block_color(b).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = format!("{}", count); }
            }
        } else {
            *bg = Color::srgba(0.2, 0.2, 0.2, 0.9).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = "".to_string(); }
            }
        }
    }

    for (slot_ui, mut bg, children) in craft_in_query.iter_mut() {
        let i = slot_ui.0;
        let (block, count) = inventory.crafting_grid[i];
        if let Some(b) = block {
            *bg = block_color(b).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = format!("{}", count); }
            }
        } else {
            *bg = Color::srgba(0.3, 0.3, 0.3, 0.9).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = "".to_string(); }
            }
        }
    }

    let craft_grid = [
        inventory.crafting_grid[0].0,
        inventory.crafting_grid[1].0,
        inventory.crafting_grid[2].0,
        inventory.crafting_grid[3].0,
    ];
    if let Some((out_block, out_count)) = crafting::check_recipe(&craft_grid) {
        for (_, mut bg, children) in craft_out_query.iter_mut() {
            *bg = block_color(out_block).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = format!("{}", out_count); }
            }
        }
    } else {
        for (_, mut bg, children) in craft_out_query.iter_mut() {
            *bg = Color::srgba(0.4, 0.4, 0.4, 0.9).into();
            if let Some(child) = children.first() {
                if let Ok(mut text) = text_query.get_mut(*child) { text.sections[0].value = "".to_string(); }
            }
        }
    }
}

// Simple logic: if you click a slot, it swaps with the mouse's held item.
// Since we don't have a cursor item easily, we'll just track it in Inventory.
fn handle_inventory_clicks(
    mut interaction_query: Query<(&Interaction, Option<&HotbarSlotUI>, Option<&InventorySlotUI>, Option<&CraftingSlotUI>, Option<&CraftingOutputUI>), (Changed<Interaction>, With<Button>)>,
    mut inventory_query: Query<&mut Inventory, With<PlayerController>>,
) {
    let mut inventory = if let Ok(i) = inventory_query.get_single_mut() { i } else { return; };
    if !inventory.is_open { return; }

    for (interaction, hotbar, inv, craft_in, craft_out) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            if let Some(h) = hotbar {
                let temp = inventory.hotbar[h.0];
                inventory.hotbar[h.0] = inventory.held_item;
                inventory.held_item = temp;
            } else if let Some(i) = inv {
                let temp = inventory.items[i.0];
                inventory.items[i.0] = inventory.held_item;
                inventory.held_item = temp;
            } else if let Some(c) = craft_in {
                let temp = inventory.crafting_grid[c.0];
                inventory.crafting_grid[c.0] = inventory.held_item;
                inventory.held_item = temp;
            } else if craft_out.is_some() {
                let craft_grid = [
                    inventory.crafting_grid[0].0,
                    inventory.crafting_grid[1].0,
                    inventory.crafting_grid[2].0,
                    inventory.crafting_grid[3].0,
                ];
                if let Some((out_block, out_count)) = crafting::check_recipe(&craft_grid) {
                    // Only pick up if hand is empty or matches output
                    if inventory.held_item.0.is_none() {
                        inventory.held_item = (Some(out_block), out_count);
                        // Consume 1 from each input
                        for i in 0..4 {
                            if inventory.crafting_grid[i].1 > 0 {
                                inventory.crafting_grid[i].1 -= 1;
                                if inventory.crafting_grid[i].1 == 0 {
                                    inventory.crafting_grid[i].0 = None;
                                }
                            }
                        }
                    } else if inventory.held_item.0 == Some(out_block) {
                        inventory.held_item.1 += out_count;
                        for i in 0..4 {
                            if inventory.crafting_grid[i].1 > 0 {
                                inventory.crafting_grid[i].1 -= 1;
                                if inventory.crafting_grid[i].1 == 0 {
                                    inventory.crafting_grid[i].0 = None;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn block_color(block: BlockType) -> Color {
    match block {
        BlockType::Grass => Color::srgb(0.25, 0.75, 0.15),
        BlockType::Dirt => Color::srgb(0.55, 0.35, 0.15),
        BlockType::Stone => Color::srgb(0.55, 0.55, 0.58),
        BlockType::Sand => Color::srgb(0.92, 0.87, 0.55),
        BlockType::Wood => Color::srgb(0.45, 0.28, 0.08),
        BlockType::Leaves => Color::srgb(0.15, 0.55, 0.12),
        BlockType::Water => Color::srgba(0.15, 0.45, 0.85, 0.5),
        BlockType::Snow => Color::srgb(0.95, 0.97, 1.0),
        BlockType::Cactus => Color::srgb(0.2, 0.65, 0.18),
        BlockType::CoalOre => Color::srgb(0.2, 0.2, 0.2),
        BlockType::IronOre => Color::srgb(0.72, 0.58, 0.45),
        BlockType::DiamondOre => Color::srgb(0.3, 0.85, 0.95),
        BlockType::Planks => Color::srgb(0.65, 0.48, 0.28),
        BlockType::Stick => Color::srgb(0.45, 0.28, 0.08),
        BlockType::WoodenPickaxe => Color::srgb(0.55, 0.38, 0.18),
        BlockType::Bed => Color::srgb(0.8, 0.1, 0.1),
        _ => Color::WHITE,
    }
}
