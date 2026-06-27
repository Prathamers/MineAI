use bevy::prelude::*;
use std::f32::consts::PI;

pub struct TimePlugin;

impl Plugin for TimePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DayNightCycle {
            time_of_day: 0.15, // Start at morning
            speed: 0.003,      // Slower cycle (approx 16 mins for a full day/night)
        })
        .insert_resource(RenderSettings {
            mode: LightingMode::Minecraft,
        })
        .add_systems(Startup, setup_sun)
        .add_systems(Update, (update_day_night_cycle, toggle_lighting_mode));
    }
}

#[derive(Resource)]
pub struct DayNightCycle {
    pub time_of_day: f32,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingMode {
    PBR,       // Vibrant PBR with directional sun, shadows, specular
    Minecraft, // Flat ambient-only, classic Minecraft look
}

#[derive(Resource)]
pub struct RenderSettings {
    pub mode: LightingMode,
}

#[derive(Component)]
pub struct Sun;

fn setup_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                illuminance: 0.0,
                shadows_enabled: false,
                color: Color::srgb(1.0, 0.98, 0.9), // Warm sunlight
                ..default()
            },
            transform: Transform::from_rotation(Quat::from_rotation_x(-PI / 4.0)),
            ..default()
        },
        Sun,
    ));
    
    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::srgb(1.0, 1.0, 1.0),
        brightness: 800.0,
    });
}

fn toggle_lighting_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<RenderSettings>,
    mut sun_query: Query<&mut DirectionalLight, With<Sun>>,
    mut ambient_light: ResMut<AmbientLight>,
) {
    if keys.just_pressed(KeyCode::F5) {
        settings.mode = match settings.mode {
            LightingMode::PBR => LightingMode::Minecraft,
            LightingMode::Minecraft => LightingMode::PBR,
        };

        match settings.mode {
            LightingMode::Minecraft => {
                // Flat Minecraft-style: kill directional, boost ambient to flat
                for mut light in sun_query.iter_mut() {
                    light.illuminance = 0.0;
                    light.shadows_enabled = false;
                }
                ambient_light.brightness = 800.0;
                ambient_light.color = Color::srgb(1.0, 1.0, 1.0);
            }
            LightingMode::PBR => {
                // Restore PBR: turn directional back on, reduce ambient
                for mut light in sun_query.iter_mut() {
                    light.illuminance = 12000.0;
                    light.shadows_enabled = true;
                }
                ambient_light.brightness = 150.0;
            }
        }
    }
}

fn update_day_night_cycle(
    time: Res<Time>,
    mut cycle: ResMut<DayNightCycle>,
    settings: Res<RenderSettings>,
    mut sun_query: Query<(&mut Transform, &mut DirectionalLight), With<Sun>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient_light: ResMut<AmbientLight>,
) {
    cycle.time_of_day += cycle.speed * time.delta_seconds();
    if cycle.time_of_day >= 1.0 {
        cycle.time_of_day -= 1.0;
    }

    let angle = cycle.time_of_day * PI * 2.0;
    let height = angle.sin(); // -1 to 1, positive = daytime

    // Always update sky color regardless of mode
    let sky_color = if height > 0.1 {
        // Day sky - vibrant blue with warm tint near horizon
        let t = height.clamp(0.0, 1.0);
        Color::srgb(
            0.45 * t + 0.05,
            0.72 * t + 0.05,
            0.95 * t + 0.1,
        )
    } else if height > -0.1 {
        // Sunrise/sunset - warm orange/pink
        let t = (height + 0.1) / 0.2; // 0 to 1 during transition
        Color::srgb(
            0.8 * (1.0 - t) + 0.45 * t,
            0.3 * (1.0 - t) + 0.72 * t,
            0.2 * (1.0 - t) + 0.95 * t,
        )
    } else {
        // Night sky - deep dark blue
        Color::srgb(0.02, 0.02, 0.08)
    };
    clear_color.0 = sky_color;

    // Rotate sun around Z-axis
    for (mut transform, mut light) in sun_query.iter_mut() {
        transform.rotation = Quat::from_rotation_z(angle) * Quat::from_rotation_x(-PI / 4.0);
        
        if settings.mode == LightingMode::PBR {
            if height > 0.0 {
                // Daytime - warm sunlight
                let intensity = height.powf(0.5); // Softer curve
                light.illuminance = intensity * 15000.0;
                light.color = Color::srgb(1.0, 0.95 + 0.05 * height, 0.85 + 0.15 * height);
                ambient_light.brightness = 100.0 + intensity * 200.0;
            } else {
                // Nighttime - moonlight
                light.illuminance = 500.0;
                light.color = Color::srgb(0.6, 0.7, 0.9); // Cool moonlight tint
                ambient_light.brightness = 40.0;
            }
        } else {
            // Minecraft mode - only ambient changes to simulate day/night
            if height > 0.0 {
                let intensity = height.powf(0.2); // Stay bright longer
                ambient_light.brightness = 100.0 + intensity * 700.0;
            } else {
                ambient_light.brightness = 100.0; // Dark flat ambient at night
            }
        }
    }
}
