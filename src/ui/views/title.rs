//! Title view - The start screen shown before a game begins

use bevy::prelude::*;

use crate::game::{GameConfig, PlayerWallet};
use crate::ui::components::{
    brand, chip_block_static, content_container, footer_text, header_row, info_item, info_strip,
    root_container, start_button,
};
use crate::ui::theme::format_number;
use crate::ui::views::TitleView;

/// Spawn the complete title view
pub fn spawn_title_view(mut commands: Commands, wallet: Res<PlayerWallet>, config: Res<GameConfig>) {
    let can_afford = wallet.chips >= config.entry_cost;

    commands.spawn((
        TitleView,
        root_container(),
        children![
            (
                content_container(),
                children![
                    // Header with brand and wallet
                    (
                        header_row(),
                        children![
                            brand("10%"),
                            chip_block_static("YOUR STACK", wallet.chips),
                        ],
                    ),
                    // Info strip
                    (
                        info_strip(),
                        children![
                            info_item("ENTRY COST", &format_number(config.entry_cost), false, true),
                            info_item("STATUS", if can_afford { "READY" } else { "BROKE" }, !can_afford, false),
                        ],
                    ),
                    // Start button
                    start_button(can_afford),
                    // Footer
                    footer_text("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                ],
            ),
        ],
    ));
}
