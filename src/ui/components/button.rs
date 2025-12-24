//! Button components - Interactive buttons and action indicators

use bevy::prelude::*;

use crate::ui::components::{FooterText, RestartButton, StartButton};
use crate::ui::theme::{self, font_size, spacing};

/// Primary action button (highlighted)
pub fn primary_button<T: Component>(marker: T, label: &str, enabled: bool) -> impl Bundle {
    let (bg_color, text_color) = if enabled {
        (theme::highlight(), theme::black())
    } else {
        (theme::black(), theme::gray())
    };

    (
        marker,
        Button,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(spacing::MEDIUM)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(bg_color),
        children![
            button_text(label, text_color),
        ],
    )
}

/// Start game button
pub fn start_button(can_afford: bool) -> impl Bundle {
    let label = if can_afford { "START GAME" } else { "INSUFFICIENT FUNDS" };
    primary_button(StartButton, label, can_afford)
}

/// Restart/play again button
pub fn restart_button(can_afford: bool) -> impl Bundle {
    let label = if can_afford { "PLAY AGAIN" } else { "INSUFFICIENT FUNDS" };
    primary_button(RestartButton, label, can_afford)
}

/// Action indicator (non-interactive visual button)
pub fn action_indicator(label: &str, highlighted: bool) -> impl Bundle {
    let (bg_color, text_color) = if highlighted {
        (theme::highlight(), theme::black())
    } else {
        (theme::black(), theme::white())
    };

    (
        Node {
            flex_grow: 1.0,
            padding: UiRect::all(Val::Px(spacing::MEDIUM)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(bg_color),
        children![
            button_text(label, text_color),
        ],
    )
}

fn button_text(label: &str, color: Color) -> impl Bundle {
    (
        Text::new(label),
        TextFont {
            font_size: font_size::BODY,
            ..default()
        },
        TextColor(color),
    )
}

/// Footer tagline text
pub fn footer_text(text: &str) -> impl Bundle {
    (
        FooterText,
        Text::new(text),
        TextFont {
            font_size: font_size::SMALL,
            ..default()
        },
        TextColor(theme::black()),
        Node {
            margin: UiRect::top(Val::Px(spacing::MEDIUM)),
            align_self: AlignSelf::Center,
            ..default()
        },
    )
}
