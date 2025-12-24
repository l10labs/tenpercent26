use bevy::prelude::*;

mod animation;
mod bot;
pub mod config;
mod game;
pub mod player;
mod square;
mod ui;

pub struct TenpercentPlugin;

impl Plugin for TenpercentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            animation::plugin,
            game::plugin,
            player::plugin,
            square::plugin,
            bot::plugin,
            ui::plugin,
        ));
    }
}
