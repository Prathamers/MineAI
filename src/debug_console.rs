use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin};
use crate::time::{DayNightCycle, RenderSettings};
use crate::world::WorldMap;
use crate::mobs::{zombie::Zombie, creeper::Creeper, pig::Pig, ironolem::IronGolem, villagers::Villager};
use crate::player::PlayerController;
use std::collections::HashSet;

pub struct DebugConsolePlugin;

impl Plugin for DebugConsolePlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<EguiPlugin>() {
            app.add_plugins(EguiPlugin);
        }
        app.insert_resource(ConsoleState::default())
           .add_systems(Update, (toggle_console, render_console, handle_commands));
    }
}

#[derive(Resource)]
pub struct ConsoleState {
    pub is_open: bool,
    pub input_text: String,
    pub history: Vec<String>,
    pub commands_to_execute: Vec<String>,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            is_open: false,
            input_text: String::new(),
            history: Vec::new(),
            commands_to_execute: Vec::new(),
        }
    }
}

fn toggle_console(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<ConsoleState>,
) {
    if keys.just_pressed(KeyCode::Slash) || keys.just_pressed(KeyCode::Backquote) {
        state.is_open = !state.is_open;
        if state.is_open {
            state.input_text.clear();
        }
    }
}

fn render_console(
    mut contexts: EguiContexts,
    mut state: ResMut<ConsoleState>,
) {
    if !state.is_open {
        return;
    }

    egui::TopBottomPanel::top("debug_console").show(contexts.ctx_mut(), |ui| {
        ui.heading("Debug Console");
        
        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
            for log in &state.history {
                ui.label(log);
            }
        });

        let response = ui.add(
            egui::TextEdit::singleline(&mut state.input_text)
                .hint_text("Enter command (e.g. /time set day, /despawn all, /spawn village)")
                .desired_width(f32::INFINITY)
        );

        response.request_focus();

        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if !state.input_text.is_empty() {
                let cmd = state.input_text.clone();
                state.history.push(format!("> {}", cmd));
                state.commands_to_execute.push(cmd);
                state.input_text.clear();
            }
            // Keep focus after enter
            response.request_focus();
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn handle_commands(
    mut commands: Commands,
    mut state: ResMut<ConsoleState>,
    mut time_cycle: ResMut<DayNightCycle>,
    mut world_map: ResMut<WorldMap>,
    player_query: Query<&Transform, With<PlayerController>>,
    mob_query: Query<(Entity, Option<&Zombie>, Option<&Creeper>, Option<&Pig>, Option<&IronGolem>, Option<&Villager>)>,
) {
    let commands_to_run: Vec<String> = state.commands_to_execute.drain(..).collect();

    for cmd_str in commands_to_run {
        let parts: Vec<&str> = cmd_str.trim().split_whitespace().collect();
        if parts.is_empty() { continue; }
        
        let cmd = parts[0].trim_start_matches('/');

        match cmd {
            "time" => {
                if parts.len() >= 3 && parts[1] == "set" {
                    match parts[2] {
                        "day" => {
                            time_cycle.time_of_day = 0.2;
                            state.history.push("Time set to day.".to_string());
                        }
                        "night" => {
                            time_cycle.time_of_day = 0.8;
                            state.history.push("Time set to night.".to_string());
                        }
                        other => {
                            if let Ok(val) = other.parse::<f32>() {
                                time_cycle.time_of_day = val.clamp(0.0, 1.0);
                                state.history.push(format!("Time set to {}.", val));
                            } else {
                                state.history.push("Invalid time value. Use 'day', 'night', or a float 0.0-1.0.".to_string());
                            }
                        }
                    }
                } else {
                    state.history.push("Usage: /time set <day|night|value>".to_string());
                }
            }
            "despawn" => {
                if parts.len() >= 2 {
                    let target = parts[1];
                    let mut count = 0;
                    for (entity, z, c, p, i, v) in mob_query.iter() {
                        let match_found = match target {
                            "all" => true,
                            "zombie" => z.is_some(),
                            "creeper" => c.is_some(),
                            "pig" => p.is_some(),
                            "irongolem" => i.is_some(),
                            "villager" => v.is_some(),
                            _ => false,
                        };
                        if match_found {
                            commands.entity(entity).despawn();
                            count += 1;
                        }
                    }
                    if count > 0 {
                        state.history.push(format!("Despawned {} entity(s) matching '{}'.", count, target));
                    } else if target != "all" && target != "zombie" && target != "creeper" && target != "pig" && target != "irongolem" && target != "villager" {
                        state.history.push(format!("Unknown entity type '{}'. Valid: all, zombie, creeper, pig, irongolem, villager.", target));
                    } else {
                        state.history.push(format!("No entities of type '{}' found.", target));
                    }
                } else {
                    state.history.push("Usage: /despawn <all|zombie|creeper|pig|irongolem|villager>".to_string());
                }
            }
            "spawn" => {
                if parts.len() >= 2 && parts[1] == "village" {
                    if let Ok(player_transform) = player_query.get_single() {
                        let px = player_transform.translation.x.floor() as i32;
                        let py = player_transform.translation.y.floor() as i32;
                        let pz = player_transform.translation.z.floor() as i32;
                        
                        // Find ground level at player pos
                        let mut ground_y = py;
                        for y in (0..=py).rev() {
                            if world_map.get_block_global(px, y, pz) != crate::voxel::BlockType::Air {
                                ground_y = y + 1;
                                break;
                            }
                        }

                        // Spawn a basic 9x9 flat village around player
                        let mut updated_chunks = HashSet::new();

                        for dx in -4..=4 {
                            for dz in -4..=4 {
                                let bx = px + dx;
                                let bz = pz + dz;
                                
                                // Flatten ground
                                if let Some((c_ent, _)) = world_map.set_block_global(bx, ground_y - 1, bz, crate::voxel::BlockType::Planks) {
                                    updated_chunks.insert(c_ent);
                                }
                                // Clear air above
                                for y in 0..5 {
                                    if let Some((c_ent, _)) = world_map.set_block_global(bx, ground_y + y, bz, crate::voxel::BlockType::Air) {
                                        updated_chunks.insert(c_ent);
                                    }
                                }

                                // Build walls
                                if dx == -4 || dx == 4 || dz == -4 || dz == 4 {
                                    // Door gap
                                    if dx == 0 && dz == 4 {
                                        continue; 
                                    }
                                    for y in 0..3 {
                                        if let Some((c_ent, _)) = world_map.set_block_global(bx, ground_y + y, bz, crate::voxel::BlockType::Wood) {
                                            updated_chunks.insert(c_ent);
                                        }
                                    }
                                }

                                // Roof
                                if let Some((c_ent, _)) = world_map.set_block_global(bx, ground_y + 3, bz, crate::voxel::BlockType::Planks) {
                                    updated_chunks.insert(c_ent);
                                }
                            }
                        }

                        // Queue remesh tasks instead of doing it synchronously
                        for c_ent in updated_chunks {
                            world_map.chunk_updates_queue.insert(c_ent);
                        }
                        
                        state.history.push("Spawned village structure.".to_string());
                    } else {
                        state.history.push("Error: Player not found.".to_string());
                    }
                } else {
                    state.history.push("Usage: /spawn village".to_string());
                }
            }
            _ => {
                state.history.push(format!("Unknown command: {}", cmd));
            }
        }
    }
}
