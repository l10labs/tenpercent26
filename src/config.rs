//! Game configuration constants
//!
//! This module contains all configurable parameters for the TenPercent game.
//! Modify these constants to adjust game balance, difficulty, and behavior.

// =============================================================================
// Game Rules
// =============================================================================

/// Number of rounds per game
pub const NUM_ROUNDS: u32 = 4;

/// Total duration of each round in seconds
pub const ROUND_DURATION_SECS: f32 = 3.0;

/// Duration of movement phase in seconds (must be less than ROUND_DURATION_SECS)
pub const MOVEMENT_DURATION_SECS: f32 = 2.0;

/// Percentage of chips lost by players in the losing square (0.0 - 1.0)
pub const LOSS_PERCENTAGE: f32 = 0.10;

/// Number of squares in the game grid
pub const NUM_SQUARES: u8 = 4;

// =============================================================================
// Economy
// =============================================================================

/// Cost in chips to enter a game
pub const ENTRY_COST: u32 = 1_000;

/// Starting chips in player's wallet
pub const INITIAL_WALLET_CHIPS: u32 = 100_000;

// =============================================================================
// Bots
// =============================================================================

/// Number of AI bot players
pub const NUM_BOTS: u32 = 31;

/// Probability of a bot moving each frame (0.0 - 1.0)
/// At 60fps, 0.016 ≈ roughly once per second
pub const BOT_MOVE_PROBABILITY: f64 = 0.016;

// =============================================================================
// UI Timing
// =============================================================================

/// How often square sizes update (in seconds)
/// 0.25 = 4 updates per second
pub const SQUARE_SIZE_UPDATE_INTERVAL: f32 = 0.25;

// =============================================================================
// UI Layout
// =============================================================================

/// Window dimensions
pub const WINDOW_WIDTH: u32 = 700;
pub const WINDOW_HEIGHT: u32 = 800;

/// Container max width for brutalist layout
pub const CONTAINER_MAX_WIDTH: f32 = 650.0;

/// Grid container size in pixels
pub const GRID_SIZE: f32 = 600.0;

/// Minimum square size in pixels
pub const SQUARE_MIN_SIZE: f32 = 140.0;

/// Maximum bonus size added based on chip proportion
pub const SQUARE_SIZE_BONUS: f32 = 80.0;

/// Gap between elements
pub const GAP_SMALL: f32 = 4.0;
pub const GAP_MEDIUM: f32 = 20.0;

// =============================================================================
// Brutalist Color Palette
// =============================================================================

/// Primary accent color (orange-red) - #ff4400
pub const COLOR_PRIMARY: (f32, f32, f32) = (1.0, 0.267, 0.0);

/// Highlight color (yellow) - #ffee00
pub const COLOR_HIGHLIGHT: (f32, f32, f32) = (1.0, 0.933, 0.0);

/// Background black - #000
pub const COLOR_BLACK: (f32, f32, f32) = (0.0, 0.0, 0.0);

/// White - #fff
pub const COLOR_WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);

/// Gray text - #888
pub const COLOR_GRAY: (f32, f32, f32) = (0.533, 0.533, 0.533);

/// Dark gray - #666
pub const COLOR_DARK_GRAY: (f32, f32, f32) = (0.4, 0.4, 0.4);

/// Light gray (square accent bar) - #ddd
pub const COLOR_LIGHT_GRAY: (f32, f32, f32) = (0.867, 0.867, 0.867);

// =============================================================================
// Derived Values (computed from above constants)
// =============================================================================

/// Duration of results/locked phase in seconds
pub const RESULTS_DURATION_SECS: f32 = ROUND_DURATION_SECS - MOVEMENT_DURATION_SECS;
