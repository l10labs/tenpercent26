use bevy::prelude::*;
use tenpercent26::{config, TenpercentPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "TenPercent".to_string(),
                resolution: (config::WINDOW_WIDTH, config::WINDOW_HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(TenpercentPlugin)
        .run();
}
