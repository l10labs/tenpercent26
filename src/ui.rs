use bevy::prelude::*;

use crate::animation::{
    AnimatedValue, CountdownAnimation, DangerState, FlashEffect, GlowEffect,
    ShakeEffect, get_timer_color, lerp_color,
};
use crate::config;
use crate::game::{
    CollectWinningsMessage, CurrentRound, GameConfig, GamePhase, PhaseTimer, PlayerWallet,
    StartGameMessage,
};
use crate::player::{ChipStack, CurrentSquare, IsHuman, Player};
use crate::square::{Square, TotalChips};

// =============================================================================
// Brutalist Color Helpers
// =============================================================================

fn color_primary() -> Color {
    Color::srgb(config::COLOR_PRIMARY.0, config::COLOR_PRIMARY.1, config::COLOR_PRIMARY.2)
}

fn color_highlight() -> Color {
    Color::srgb(config::COLOR_HIGHLIGHT.0, config::COLOR_HIGHLIGHT.1, config::COLOR_HIGHLIGHT.2)
}

fn color_black() -> Color {
    Color::srgb(config::COLOR_BLACK.0, config::COLOR_BLACK.1, config::COLOR_BLACK.2)
}

fn color_white() -> Color {
    Color::srgb(config::COLOR_WHITE.0, config::COLOR_WHITE.1, config::COLOR_WHITE.2)
}

fn color_gray() -> Color {
    Color::srgb(config::COLOR_GRAY.0, config::COLOR_GRAY.1, config::COLOR_GRAY.2)
}

fn color_dark_gray() -> Color {
    Color::srgb(config::COLOR_DARK_GRAY.0, config::COLOR_DARK_GRAY.1, config::COLOR_DARK_GRAY.2)
}

fn color_light_gray() -> Color {
    Color::srgb(config::COLOR_LIGHT_GRAY.0, config::COLOR_LIGHT_GRAY.1, config::COLOR_LIGHT_GRAY.2)
}

// =============================================================================
// View State
// =============================================================================

/// The current UI view/screen
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ViewState {
    #[default]
    Title,
    Game,
    GameOver,
}

// =============================================================================
// View Marker Components
// =============================================================================

#[derive(Component)]
struct TitleView;

#[derive(Component)]
struct GameView;

#[derive(Component)]
struct GameOverView;

// =============================================================================
// UI Components
// =============================================================================

#[derive(Component)]
struct PlayerChipsText;

#[derive(Component)]
struct TimerText;

#[derive(Component)]
struct RoundText;

#[derive(Component)]
struct PhaseText;

#[derive(Component)]
struct SquareNode(u8);

#[derive(Component)]
struct SquareTotalText(u8);

#[derive(Component)]
struct SquarePercentText(u8);

#[derive(Component)]
struct SquareIdText(u8);

#[derive(Component)]
struct SquareAccentBar(u8);

#[derive(Component)]
struct PlayerMarker(u8);

/// Tracks player's visual position for smooth movement animation
#[derive(Component)]
struct PlayerMarkerAnimation {
    current_square: u8,
    target_square: u8,
    progress: f32,
}

impl PlayerMarkerAnimation {
    fn new(square: u8) -> Self {
        Self {
            current_square: square,
            target_square: square,
            progress: 1.0,
        }
    }
}

/// Component for the lock-in overlay flash
#[derive(Component)]
struct LockInOverlay;

/// Component for key highlight effect
#[derive(Component)]
struct KeyHighlight(#[allow(dead_code)] u8);

/// Stores the last pressed key for highlight effect
#[derive(Resource, Default)]
struct LastKeyPress {
    square: Option<u8>,
    timer: f32,
}

#[derive(Component)]
struct StartButton;

#[derive(Component)]
struct RestartButton;

#[allow(dead_code)]
#[derive(Component)]
struct FinalChipsText;

#[allow(dead_code)]
#[derive(Component)]
struct ResultText;

#[derive(Component)]
struct WalletText;

#[allow(dead_code)]
#[derive(Component)]
struct EntryCostText;

#[derive(Component)]
struct FooterText;

// =============================================================================
// Resources
// =============================================================================

/// Timer for fixed-rate square size updates
#[derive(Resource)]
struct SquareSizeUpdateTimer(Timer);

impl Default for SquareSizeUpdateTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            config::SQUARE_SIZE_UPDATE_INTERVAL,
            TimerMode::Repeating,
        ))
    }
}

/// Stores final chip count for game over screen
#[derive(Resource, Default)]
struct FinalChipCount(u32);

// =============================================================================
// Plugin
// =============================================================================

