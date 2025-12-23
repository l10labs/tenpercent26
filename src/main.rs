use bevy::prelude::*;
use tenpercent26::TenpercentPlugin;

fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(TenpercentPlugin)
        .run();
}
