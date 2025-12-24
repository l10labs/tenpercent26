//! Chip block component - Displays player's chip stack

use bevy::prelude::*;

use crate::animation::AnimatedValue;
use crate::ui::components::{PlayerChipsText, WalletText};
use crate::ui::theme::{self, font_size, format_number, spacing};

/// Static chip display block (for title/game over screens)
pub fn chip_block_static(label: &str, value: u32) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(Val::Px(spacing::LARGE), Val::Px(spacing::MEDIUM)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::End,
            ..default()
        },
        BackgroundColor(theme::black()),
        children![
            chip_label(label),
            chip_value_static(value),
        ],
    )
}

/// Animated chip display block (for game view)
pub fn chip_block_animated(label: &str, initial_value: u32) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(Val::Px(spacing::LARGE), Val::Px(spacing::MEDIUM)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::End,
            ..default()
        },
        BackgroundColor(theme::black()),
        children![
            chip_label(label),
            chip_value_animated(initial_value),
        ],
    )
}

fn chip_label(label: &str) -> impl Bundle {
    (
        Text::new(label),
        TextFont {
            font_size: font_size::TINY,
            ..default()
        },
        TextColor(theme::gray()),
    )
}

fn chip_value_static(value: u32) -> impl Bundle {
    (
        WalletText,
        Text::new(format_number(value)),
        TextFont {
            font_size: font_size::DISPLAY,
            ..default()
        },
        TextColor(theme::white()),
    )
}

fn chip_value_animated(initial_value: u32) -> impl Bundle {
    (
        PlayerChipsText,
        AnimatedValue::new(initial_value, 2000.0),
        Text::new(format_number(initial_value)),
        TextFont {
            font_size: font_size::DISPLAY,
            ..default()
        },
        TextColor(theme::white()),
    )
}
