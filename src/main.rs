mod chunk;
mod crafting;
mod generator;
mod inventory;
mod meshing;
mod mobs;
mod player;
mod waterplayer;
mod playergrounded;
mod time;
mod ui;
mod voxel;
mod world;
mod debug_console;

use bevy::prelude::*;
use bevy::window::CursorGrabMode;
use mobs::MobPlugin;
use player::PlayerPlugin;
use time::TimePlugin;
use ui::UiPlugin;
use world::{handle_chunk_tasks, spawn_chunks_system, WorldMap, spawn_remesh_tasks, handle_remesh_tasks};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "MineAI".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.5, 0.8, 1.0)))
        .add_plugins(PlayerPlugin)
        .add_plugins(TimePlugin)
        .add_plugins(MobPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(debug_console::DebugConsolePlugin)
        .init_resource::<WorldMap>()
        .add_systems(Update, (spawn_chunks_system, handle_chunk_tasks, spawn_remesh_tasks, handle_remesh_tasks, grab_mouse))
        .run();
}

fn grab_mouse(
    mut windows: Query<&mut Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    key: Res<ButtonInput<KeyCode>>,
    console_state: Option<Res<debug_console::ConsoleState>>,
) {
    let mut window = windows.single_mut();

    if let Some(state) = console_state {
        if state.is_open {
            window.cursor.visible = true;
            window.cursor.grab_mode = CursorGrabMode::None;
            return;
        }
    }

    if mouse.just_pressed(MouseButton::Left) {
        window.cursor.visible = false;
        window.cursor.grab_mode = CursorGrabMode::Locked;
    }

    if key.just_pressed(KeyCode::Escape) {
        window.cursor.visible = true;
        window.cursor.grab_mode = CursorGrabMode::None;
    }
}


