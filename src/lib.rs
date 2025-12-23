use bevy::prelude::*;

mod player;

pub struct TenpercentPlugin;
impl Plugin for TenpercentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(player::plugin);
    }
}
