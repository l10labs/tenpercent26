//! Info strip components - Status bar items showing game state

use bevy::prelude::*;

use crate::animation::CountdownAnimation;
use crate::ui::components::{PhaseText, RoundText, TimerText};
use crate::ui::theme::{self, font_size, spacing};

/// Container for a single info item
fn info_item_container(has_border: bool) -> impl Bundle {
    (
        Node {
            flex_grow: 1.0,
            padding: UiRect::axes(Val::Px(spacing::MEDIUM), Val::Px(15.0)),
            flex_direction: FlexDirection::Column,
            border: if has_border {
                UiRect::right(Val::Px(spacing::SMALL))
            } else {
                UiRect::ZERO
            },
            ..default()
        },
        BorderColor::all(theme::primary()),
    )
}

/// Label text for info items
fn info_label(label: &str) -> impl Bundle {
    (
        Text::new(label),
        TextFont {
            font_size: font_size::TINY,
            ..default()
        },
        TextColor(theme::dark_gray()),
    )
}

/// Value text for info items
fn info_value(value: &str, highlight: bool) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: font_size::INFO,
            ..default()
        },
        TextColor(if highlight { theme::primary() } else { theme::white() }),
    )
}

/// Static info item (e.g., entry cost)
pub fn info_item(label: &str, value: &str, highlight: bool, has_border: bool) -> impl Bundle {
    (
        info_item_container(has_border),
        children![
            info_label(label),
            info_value(value, highlight),
        ],
    )
}

/// Info item with a marker component for dynamic updates
pub fn info_item_dynamic<T: Component>(
    label: &str,
    value: &str,
    highlight: bool,
    has_border: bool,
    marker: T,
) -> impl Bundle {
    (
        info_item_container(has_border),
        children![
            info_label(label),
            (
                marker,
                Text::new(value),
                TextFont {
                    font_size: font_size::INFO,
                    ..default()
                },
                TextColor(if highlight { theme::primary() } else { theme::white() }),
            ),
        ],
    )
}

/// Round info item
pub fn round_item(value: &str, has_border: bool) -> impl Bundle {
    info_item_dynamic("ROUND", value, false, has_border, RoundText)
}

/// Phase info item
pub fn phase_item(value: &str, has_border: bool) -> impl Bundle {
    info_item_dynamic("PHASE", value, true, has_border, PhaseText)
}

/// Timer info item with countdown animation
pub fn timer_item(value: &str, has_border: bool) -> impl Bundle {
    (
        info_item_container(has_border),
        children![
            info_label("TIME"),
            (
                TimerText,
                CountdownAnimation::default(),
                Text::new(value),
                TextFont {
                    font_size: font_size::INFO,
                    ..default()
                },
                TextColor(theme::white()),
            ),
        ],
    )
}
