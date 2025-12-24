//! Square component - Game grid squares where players position themselves

use bevy::prelude::*;

use crate::animation::AnimatedValue;
use crate::config;
use crate::ui::components::{
    KeyHighlight, PlayerMarker, PlayerMarkerAnimation, SquareAccentBar, SquareIdText, SquareNode,
    SquarePercentText, SquareTotalText,
};
use crate::ui::theme::{self, font_size, spacing};

/// A single game square
pub fn game_square(square_id: u8) -> impl Bundle {
    (
        SquareNode(square_id),
        KeyHighlight(square_id),
        Node {
            flex_grow: 1.0,
            flex_basis: Val::Percent(50.0),
            min_height: Val::Px(config::SQUARE_MIN_SIZE),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Val::Px(spacing::MEDIUM)),
            position_type: PositionType::Relative,
            ..default()
        },
        BackgroundColor(theme::white()),
        children![
            square_accent_bar(square_id),
            square_id_label(square_id),
            square_total_text(square_id),
            square_percent_text(square_id),
            square_player_marker(square_id),
        ],
    )
}

/// Top accent bar on squares
fn square_accent_bar(square_id: u8) -> impl Bundle {
    (
        SquareAccentBar(square_id),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            height: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(theme::light_gray()),
    )
}

/// Square ID label in top-left corner
fn square_id_label(square_id: u8) -> impl Bundle {
    (
        SquareIdText(square_id),
        Text::new(format!("{:02}", square_id + 1)),
        TextFont {
            font_size: font_size::BODY,
            ..default()
        },
        TextColor(Color::srgb(0.8, 0.8, 0.8)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(15.0),
            left: Val::Px(15.0),
            ..default()
        },
    )
}

/// Total chips display (large number)
fn square_total_text(square_id: u8) -> impl Bundle {
    (
        SquareTotalText(square_id),
        AnimatedValue::new(0, 3000.0),
        Text::new("0"),
        TextFont {
            font_size: font_size::HERO,
            ..default()
        },
        TextColor(theme::black()),
    )
}

/// Percentage display
fn square_percent_text(square_id: u8) -> impl Bundle {
    (
        SquarePercentText(square_id),
        Text::new("0%"),
        TextFont {
            font_size: font_size::LABEL,
            ..default()
        },
        TextColor(theme::gray()),
        Node {
            margin: UiRect::top(Val::Px(10.0)),
            ..default()
        },
    )
}

/// Player position marker (dot)
fn square_player_marker(square_id: u8) -> impl Bundle {
    (
        PlayerMarker(square_id),
        PlayerMarkerAnimation::new(square_id),
        Node {
            width: Val::Px(16.0),
            height: Val::Px(16.0),
            margin: UiRect::top(Val::Px(8.0)),
            border: UiRect::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(Color::NONE),
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(8.0)),
    )
}