pub fn plugin(app: &mut App) {
    app.init_state::<ViewState>()
        .init_resource::<SquareSizeUpdateTimer>()
        .init_resource::<FinalChipCount>()
        .init_resource::<LastKeyPress>()
        .add_systems(Startup, setup_camera)
        // Title view
        .add_systems(OnEnter(ViewState::Title), spawn_title_view)
        .add_systems(OnExit(ViewState::Title), despawn_view::<TitleView>)
        .add_systems(Update, handle_start_button.run_if(in_state(ViewState::Title)))
        // Game view
        .add_systems(OnEnter(ViewState::Game), spawn_game_view)
        .add_systems(OnExit(ViewState::Game), despawn_view::<GameView>)
        .add_systems(
            Update,
            (
                update_player_chips_display,
                update_timer_display,
                update_timer_animation,
                update_round_display,
                update_phase_display,
                update_square_displays,
                update_square_sizes,
                update_danger_indicator,
                update_square_danger_visuals,
                update_player_marker_animation,
                update_key_highlights,
                handle_keyboard_input,
            )
                .run_if(in_state(ViewState::Game)),
        )
        // Game over view
        .add_systems(OnEnter(ViewState::GameOver), spawn_game_over_view)
        .add_systems(OnExit(ViewState::GameOver), despawn_view::<GameOverView>)
        .add_systems(Update, handle_restart_button.run_if(in_state(ViewState::GameOver)))
        // View state transitions based on game phase
        .add_systems(Update, sync_view_with_game_phase)
        // Reset chips on new game
        .add_systems(OnEnter(GamePhase::Movement), reset_player_chips_on_restart)
        // Capture final chips before transitioning to game over
        .add_systems(OnEnter(GamePhase::GameOver), capture_final_chips)
        // Lock-in flash effect
        .add_systems(OnEnter(GamePhase::Locked), spawn_lock_in_effect)
        .add_systems(Update, update_lock_in_effect.run_if(in_state(GamePhase::Locked)))
        .add_systems(Update, update_lock_in_effect.run_if(in_state(GamePhase::Results)))
        // Results phase effects
        .add_systems(OnEnter(GamePhase::Results), trigger_results_effects)
        // Apply visual effects to squares
        .add_systems(Update, apply_square_effects.run_if(in_state(ViewState::Game)));
}

// =============================================================================
// Setup
// =============================================================================

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Generic system to despawn a view and all its children
fn despawn_view<T: Component>(
    mut commands: Commands, 
    query: Query<Entity, With<T>>,
    children_query: Query<&Children>,
) {
    for entity in query.iter() {
        despawn_with_children(&mut commands, entity, &children_query);
    }
}

fn despawn_with_children(commands: &mut Commands, entity: Entity, children_query: &Query<&Children>) {
    if let Ok(children) = children_query.get(entity) {
        for child in children.iter() {
            despawn_with_children(commands, child, children_query);
        }
    }
    commands.entity(entity).despawn();
}

// =============================================================================
// View State Sync
// =============================================================================

fn sync_view_with_game_phase(
    game_phase: Res<State<GamePhase>>,
    view_state: Res<State<ViewState>>,
    mut next_view: ResMut<NextState<ViewState>>,
) {
    let target_view = match game_phase.get() {
        GamePhase::WaitingToStart => ViewState::Title,
        GamePhase::Movement | GamePhase::Locked | GamePhase::Results => ViewState::Game,
        GamePhase::GameOver => ViewState::GameOver,
    };

    if *view_state.get() != target_view {
        next_view.set(target_view);
    }
}

fn capture_final_chips(
    human: Query<&ChipStack, With<IsHuman>>,
    mut final_chips: ResMut<FinalChipCount>,
) {
    if let Ok(chips) = human.single() {
        final_chips.0 = chips.0;
    }
}

// =============================================================================
// Title View - Brutalist Style
// =============================================================================

fn spawn_title_view(mut commands: Commands, wallet: Res<PlayerWallet>, config: Res<GameConfig>) {
    let can_afford = wallet.chips >= config.entry_cost;

    commands
        .spawn((
            TitleView,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(config::GAP_MEDIUM)),
                ..default()
            },
            BackgroundColor(color_primary()),
        ))
        .with_children(|parent| {
            // Container
            parent
                .spawn(Node {
                    max_width: Val::Px(config::CONTAINER_MAX_WIDTH),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|container| {
                    // Header with brand and wallet
                    container
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::End,
                            margin: UiRect::bottom(Val::Px(config::GAP_MEDIUM)),
                            ..default()
                        })
                        .with_children(|header| {
                            // Brand
                            header
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                })
                                .with_children(|brand| {
                                    brand.spawn((
                                        Text::new("GAME"),
                                        TextFont {
                                            font_size: 24.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                        TextLayout {
                                            ..default()
                                        },
                                    ));
                                    brand.spawn((
                                        Text::new("10%"),
                                        TextFont {
                                            font_size: 64.0,
                                            ..default()
                                        },
                                        TextColor(color_black()),
                                    ));
                                });

                            // Chip block
                            header
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(30.0), Val::Px(20.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::End,
                                        ..default()
                                    },
                                    BackgroundColor(color_black()),
                                ))
                                .with_children(|chip_block| {
                                    chip_block.spawn((
                                        Text::new("YOUR STACK"),
                                        TextFont {
                                            font_size: 10.0,
                                            ..default()
                                        },
                                        TextColor(color_gray()),
                                    ));
                                    chip_block.spawn((
                                        WalletText,
                                        Text::new(format_number(wallet.chips)),
                                        TextFont {
                                            font_size: 48.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                    ));
                                });
                        });

                    // Info strip
                    container
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                margin: UiRect::bottom(Val::Px(config::GAP_SMALL)),
                                ..default()
                            },
                            BackgroundColor(color_black()),
                        ))
                        .with_children(|strip| {
                            // Entry Cost
                            spawn_info_item(strip, "ENTRY COST", &format_number(config.entry_cost), false, true);
                            // Status
                            spawn_info_item(strip, "STATUS", if can_afford { "READY" } else { "BROKE" }, true, false);
                        });

                    // Start button
                    container
                        .spawn((
                            StartButton,
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(20.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(if can_afford { color_highlight() } else { color_black() }),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new(if can_afford { "START GAME" } else { "INSUFFICIENT FUNDS" }),
                                TextFont {
                                    font_size: 14.0,
                                    ..default()
                                },
                                TextColor(if can_afford { color_black() } else { color_gray() }),
                            ));
                        });

                    // Footer text
                    container.spawn((
                        FooterText,
                        Text::new("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(color_black()),
                        Node {
                            margin: UiRect::top(Val::Px(config::GAP_MEDIUM)),
                            ..default()
                        },
                    ));
                });
        });
}

