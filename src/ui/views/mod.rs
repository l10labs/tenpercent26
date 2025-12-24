//! Views - Complete screen layouts composed from components

mod game;
mod game_over;
mod title;

pub use game::*;
pub use game_over::*;
pub use title::*;

use bevy::prelude::*;

// =============================================================================
// View Marker Components
// =============================================================================

/// Marker for the title screen view
#[derive(Component)]
pub struct TitleView;

/// Marker for the main game view
#[derive(Component)]
pub struct GameView;

/// Marker for the game over view
#[derive(Component)]
pub struct GameOverView;
