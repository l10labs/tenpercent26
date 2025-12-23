use bevy::prelude::*;

/// Marker component for player entities
#[derive(Component)]
pub struct Player;

/// How many chips this player has
#[derive(Component)]
pub struct ChipStack(pub u32);

/// Which square the player is currently in (0-3)
#[derive(Component)]
pub struct CurrentSquare(pub u8);

/// Marker for AI players
#[derive(Component)]
pub struct IsBot;

/// Marker for human player
#[derive(Component)]
pub struct IsHuman;

/// Bundle for spawning a player
#[derive(Bundle)]
pub struct PlayerBundle {
    pub player: Player,
    pub chips: ChipStack,
    pub square: CurrentSquare,
}

impl PlayerBundle {
    pub fn new(starting_chips: u32, starting_square: u8) -> Self {
        Self {
            player: Player,
            chips: ChipStack(starting_chips),
            square: CurrentSquare(starting_square),
        }
    }
}

pub fn plugin(app: &mut App) {
    // Player systems will be added by game.rs since they depend on game state
    let _ = app;
}