fn handle_start_button(
    interaction: Query<&Interaction, (Changed<Interaction>, With<StartButton>)>,
    mut start_msg: MessageWriter<StartGameMessage>,
) {
    for interaction in interaction.iter() {
        if *interaction == Interaction::Pressed {
            start_msg.write(StartGameMessage);
        }
    }
}

// =============================================================================
// Game View - Brutalist Style
// =============================================================================

fn spawn_game_view(mut commands: Commands) {
    commands
        .spawn((
            GameView,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(config::GAP_MEDIUM)),
                ..default()
            },
            BackgroundColor(color_primary()),
        ))
        .with_children(|parent| {
            // Container
            parent
                .spawn(Node {
                    max_width: Val::Px(config::CONTAINER_MAX_WIDTH),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|container| {
                    // Header with brand and chips
                    container
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::End,
                            margin: UiRect::bottom(Val::Px(config::GAP_MEDIUM)),
                            ..default()
                        })
                        .with_children(|header| {
                            // Brand
                            header
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                })
                                .with_children(|brand| {
                                    brand.spawn((
                                        Text::new("GAME"),
                                        TextFont {
                                            font_size: 24.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                    ));
                                    brand.spawn((
                                        Text::new("10%"),
                                        TextFont {
                                            font_size: 64.0,
                                            ..default()
                                        },
                                        TextColor(color_black()),
                                    ));
                                });

                            // Chip block
                            header
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(30.0), Val::Px(20.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::End,
                                        ..default()
                                    },
                                    BackgroundColor(color_black()),
                                ))
                                .with_children(|chip_block| {
                                    chip_block.spawn((
                                        Text::new("YOUR STACK"),
                                        TextFont {
                                            font_size: 10.0,
                                            ..default()
                                        },
                                        TextColor(color_gray()),
                                    ));
                                    chip_block.spawn((
                                        PlayerChipsText,
                                        AnimatedValue::new(1000, 2000.0),
                                        Text::new("1,000"),
                                        TextFont {
                                            font_size: 48.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                    ));
                                });
                        });

                    // Info strip
                    container
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                margin: UiRect::bottom(Val::Px(config::GAP_SMALL)),
                                ..default()
                            },
                            BackgroundColor(color_black()),
                        ))
                        .with_children(|strip| {
                            spawn_info_item_with_component(strip, "ROUND", "1/4", false, true, RoundText);
                            spawn_info_item_with_component(strip, "PHASE", "MOVE", true, true, PhaseText);
                            spawn_info_item_with_timer(strip, "TIME", "2.0", false, false);
                        });

                    // Grid
                    container
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(Val::Px(config::GAP_SMALL)),
                                row_gap: Val::Px(config::GAP_SMALL),
                                ..default()
                            },
                            BackgroundColor(color_black()),
                        ))
                        .with_children(|grid| {
                            // Top row
                            grid.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(config::GAP_SMALL),
                                ..default()
                            })
                            .with_children(|row| {
                                spawn_brutalist_square(row, 0);
                                spawn_brutalist_square(row, 1);
                            });

                            // Bottom row
                            grid.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(config::GAP_SMALL),
                                ..default()
                            })
                            .with_children(|row| {
                                spawn_brutalist_square(row, 2);
                                spawn_brutalist_square(row, 3);
                            });
                        });

                    // Action bar
                    container
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            margin: UiRect::top(Val::Px(config::GAP_SMALL)),
                            column_gap: Val::Px(config::GAP_SMALL),
                            ..default()
                        })
                        .with_children(|bar| {
                            // Stay button (visual only)
                            bar.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::all(Val::Px(20.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(color_black()),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new("KEYS 1-4 TO MOVE"),
                                    TextFont {
                                        font_size: 14.0,
                                        ..default()
                                    },
                                    TextColor(color_white()),
                                ));
                            });

                            // Move button (visual indicator)
                            bar.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::all(Val::Px(20.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(color_highlight()),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new("MOVE TO SURVIVE"),
                                    TextFont {
                                        font_size: 14.0,
                                        ..default()
                                    },
                                    TextColor(color_black()),
                                ));
                            });
                        });

                    // Footer text
                    container.spawn((
                        FooterText,
                        Text::new("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(color_black()),
                        Node {
                            margin: UiRect::top(Val::Px(config::GAP_MEDIUM)),
                            align_self: AlignSelf::Center,
                            ..default()
                        },
                    ));
                });
        });
}

