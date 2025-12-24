use bevy::prelude::*;

use crate::animation::{
    AnimatedValue, CountdownAnimation, DangerState, FlashEffect, GlowEffect,
    ShakeEffect, get_timer_color, get_timer_pulse_scale, lerp_color,
};
use crate::config;
use crate::game::{
    CollectWinningsMessage, CurrentRound, GameConfig, GamePhase, PhaseTimer, PlayerWallet,
    StartGameMessage,
};
use crate::player::{ChipStack, CurrentSquare, IsHuman, Player};
use crate::square::{Square, TotalChips};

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
struct SquareNode(u8);

#[derive(Component)]
struct SquareTotalText(u8);

#[derive(Component)]
struct SquarePercentText(u8);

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
struct KeyHighlight(u8);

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

#[derive(Component)]
struct FinalChipsText;

#[derive(Component)]
struct ResultText;

#[derive(Component)]
struct WalletText;

#[derive(Component)]
struct EntryCostText;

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
// Title View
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
                ..default()
            },
            BackgroundColor(Color::srgb(0.02, 0.02, 0.05)),
        ))
        .with_children(|parent| {
            // Wallet display at top
            parent.spawn((
                WalletText,
                Text::new(format!("Wallet: {} chips", wallet.chips)),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(20.0),
                    right: Val::Px(20.0),
                    ..default()
                },
            ));

            // Title
            parent.spawn((
                Text::new("TENPERCENT"),
                TextFont {
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.9, 0.3)), // Gold color
                Node {
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            ));

            // Subtitle
            parent.spawn((
                Text::new("Avoid the losing square"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            // Entry cost
            parent.spawn((
                EntryCostText,
                Text::new(format!("Entry: {} chips", config.entry_cost)),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(if can_afford {
                    Color::srgb(0.5, 0.5, 0.5)
                } else {
                    Color::srgb(0.8, 0.3, 0.3)
                }),
                Node {
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            ));

            // Start button
            parent
                .spawn((
                    StartButton,
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(50.0), Val::Px(20.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BorderColor::all(if can_afford {
                        Color::srgb(0.3, 0.8, 0.4)
                    } else {
                        Color::srgb(0.3, 0.3, 0.3)
                    }),
                    BackgroundColor(if can_afford {
                        Color::srgb(0.1, 0.2, 0.1)
                    } else {
                        Color::srgb(0.05, 0.05, 0.05)
                    }),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(if can_afford { "START" } else { "INSUFFICIENT FUNDS" }),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(if can_afford {
                            Color::srgb(0.4, 1.0, 0.5)
                        } else {
                            Color::srgb(0.3, 0.3, 0.3)
                        }),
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
// Game View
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
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            // Dark blue-gray gradient-like background
            BackgroundColor(Color::srgb(0.02, 0.02, 0.05)),
        ))
        .with_children(|parent| {
            // Header row
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    margin: UiRect::bottom(Val::Px(10.0)),
                    ..default()
                })
                .with_children(|header| {
                    header.spawn((
                        RoundText,
                        Text::new("Round 1/4"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    header.spawn((
                        TimerText,
                        CountdownAnimation::default(),
                        Text::new("2.0s"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            // Enable transform for scaling animation
                            ..default()
                        },
                    ));
                });

            // Player chips display
            parent.spawn((
                PlayerChipsText,
                AnimatedValue::new(1000, 2000.0), // Speed: 2000 chips per second animation
                Text::new("Your Chips: 1,000"),
                TextFont {
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::vertical(Val::Px(20.0)),
                    ..default()
                },
            ));

            // Grid container
            parent
                .spawn(Node {
                    width: Val::Px(config::GRID_SIZE),
                    height: Val::Px(config::GRID_SIZE),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|grid| {
                    // Top row
                    grid.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(50.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_square_cell(row, 0, AlignItems::End, JustifyContent::End);
                        spawn_square_cell(row, 1, AlignItems::End, JustifyContent::Start);
                    });

                    // Bottom row
                    grid.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(50.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_square_cell(row, 2, AlignItems::Start, JustifyContent::End);
                        spawn_square_cell(row, 3, AlignItems::Start, JustifyContent::Start);
                    });
                });

            // Controls hint
            parent.spawn((
                Text::new("Press 1-4 to move to a square"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
                Node {
                    margin: UiRect::top(Val::Px(20.0)),
                    ..default()
                },
            ));
        });
}

fn spawn_square_cell(
    parent: &mut ChildSpawnerCommands,
    square_id: u8,
    align: AlignItems,
    justify: JustifyContent,
) {
    parent
        .spawn(Node {
            width: Val::Percent(50.0),
            height: Val::Percent(100.0),
            align_items: align,
            justify_content: justify,
            padding: UiRect::all(Val::Px(4.0)),
            ..default()
        })
        .with_children(|cell| {
            spawn_square_ui(cell, square_id);
        });
}

/// Get the base color for a square (distinct hue per square)
fn get_square_color(square_id: u8) -> Color {
    match square_id {
        0 => Color::srgb(0.2, 0.4, 0.7),  // Blue
        1 => Color::srgb(0.2, 0.6, 0.4),  // Green
        2 => Color::srgb(0.5, 0.3, 0.6),  // Purple
        3 => Color::srgb(0.7, 0.4, 0.2),  // Orange
        _ => Color::srgb(0.3, 0.3, 0.3),  // Gray fallback
    }
}

/// Get a darker version of the square color for background
fn get_square_bg_color(square_id: u8) -> Color {
    match square_id {
        0 => Color::srgb(0.05, 0.1, 0.18),
        1 => Color::srgb(0.05, 0.15, 0.1),
        2 => Color::srgb(0.12, 0.07, 0.15),
        3 => Color::srgb(0.18, 0.1, 0.05),
        _ => Color::srgb(0.1, 0.1, 0.1),
    }
}

fn spawn_square_ui(parent: &mut ChildSpawnerCommands, square_id: u8) {
    // Initial size will be updated by update_square_sizes system
    let initial_size = config::SQUARE_MIN_SIZE + config::SQUARE_SIZE_BONUS * 0.5;
    let border_color = get_square_color(square_id);
    let bg_color = get_square_bg_color(square_id);
    
    parent
        .spawn((
            SquareNode(square_id),
            KeyHighlight(square_id),
            Node {
                width: Val::Px(initial_size),
                height: Val::Px(initial_size),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BorderColor::all(border_color),
            BackgroundColor(bg_color),
        ))
        .with_children(|square| {
            // Square number label (key hint)
            square.spawn((
                Text::new(format!("[{}]", square_id + 1)),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
            ));

            // Total chips in square (with animated value)
            square.spawn((
                SquareTotalText(square_id),
                AnimatedValue::new(0, 3000.0),
                Text::new("0"),
                TextFont {
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::vertical(Val::Px(8.0)),
                    ..default()
                },
            ));

            // Player percentage
            square.spawn((
                SquarePercentText(square_id),
                Text::new(""),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            ));

            // Player marker circle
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
// Game Over View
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

    let (result_text, result_color) = if chips > entry_cost {
        (
            format!("+{} profit", chips - entry_cost),
            Color::srgb(0.3, 0.8, 0.3),
        )
    } else if chips < entry_cost {
        (
            format!("-{} loss", entry_cost - chips),
            Color::srgb(0.8, 0.3, 0.3),
        )
    } else {
        ("Break even".to_string(), Color::srgb(0.6, 0.6, 0.6))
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
                ..default()
            },
            BackgroundColor(Color::srgb(0.02, 0.02, 0.05)),
        ))
        .with_children(|parent| {
            // Wallet display at top
            parent.spawn((
                WalletText,
                Text::new(format!("Wallet: {} chips", new_wallet)),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(20.0),
                    right: Val::Px(20.0),
                    ..default()
                },
            ));

            // Game over title
            parent.spawn((
                Text::new("GAME OVER"),
                TextFont {
                    font_size: 64.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            // Final chips from this game
            parent.spawn((
                FinalChipsText,
                Text::new(format!("Game Result: {} chips", chips)),
                TextFont {
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(10.0)),
                    ..default()
                },
            ));

            // Profit/loss result
            parent.spawn((
                ResultText,
                Text::new(result_text),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(result_color),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            // Entry cost for next game
            parent.spawn((
                EntryCostText,
                Text::new(format!("Next game: {} chips", entry_cost)),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(if can_afford_next {
                    Color::srgb(0.5, 0.5, 0.5)
                } else {
                    Color::srgb(0.8, 0.3, 0.3)
                }),
                Node {
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            ));

            // Restart button
            parent
                .spawn((
                    RestartButton,
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(50.0), Val::Px(20.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BorderColor::all(if can_afford_next {
                        Color::srgb(0.3, 0.8, 0.4)
                    } else {
                        Color::srgb(0.3, 0.3, 0.3)
                    }),
                    BackgroundColor(if can_afford_next {
                        Color::srgb(0.1, 0.2, 0.1)
                    } else {
                        Color::srgb(0.05, 0.05, 0.05)
                    }),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(if can_afford_next {
                            "PLAY AGAIN"
                        } else {
                            "INSUFFICIENT FUNDS"
                        }),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(if can_afford_next {
                            Color::srgb(0.4, 1.0, 0.5)
                        } else {
                            Color::srgb(0.3, 0.3, 0.3)
                        }),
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
        text.0 = format!("Your Chips: {}", format_number(display_value));
        
        // Color feedback based on whether gaining or losing
        let diff = chips.0 as f32 - anim.current;
        if diff > 10.0 {
            // Gaining chips - green tint
            color.0 = Color::srgb(0.5, 1.0, 0.5);
        } else if diff < -10.0 {
            // Losing chips - red tint
            color.0 = Color::srgb(1.0, 0.5, 0.5);
        } else {
            // Stable - white
            color.0 = Color::WHITE;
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
                text.0 = format!("{:.1}s", remaining);
                color.0 = get_timer_color(remaining);
            }
            GamePhase::Locked | GamePhase::Results => {
                text.0 = "LOCKED".to_string();
                color.0 = Color::srgb(1.0, 0.3, 0.2);
            }
            _ => {
                text.0 = "--".to_string();
                color.0 = Color::WHITE;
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
        let base_size = 24.0;
        let pulse_scale = get_timer_pulse_scale(remaining, time.elapsed_secs());
        
        // Apply bigger pulse when crossing second boundaries
        let boundary_pulse = if !anim.pulse_timer.is_finished() {
            let t = anim.pulse_timer.fraction();
            // Quick pulse up then down
            let pulse = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            pulse * 0.15
        } else {
            0.0
        };
        
        font.font_size = base_size * (pulse_scale + boundary_pulse);
    }
}

fn update_round_display(
    round: Res<CurrentRound>,
    config: Res<GameConfig>,
    mut text: Query<&mut Text, With<RoundText>>,
) {
    if let Ok(mut text) = text.single_mut() {
        text.0 = format!("Round {}/{}", round.0, config.num_rounds);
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
        let size = config::SQUARE_MIN_SIZE + (proportion * config::SQUARE_SIZE_BONUS * 2.0);

        node.width = Val::Px(size);
        node.height = Val::Px(size);
    }
}

fn update_square_displays(
    squares: Query<(&Square, &TotalChips)>,
    human: Query<(&ChipStack, &CurrentSquare), With<IsHuman>>,
    mut totals: Query<(&SquareTotalText, &mut Text, &mut AnimatedValue), Without<SquarePercentText>>,
    mut percents: Query<(&SquarePercentText, &mut Text), Without<SquareTotalText>>,
    mut markers: Query<
        (&PlayerMarker, &mut BackgroundColor, &mut BorderColor, &mut PlayerMarkerAnimation),
        (Without<SquareTotalText>, Without<SquarePercentText>),
    >,
) {
    let (human_chips, human_square) = match human.single() {
        Ok(h) => h,
        Err(_) => return,
    };

    for (square, total) in squares.iter() {
        // Update total chips with animated value
        for (text_square, mut text, mut anim) in totals.iter_mut() {
            if text_square.0 == square.0 {
                anim.set_target(total.0);
                text.0 = format_number(anim.display_value());
            }
        }

        for (text_square, mut text) in percents.iter_mut() {
            if text_square.0 == square.0 {
                if human_square.0 == square.0 && total.0 > 0 {
                    let percent = (human_chips.0 as f32 / total.0 as f32 * 100.0) as u32;
                    text.0 = format!("{}%", percent);
                } else {
                    text.0 = "".to_string();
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
                    // Animate appearance
                    let alpha = marker_anim.progress.min(1.0);
                    bg_color.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
                    *border_color = BorderColor::all(Color::srgba(1.0, 1.0, 1.0, alpha));
                } else {
                    // Fade out if player left this square
                    let alpha = (1.0 - marker_anim.progress).max(0.0);
                    if marker_anim.current_square == square.0 && marker_anim.target_square != square.0 {
                        bg_color.0 = Color::srgba(1.0, 1.0, 1.0, alpha * 0.3);
                        *border_color = BorderColor::all(Color::srgba(1.0, 1.0, 1.0, alpha * 0.3));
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

/// Apply visual effects to squares based on danger state
fn update_square_danger_visuals(
    danger: Res<DangerState>,
    phase: Res<State<GamePhase>>,
    mut squares: Query<(&SquareNode, &mut BorderColor, &mut BackgroundColor), Without<FlashEffect>>,
    flash_squares: Query<(&SquareNode, &FlashEffect)>,
) {
    // Don't update during results phase (let flash effects control colors)
    if *phase.get() == GamePhase::Results || *phase.get() == GamePhase::Locked {
        return;
    }
    
    // Check which squares have flash effects
    let flashing: Vec<u8> = flash_squares.iter().map(|(s, _)| s.0).collect();
    
    for (square_node, mut border_color, mut bg_color) in squares.iter_mut() {
        // Skip squares that are currently flashing
        if flashing.contains(&square_node.0) {
            continue;
        }
        
        let base_border = get_square_color(square_node.0);
        let base_bg = get_square_bg_color(square_node.0);
        
        if danger.losing_square == Some(square_node.0) {
            // Pulse the danger square with a red tint
            let pulse = (danger.pulse_timer * 4.0).sin() * 0.5 + 0.5;
            let danger_color = Color::srgb(0.8, 0.2, 0.2);
            
            *border_color = BorderColor::all(lerp_color(base_border, danger_color, pulse * 0.6));
            bg_color.0 = lerp_color(base_bg, Color::srgb(0.2, 0.05, 0.05), pulse * 0.3);
        } else {
            // Safe squares get a subtle green tint
            let safe_tint = Color::srgb(0.2, 0.5, 0.2);
            *border_color = BorderColor::all(lerp_color(base_border, safe_tint, 0.2));
            bg_color.0 = base_bg;
        }
    }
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
    mut squares: Query<(&KeyHighlight, &mut Node)>,
) {
    // Decay the timer
    if last_key.timer > 0.0 {
        last_key.timer -= time.delta_secs();
        if last_key.timer <= 0.0 {
            last_key.square = None;
        }
    }
    
    // Apply scale effect to highlighted square
    for (highlight, mut node) in squares.iter_mut() {
        let base_size = config::SQUARE_MIN_SIZE + config::SQUARE_SIZE_BONUS * 0.5;
        
        if last_key.square == Some(highlight.0) && last_key.timer > 0.0 {
            // Pulse effect when key is pressed
            let pulse = (last_key.timer / 0.3) * 0.05;
            let scale = 1.0 + pulse;
            node.width = Val::Px(base_size * scale);
            node.height = Val::Px(base_size * scale);
        }
    }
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
            let base_bg = get_square_bg_color(square_node.0);
            commands.entity(entity).insert((
                FlashEffect::new(
                    Color::srgb(0.8, 0.1, 0.1),
                    base_bg,
                    0.5,
                ),
                ShakeEffect::new(8.0, 0.4, Vec2::ZERO),
            ));
        } else {
            // Winning squares: green glow
            commands.entity(entity).insert(
                GlowEffect::new(Color::srgb(0.2, 0.8, 0.2), 0.5, 0.6),
            );
        }
    }
}

/// Apply flash and shake effects to square nodes
fn apply_square_effects(
    mut squares: Query<(
        &SquareNode,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Node,
        Option<&FlashEffect>,
        Option<&ShakeEffect>,
        Option<&GlowEffect>,
    )>,
) {
    for (square_node, mut bg_color, mut border_color, mut node, flash, shake, glow) in squares.iter_mut() {
        // Apply flash effect
        if let Some(flash) = flash {
            bg_color.0 = flash.current_color();
            *border_color = BorderColor::all(flash.current_color());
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
        
        // Apply glow effect (brighten border)
        if let Some(glow) = glow {
            let base_color = get_square_color(square_node.0);
            let intensity = glow.current_intensity();
            let glow_color = lerp_color(
                base_color,
                Color::srgb(0.4, 1.0, 0.4),
                intensity,
            );
            *border_color = BorderColor::all(glow_color);
        }
    }
}
