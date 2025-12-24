//! Brand component - The "GAME 10%" logo header

use bevy::prelude::*;

use crate::ui::theme::{self, font_size};

/// Brand header showing "GAME" over the main title
pub fn brand(title: &str) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            ..default()
        },
        children![
            brand_subtitle(),
            brand_title(title),
        ],
    )
}

fn brand_subtitle() -> impl Bundle {
    (
        Text::new("GAME"),
        TextFont {
            font_size: font_size::HEADING,
            ..default()
        },
        TextColor(theme::white()),
    )
}

fn brand_title(title: &str) -> impl Bundle {
    (
        Text::new(title),
        TextFont {
            font_size: font_size::TITLE,
            ..default()
        },
        TextColor(theme::black()),
    )
}