/// Spawn an info strip item
fn spawn_info_item(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: &str,
    highlight: bool,
    has_border: bool,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                padding: UiRect::axes(Val::Px(20.0), Val::Px(15.0)),
                flex_direction: FlexDirection::Column,
                border: if has_border {
                    UiRect::right(Val::Px(config::GAP_SMALL))
                } else {
                    UiRect::ZERO
                },
                ..default()
            },
            BorderColor::all(color_primary()),
        ))
        .with_children(|item| {
            item.spawn((
                Text::new(label),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(color_dark_gray()),
            ));
            item.spawn((
                Text::new(value),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(if highlight { color_primary() } else { color_white() }),
            ));
        });
}

/// Spawn an info strip item with a marker component on the value
fn spawn_info_item_with_component<T: Component>(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: &str,
    highlight: bool,
    has_border: bool,
    marker: T,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                padding: UiRect::axes(Val::Px(20.0), Val::Px(15.0)),
                flex_direction: FlexDirection::Column,
                border: if has_border {
                    UiRect::right(Val::Px(config::GAP_SMALL))
                } else {
                    UiRect::ZERO
                },
                ..default()
            },
            BorderColor::all(color_primary()),
        ))
        .with_children(|item| {
            item.spawn((
                Text::new(label),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(color_dark_gray()),
            ));
            item.spawn((
                marker,
                Text::new(value),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(if highlight { color_primary() } else { color_white() }),
            ));
        });
}

/// Spawn timer info item
fn spawn_info_item_with_timer(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: &str,
    _highlight: bool,
    has_border: bool,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                padding: UiRect::axes(Val::Px(20.0), Val::Px(15.0)),
                flex_direction: FlexDirection::Column,
                border: if has_border {
                    UiRect::right(Val::Px(config::GAP_SMALL))
                } else {
                    UiRect::ZERO
                },
                ..default()
            },
            BorderColor::all(color_primary()),
        ))
        .with_children(|item| {
            item.spawn((
                Text::new(label),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(color_dark_gray()),
            ));
            item.spawn((
                TimerText,
                CountdownAnimation::default(),
                Text::new(value),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(color_white()),
            ));
        });
}

/// Spawn a brutalist-styled square
fn spawn_brutalist_square(parent: &mut ChildSpawnerCommands, square_id: u8) {
    parent
        .spawn((
            SquareNode(square_id),
            KeyHighlight(square_id),
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Percent(50.0),
                min_height: Val::Px(config::SQUARE_MIN_SIZE),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(20.0)),
                position_type: PositionType::Relative,
                ..default()
            },
            BackgroundColor(color_white()),
        ))
        .with_children(|square| {
            // Top accent bar
            square.spawn((
                SquareAccentBar(square_id),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    height: Val::Px(8.0),
                    ..default()
                },
                BackgroundColor(color_light_gray()),
            ));

            // Square ID in top left
            square.spawn((
                SquareIdText(square_id),
                Text::new(format!("{:02}", square_id + 1)),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(15.0),
                    left: Val::Px(15.0),
                    ..default()
                },
            ));

            // Total chips
            square.spawn((
                SquareTotalText(square_id),
                AnimatedValue::new(0, 3000.0),
                Text::new("0"),
                TextFont {
                    font_size: 56.0,
                    ..default()
                },
                TextColor(color_black()),
            ));

            // Percentage
            square.spawn((
                SquarePercentText(square_id),
                Text::new("0%"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(color_gray()),
                Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },
            ));

            // Player marker
            square.spawn((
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
            ));
        });
}

// =============================================================================
// Game Over View - Brutalist Style
// =============================================================================

