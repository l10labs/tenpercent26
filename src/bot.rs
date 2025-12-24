use bevy::prelude::*;
use rand::Rng;

use crate::config;
use crate::game::GamePhase;
use crate::player::{CurrentSquare, IsBot};

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        bot_random_movement.run_if(in_state(GamePhase::Movement)),
    );
}

fn bot_random_movement(mut bots: Query<&mut CurrentSquare, With<IsBot>>) {
    let mut rng = rand::rng();

    for mut square in bots.iter_mut() {
        // Small chance to move each frame
        if rng.random_bool(config::BOT_MOVE_PROBABILITY) {
            square.0 = rng.random_range(0..config::NUM_SQUARES);
        }
    }
}
