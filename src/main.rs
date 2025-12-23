use bevy::prelude::*;
use tenpercent26::TenpercentPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "TenPercent".to_string(),
                resolution: (800, 700).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(TenpercentPlugin)
        .run();
}