fn spawn_game_over_view(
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

    let (result_text, is_profit) = if chips > entry_cost {
        (format!("+{}", format_number(chips - entry_cost)), true)
    } else if chips < entry_cost {
        (format!("-{}", format_number(entry_cost - chips)), false)
    } else {
        ("EVEN".to_string(), true)
    };

    commands
        .spawn((
            GameOverView,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(config::GAP_MEDIUM)),
                ..default()
            },
            BackgroundColor(color_primary()),
        ))
        .with_children(|parent| {
            // Container
            parent
                .spawn(Node {
                    max_width: Val::Px(config::CONTAINER_MAX_WIDTH),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|container| {
                    // Header
                    container
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::End,
                            margin: UiRect::bottom(Val::Px(config::GAP_MEDIUM)),
                            ..default()
                        })
                        .with_children(|header| {
                            // Brand
                            header
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                })
                                .with_children(|brand| {
                                    brand.spawn((
                                        Text::new("GAME"),
                                        TextFont {
                                            font_size: 24.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                    ));
                                    brand.spawn((
                                        Text::new("OVER"),
                                        TextFont {
                                            font_size: 64.0,
                                            ..default()
                                        },
                                        TextColor(color_black()),
                                    ));
                                });

                            // New wallet
                            header
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(30.0), Val::Px(20.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::End,
                                        ..default()
                                    },
                                    BackgroundColor(color_black()),
                                ))
                                .with_children(|chip_block| {
                                    chip_block.spawn((
                                        Text::new("YOUR STACK"),
                                        TextFont {
                                            font_size: 10.0,
                                            ..default()
                                        },
                                        TextColor(color_gray()),
                                    ));
                                    chip_block.spawn((
                                        WalletText,
                                        Text::new(format_number(new_wallet)),
                                        TextFont {
                                            font_size: 48.0,
                                            ..default()
                                        },
                                        TextColor(color_white()),
                                    ));
                                });
                        });

                    // Results strip
                    container
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                margin: UiRect::bottom(Val::Px(config::GAP_SMALL)),
                                ..default()
                            },
                            BackgroundColor(color_black()),
                        ))
                        .with_children(|strip| {
                            spawn_info_item(strip, "GAME RESULT", &format_number(chips), false, true);
                            spawn_info_item(strip, "PROFIT/LOSS", &result_text, !is_profit, true);
                            spawn_info_item(strip, "NEXT ENTRY", &format_number(entry_cost), false, false);
                        });

                    // Play again button
                    container
                        .spawn((
                            RestartButton,
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(20.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(if can_afford_next { color_highlight() } else { color_black() }),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new(if can_afford_next { "PLAY AGAIN" } else { "INSUFFICIENT FUNDS" }),
                                TextFont {
                                    font_size: 14.0,
                                    ..default()
                                },
                                TextColor(if can_afford_next { color_black() } else { color_gray() }),
                            ));
                        });

                    // Footer text
                    container.spawn((
                        FooterText,
                        Text::new("AVOID THE MAJORITY. KEEP YOUR CHIPS."),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(color_black()),
                        Node {
                            margin: UiRect::top(Val::Px(config::GAP_MEDIUM)),
                            align_self: AlignSelf::Center,
                            ..default()
                        },
                    ));
                });
        });
}

fn handle_restart_button(
    interaction: Query<&Interaction, (Changed<Interaction>, With<RestartButton>)>,
    mut start_msg: MessageWriter<StartGameMessage>,
) {
    for interaction in interaction.iter() {
        if *interaction == Interaction::Pressed {
            start_msg.write(StartGameMessage);
        }
    }
}

// =============================================================================
// Game View Update Systems
// =============================================================================

fn reset_player_chips_on_restart(
    mut players: Query<&mut ChipStack, With<Player>>,
    config: Res<GameConfig>,
    round: Res<CurrentRound>,
) {
    if round.0 == 1 {
        for mut chips in players.iter_mut() {
            chips.0 = config.entry_cost;
        }
    }
}

fn update_player_chips_display(
    human: Query<&ChipStack, With<IsHuman>>,
    mut query: Query<(&mut Text, &mut AnimatedValue, &mut TextColor), With<PlayerChipsText>>,
) {
    if let (Ok(chips), Ok((mut text, mut anim, mut color))) = (human.single(), query.single_mut()) {
        // Update the target
        anim.set_target(chips.0);
        
        // Display the animated value
        let display_value = anim.display_value();
        text.0 = format_number(display_value);
        
        // Color feedback based on whether gaining or losing
        let diff = chips.0 as f32 - anim.current;
        if diff > 10.0 {
            // Gaining chips - highlight
            color.0 = color_highlight();
        } else if diff < -10.0 {
            // Losing chips - primary (red-orange)
            color.0 = color_primary();
        } else {
            // Stable - white
            color.0 = color_white();
        }
    }
}

/// Format a number with commas for readability
fn format_number(n: u32) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

fn update_timer_display(
    timer: Res<PhaseTimer>,
    phase: Res<State<GamePhase>>,
    mut query: Query<(&mut Text, &mut TextColor), With<TimerText>>,
) {
    if let Ok((mut text, mut color)) = query.single_mut() {
        match phase.get() {
            GamePhase::Movement => {
                let remaining = timer.0.remaining_secs();
                let secs = remaining.ceil() as u32;
                text.0 = format!("{:02}", secs);
                color.0 = get_timer_color(remaining);
            }
            GamePhase::Locked | GamePhase::Results => {
                text.0 = "--".to_string();
                color.0 = color_primary();
            }
            _ => {
                text.0 = "--".to_string();
                color.0 = color_white();
            }
        }
    }
}

