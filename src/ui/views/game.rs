//! Game view - The main gameplay screen

use bevy::prelude::*;

use crate::config;
use crate::ui::components::{
    action_bar, action_indicator, brand, chip_block_animated, content_container, footer_text,
    game_square, grid_container, grid_row, header_row, info_strip, phase_item, root_container,
    round_item, timer_item,
};
use crate::ui::views::GameView;

/// Spawn the complete game view
pub fn spawn_game_view(mut commands: Commands) {
    commands.spawn((
        GameView,
        root_container(),
        children![
            (
                content_container(),
                children![
                    // Header with brand and chips
                    (
                        header_row(),
                        children![
                            brand("10%"),
                            chip_block_animated("YOUR STACK", config::ENTRY_COST),
                        ],
                    ),
                    // Info strip with round, phase, timer
                    (
                        info_strip(),
                        children![
                            round_item("01/04", true),
                            phase_item("MOVE", true),
                            timer_item("02", false),
                        ],
                    ),
                    // Game grid
                    (
                        grid_container(),
                        children![
                            // Top row
                            (
                                grid_row(),
                                children![
                                    game_square(0),
                                    game_square(1),
                                ],
                            ),
                            // Bottom row
                            (
                                grid_row(),
                                children![
                                    game_square(2),
                                    game_square(3),
                                ],
                            ),
                        ],
                    ),
                    // Action bar
                    (
                        action_bar(),
                        children![
                            action_indicator("KEYS 1-4 TO MOVE", false),
                            action_indicator("MOVE TO SURVIVE", true),
                        ],
                    ),
                    // Footer
                    footer_text("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                ],
            ),
        ],
    ));
}
