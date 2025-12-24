//! UI Components - Reusable, composable UI building blocks
//!
//! Each component is a function that returns `impl Bundle`, following
//! the Bevy pattern for creating composable UI hierarchies.

mod brand;
mod button;
mod chip_block;
mod info_strip;
mod layout;
mod square;

pub use brand::*;
pub use button::*;
pub use chip_block::*;
pub use info_strip::*;
pub use layout::*;
pub use square::*;

use bevy::prelude::*;

// =============================================================================
// Marker Components - Used by systems to query specific UI elements
// =============================================================================

/// Marker for the player's chip count text in the game view
#[derive(Component)]
pub struct PlayerChipsText;

/// Marker for the timer text
#[derive(Component)]
pub struct TimerText;

/// Marker for the round display text
#[derive(Component)]
pub struct RoundText;

/// Marker for the phase display text
#[derive(Component)]
pub struct PhaseText;

/// Marker for a square node, storing its ID (0-3)
#[derive(Component)]
pub struct SquareNode(pub u8);

/// Marker for square's total chips text
#[derive(Component)]
pub struct SquareTotalText(pub u8);

/// Marker for square's percentage text
#[derive(Component)]
pub struct SquarePercentText(pub u8);

/// Marker for square's ID label
#[derive(Component)]
pub struct SquareIdText(pub u8);

/// Marker for square's accent bar
#[derive(Component)]
pub struct SquareAccentBar(pub u8);

/// Marker for player position indicator within a square
#[derive(Component)]
pub struct PlayerMarker(pub u8);

/// Tracks player's visual position for smooth movement animation
#[derive(Component)]
pub struct PlayerMarkerAnimation {
    pub current_square: u8,
    pub target_square: u8,
    pub progress: f32,
}

impl PlayerMarkerAnimation {
    pub fn new(square: u8) -> Self {
        Self {
            current_square: square,
            target_square: square,
            progress: 1.0,
        }
    }
}

/// Marker for key highlight effect on squares
#[derive(Component)]
pub struct KeyHighlight(#[allow(dead_code)] pub u8);

/// Component for the lock-in overlay flash
#[derive(Component)]
pub struct LockInOverlay;

/// Marker for the start button
#[derive(Component)]
pub struct StartButton;

/// Marker for the restart button
#[derive(Component)]
pub struct RestartButton;

/// Marker for wallet display text
#[derive(Component)]
pub struct WalletText;

/// Marker for footer text
#[derive(Component)]
pub struct FooterText;

#[allow(dead_code)]
#[derive(Component)]
pub struct FinalChipsText;

#[allow(dead_code)]
#[derive(Component)]
pub struct ResultText;

#[allow(dead_code)]
#[derive(Component)]
pub struct EntryCostText;
