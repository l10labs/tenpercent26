//! Layout components - Container and structural elements

use bevy::prelude::*;

use crate::config;
use crate::ui::theme;

/// Full-screen root container with centered content
pub fn root_container() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Val::Px(theme::spacing::MEDIUM)),
            ..default()
        },
        BackgroundColor(theme::primary()),
    )
}

/// Max-width content container
pub fn content_container() -> impl Bundle {
    Node {
        max_width: Val::Px(config::CONTAINER_MAX_WIDTH),
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

/// Header row with space-between alignment
pub fn header_row() -> impl Bundle {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::End,
        margin: UiRect::bottom(Val::Px(theme::spacing::MEDIUM)),
        ..default()
    }
}

/// Black strip container for info items
pub fn info_strip() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            margin: UiRect::bottom(Val::Px(theme::spacing::SMALL)),
            ..default()
        },
        BackgroundColor(theme::black()),
    )
}

/// Grid container for game squares
pub fn grid_container() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(theme::spacing::SMALL)),
            row_gap: Val::Px(theme::spacing::SMALL),
            ..default()
        },
        BackgroundColor(theme::black()),
    )
}

/// Row within the grid
pub fn grid_row() -> impl Bundle {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(theme::spacing::SMALL),
        ..default()
    }
}

/// Action bar at bottom of game view
pub fn action_bar() -> impl Bundle {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        margin: UiRect::top(Val::Px(theme::spacing::SMALL)),
        column_gap: Val::Px(theme::spacing::SMALL),
        ..default()
    }
}
