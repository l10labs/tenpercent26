use bevy::{prelude::*, winit::WinitSettings};
use tenpercent26::{config, TenpercentPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "TenPercent".to_string(),
                resolution: (config::WINDOW_WIDTH, config::WINDOW_HEIGHT).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        // Limit to 60 FPS for smoother UI updates
        .insert_resource(WinitSettings {
            focused_mode: bevy::winit::UpdateMode::reactive_low_power(
                std::time::Duration::from_secs_f64(1.0 / 60.0),
            ),
            unfocused_mode: bevy::winit::UpdateMode::reactive_low_power(
                std::time::Duration::from_secs_f64(1.0 / 30.0),
            ),
        })
        .add_plugins(TenpercentPlugin)
        .run();
}