/// Animate the timer (pulsing effect as time runs low)
fn update_timer_animation(
    timer: Res<PhaseTimer>,
    phase: Res<State<GamePhase>>,
    time: Res<Time>,
    mut query: Query<(&mut CountdownAnimation, &mut TextFont), With<TimerText>>,
) {
    if *phase.get() != GamePhase::Movement {
        return;
    }
    
    if let Ok((mut anim, mut font)) = query.single_mut() {
        let remaining = timer.0.remaining_secs();
        let current_second = remaining.floor() as i32;
        
        // Check if we crossed a second boundary
        if current_second != anim.last_second && current_second >= 0 {
            anim.last_second = current_second;
            anim.pulse_timer.reset();
        }
        
        anim.pulse_timer.tick(time.delta());
        
        // Calculate pulse scale
        let base_size = 28.0;
        
        // Apply bigger pulse when crossing second boundaries
        let boundary_pulse = if !anim.pulse_timer.is_finished() {
            let t = anim.pulse_timer.fraction();
            // Quick pulse up then down
            let pulse = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            pulse * 0.15
        } else {
            0.0
        };
        
        font.font_size = base_size * (1.0 + boundary_pulse);
    }
}

fn update_round_display(
    round: Res<CurrentRound>,
    config: Res<GameConfig>,
    mut text: Query<&mut Text, With<RoundText>>,
) {
    if let Ok(mut text) = text.single_mut() {
        text.0 = format!("{:02}/{:02}", round.0, config.num_rounds);
    }
}

fn update_phase_display(
    phase: Res<State<GamePhase>>,
    mut query: Query<(&mut Text, &mut TextColor), With<PhaseText>>,
) {
    if let Ok((mut text, mut color)) = query.single_mut() {
        match phase.get() {
            GamePhase::Movement => {
                text.0 = "MOVE".to_string();
                color.0 = color_primary();
            }
            GamePhase::Locked => {
                text.0 = "LOCKED".to_string();
                color.0 = color_highlight();
            }
            GamePhase::Results => {
                text.0 = "RESULTS".to_string();
                color.0 = color_white();
            }
            _ => {
                text.0 = "--".to_string();
                color.0 = color_white();
            }
        }
    }
}

fn update_square_sizes(
    squares: Query<(&Square, &TotalChips)>,
    mut square_nodes: Query<(&SquareNode, &mut Node)>,
    players: Query<&ChipStack, With<Player>>,
    mut timer: ResMut<SquareSizeUpdateTimer>,
    time: Res<Time>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    let total_chips: u32 = players.iter().map(|c| c.0).sum();
    if total_chips == 0 {
        return;
    }

    let mut square_chips = vec![0u32; config::NUM_SQUARES as usize];
    for (square, total) in squares.iter() {
        square_chips[square.0 as usize] = total.0;
    }

    for (square_node, mut node) in square_nodes.iter_mut() {
        let chips = square_chips[square_node.0 as usize] as f32;
        let proportion = chips / total_chips as f32;
        
        // Use flex_grow to make squares with more chips larger
        // Base of 0.5, plus up to 1.5 more based on proportion
        // This gives a range of 0.5 to 2.0 flex_grow
        let flex_grow = 0.5 + (proportion * 1.5);
        node.flex_grow = flex_grow;
    }
}

