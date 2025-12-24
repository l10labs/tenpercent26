//! Game over view - Results screen shown after a game ends

use bevy::prelude::*;

use crate::game::{CollectWinningsMessage, GameConfig, PlayerWallet};
use crate::ui::components::{
    brand, chip_block_static, content_container, footer_text, header_row, info_item, info_strip,
    restart_button, root_container,
};
use crate::ui::theme::format_number;
use crate::ui::views::GameOverView;
use crate::ui::FinalChipCount;

/// Spawn the complete game over view
pub fn spawn_game_over_view(
    mut commands: Commands,
    final_chips: Res<FinalChipCount>,
    wallet: Res<PlayerWallet>,
    config: Res<GameConfig>,
    mut collect_msg: MessageWriter<CollectWinningsMessage>,
) {
    let chips = final_chips.0;
    let entry_cost = config.entry_cost;

    // Collect winnings - add final chips back to wallet
    collect_msg.write(CollectWinningsMessage { final_chips: chips });

    // Calculate new wallet balance (after winnings added)
    let new_wallet = wallet.chips + chips;
    let can_afford_next = new_wallet >= entry_cost;

    let (result_text, is_loss) = if chips > entry_cost {
        (format!("+{}", format_number(chips - entry_cost)), false)
    } else if chips < entry_cost {
        (format!("-{}", format_number(entry_cost - chips)), true)
    } else {
        ("EVEN".to_string(), false)
    };

    commands.spawn((
        GameOverView,
        root_container(),
        children![
            (
                content_container(),
                children![
                    // Header with brand and new wallet
                    (
                        header_row(),
                        children![
                            brand("OVER"),
                            chip_block_static("YOUR STACK", new_wallet),
                        ],
                    ),
                    // Results strip
                    (
                        info_strip(),
                        children![
                            info_item("GAME RESULT", &format_number(chips), false, true),
                            info_item("PROFIT/LOSS", &result_text, is_loss, true),
                            info_item("NEXT ENTRY", &format_number(entry_cost), false, false),
                        ],
                    ),
                    // Play again button
                    restart_button(can_afford_next),
                    // Footer
                    footer_text("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                ],
            ),
        ],
    ));
}