fn update_square_displays(
    squares: Query<(&Square, &TotalChips)>,
    human: Query<(&ChipStack, &CurrentSquare), With<IsHuman>>,
    mut totals: Query<(&SquareTotalText, &mut Text, &mut AnimatedValue), Without<SquarePercentText>>,
    mut percents: Query<(&SquarePercentText, &mut Text, &mut TextColor), (Without<SquareTotalText>, Without<SquareIdText>)>,
    mut markers: Query<
        (&PlayerMarker, &mut BackgroundColor, &mut BorderColor, &mut PlayerMarkerAnimation),
        (Without<SquareTotalText>, Without<SquarePercentText>, Without<SquareNode>, Without<SquareAccentBar>),
    >,
    mut square_nodes: Query<(&SquareNode, &mut BackgroundColor), (Without<PlayerMarker>, Without<SquareAccentBar>)>,
    mut accent_bars: Query<(&SquareAccentBar, &mut BackgroundColor), (Without<SquareNode>, Without<PlayerMarker>)>,
    mut id_texts: Query<(&SquareIdText, &mut TextColor), (Without<SquarePercentText>, Without<SquareTotalText>)>,
    mut total_colors: Query<(&SquareTotalText, &mut TextColor), (Without<SquarePercentText>, Without<SquareIdText>)>,
    danger: Res<DangerState>,
) {
    let (human_chips, human_square) = match human.single() {
        Ok(h) => h,
        Err(_) => return,
    };

    for (square, total) in squares.iter() {
        let is_active = human_square.0 == square.0;
        let is_losing = danger.losing_square == Some(square.0);

        // Update square background and accent bar based on state
        for (node, mut bg) in square_nodes.iter_mut() {
            if node.0 == square.0 {
                if is_losing {
                    bg.0 = color_black();
                } else if is_active {
                    bg.0 = color_highlight();
                } else {
                    bg.0 = color_white();
                }
            }
        }

        // Update accent bar color
        for (bar, mut bg) in accent_bars.iter_mut() {
            if bar.0 == square.0 {
                if is_losing {
                    bg.0 = color_primary();
                } else if is_active {
                    bg.0 = color_black();
                } else {
                    bg.0 = color_light_gray();
                }
            }
        }

        // Update ID text color
        for (id_text, mut color) in id_texts.iter_mut() {
            if id_text.0 == square.0 {
                if is_losing {
                    color.0 = color_primary();
                } else if is_active {
                    color.0 = color_black();
                } else {
                    color.0 = Color::srgb(0.8, 0.8, 0.8);
                }
            }
        }

        // Update total chips with animated value
        for (text_square, mut text, mut anim) in totals.iter_mut() {
            if text_square.0 == square.0 {
                anim.set_target(total.0);
                text.0 = format_number(anim.display_value());
            }
        }

        // Update total text color
        for (text_square, mut color) in total_colors.iter_mut() {
            if text_square.0 == square.0 {
                if is_losing {
                    color.0 = color_white();
                } else {
                    color.0 = color_black();
                }
            }
        }

        // Update percentage text
        for (text_square, mut text, mut color) in percents.iter_mut() {
            if text_square.0 == square.0 {
                if is_active && total.0 > 0 {
                    let percent = (human_chips.0 as f32 / total.0 as f32 * 100.0) as u32;
                    text.0 = format!("{}%", percent);
                    color.0 = color_black();
                } else {
                    text.0 = "0%".to_string();
                    if is_losing {
                        color.0 = color_primary();
                    } else {
                        color.0 = color_gray();
                    }
                }
            }
        }

        // Update player markers with animation tracking
        for (marker_square, mut bg_color, mut border_color, mut marker_anim) in markers.iter_mut() {
            if marker_square.0 == square.0 {
                // Check if player moved to this square
                if human_square.0 == square.0 {
                    if marker_anim.target_square != square.0 {
                        marker_anim.current_square = marker_anim.target_square;
                        marker_anim.target_square = square.0;
                        marker_anim.progress = 0.0;
                    }
                    // Animate appearance - use black marker on yellow/white background
                    let alpha = marker_anim.progress.min(1.0);
                    let marker_color = if is_losing { color_primary() } else { color_black() };
                    bg_color.0 = marker_color.with_alpha(alpha);
                    *border_color = BorderColor::all(marker_color.with_alpha(alpha));
                } else {
                    // Fade out if player left this square
                    let alpha = (1.0 - marker_anim.progress).max(0.0);
                    if marker_anim.current_square == square.0 && marker_anim.target_square != square.0 {
                        bg_color.0 = color_black().with_alpha(alpha * 0.3);
                        *border_color = BorderColor::all(color_black().with_alpha(alpha * 0.3));
                    } else {
                        bg_color.0 = Color::NONE;
                        *border_color = BorderColor::all(Color::NONE);
                    }
                }
            }
        }
    }
}

/// Update the danger state to track which square is currently "losing"
fn update_danger_indicator(
    squares: Query<(&Square, &TotalChips)>,
    mut danger: ResMut<DangerState>,
    time: Res<Time>,
    phase: Res<State<GamePhase>>,
) {
    if *phase.get() != GamePhase::Movement {
        danger.losing_square = None;
        return;
    }
    
    danger.pulse_timer += time.delta_secs();
    
    // Find the square with the most chips
    let mut max_chips = 0u32;
    let mut losing = None;
    
    for (square, total) in squares.iter() {
        if total.0 > max_chips {
            max_chips = total.0;
            losing = Some(square.0);
        }
    }
    
    danger.losing_square = losing;
}

/// Apply visual effects to squares based on danger state (for pulse effect)
fn update_square_danger_visuals(
    danger: Res<DangerState>,
    phase: Res<State<GamePhase>>,
    flash_squares: Query<(&SquareNode, &FlashEffect)>,
) {
    // Don't update during results phase (let flash effects control colors)
    if *phase.get() == GamePhase::Results || *phase.get() == GamePhase::Locked {
        return;
    }
    
    // Check which squares have flash effects
    let _flashing: Vec<u8> = flash_squares.iter().map(|(s, _)| s.0).collect();
    
    // The main visual updates are now handled in update_square_displays
    // This function can be used for additional pulse/animation effects if needed
    let _ = danger;
}

/// Animate player marker movement
fn update_player_marker_animation(
    time: Res<Time>,
    mut markers: Query<&mut PlayerMarkerAnimation>,
) {
    for mut anim in markers.iter_mut() {
        if anim.progress < 1.0 {
            anim.progress += time.delta_secs() * 5.0; // Complete in 0.2 seconds
            anim.progress = anim.progress.min(1.0);
        }
    }
}

fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    phase: Res<State<GamePhase>>,
    mut human: Query<&mut CurrentSquare, With<IsHuman>>,
    mut last_key: ResMut<LastKeyPress>,
) {
    if *phase.get() != GamePhase::Movement {
        return;
    }

    let mut new_square = None;

    if keyboard.just_pressed(KeyCode::Digit1) || keyboard.just_pressed(KeyCode::Numpad1) {
        new_square = Some(0);
    } else if keyboard.just_pressed(KeyCode::Digit2) || keyboard.just_pressed(KeyCode::Numpad2) {
        new_square = Some(1);
    } else if keyboard.just_pressed(KeyCode::Digit3) || keyboard.just_pressed(KeyCode::Numpad3) {
        new_square = Some(2);
    } else if keyboard.just_pressed(KeyCode::Digit4) || keyboard.just_pressed(KeyCode::Numpad4) {
        new_square = Some(3);
    }

    if let Some(square) = new_square {
        if let Ok(mut current) = human.single_mut() {
            current.0 = square;
        }
        // Record key press for highlight effect
        last_key.square = Some(square);
        last_key.timer = 0.3;
    }
}

/// Update key highlight effect on squares
fn update_key_highlights(
    time: Res<Time>,
    mut last_key: ResMut<LastKeyPress>,
    mut _squares: Query<(&KeyHighlight, &mut Node)>,
) {
    // Decay the timer
    if last_key.timer > 0.0 {
        last_key.timer -= time.delta_secs();
        if last_key.timer <= 0.0 {
            last_key.square = None;
        }
    }
    
    // Key highlights are now handled through square state colors
    // The brutalist design uses color changes rather than size changes
}

/// Spawn the lock-in flash overlay
fn spawn_lock_in_effect(mut commands: Commands, game_view: Query<Entity, With<GameView>>) {
    if let Ok(view_entity) = game_view.single() {
        commands.entity(view_entity).with_children(|parent| {
            parent.spawn((
                LockInOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.3)),
                ZIndex(10),
            ));
        });
    }
}

/// Update and fade out the lock-in overlay
fn update_lock_in_effect(
    mut commands: Commands,
    time: Res<Time>,
    mut overlays: Query<(Entity, &mut BackgroundColor), With<LockInOverlay>>,
) {
    for (entity, mut bg) in overlays.iter_mut() {
        let current_alpha = bg.0.alpha();
        let new_alpha = current_alpha - time.delta_secs() * 2.0;
        
        if new_alpha <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            bg.0 = Color::srgba(1.0, 1.0, 1.0, new_alpha);
        }
    }
}

/// Trigger visual effects when results are shown
fn trigger_results_effects(
    mut commands: Commands,
    squares: Query<(Entity, &Square, &TotalChips)>,
    square_nodes: Query<(Entity, &SquareNode)>,
) {
    // Find the losing square (highest total)
    let mut max_chips = 0u32;
    let mut losing_square_id = None;
    
    for (_, square, total) in squares.iter() {
        if total.0 > max_chips {
            max_chips = total.0;
            losing_square_id = Some(square.0);
        }
    }
    
    // Apply effects to square UI nodes
    for (entity, square_node) in square_nodes.iter() {
        if Some(square_node.0) == losing_square_id {
            // Losing square: red flash + shake
            commands.entity(entity).insert((
                FlashEffect::new(
                    color_primary(),
                    color_black(),
                    0.5,
                ),
                ShakeEffect::new(8.0, 0.4, Vec2::ZERO),
            ));
        } else {
            // Winning squares: highlight glow
            commands.entity(entity).insert(
                GlowEffect::new(color_highlight(), 0.5, 0.6),
            );
        }
    }
}

/// Apply flash and shake effects to square nodes
fn apply_square_effects(
    mut squares: Query<(
        &SquareNode,
        &mut BackgroundColor,
        &mut Node,
        Option<&FlashEffect>,
        Option<&ShakeEffect>,
        Option<&GlowEffect>,
    )>,
) {
    for (_square_node, mut bg_color, mut node, flash, shake, glow) in squares.iter_mut() {
        // Apply flash effect
        if let Some(flash) = flash {
            bg_color.0 = flash.current_color();
        }
        
        // Apply shake effect (using margin for offset since we can't use transform easily in UI)
        if let Some(shake) = shake {
            let offset = shake.current_offset();
            node.margin = UiRect {
                left: Val::Px(offset.x),
                top: Val::Px(offset.y),
                ..default()
            };
        } else {
            // Reset margin when not shaking
            node.margin = UiRect::default();
        }
        
        // Apply glow effect (brighten background)
        if let Some(glow) = glow {
            let intensity = glow.current_intensity();
            let glow_color = lerp_color(
                color_white(),
                color_highlight(),
                intensity,
            );
            bg_color.0 = glow_color;
        }
    }
}
