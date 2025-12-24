use bevy::prelude::*;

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
                update_round_display,
                update_square_displays,
                update_square_sizes,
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
        .add_systems(OnEnter(GamePhase::GameOver), capture_final_chips);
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
            BackgroundColor(Color::BLACK),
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
                    font_size: 64.0,
                    ..default()
                },
                TextColor(Color::WHITE),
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
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(if can_afford {
                        Color::WHITE
                    } else {
                        Color::srgb(0.3, 0.3, 0.3)
                    }),
                    BackgroundColor(Color::BLACK),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(if can_afford { "START" } else { "INSUFFICIENT FUNDS" }),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(if can_afford {
                            Color::WHITE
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
            BackgroundColor(Color::BLACK),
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
                        Text::new("2.0s"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // Player chips display
            parent.spawn((
                PlayerChipsText,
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

fn spawn_square_ui(parent: &mut ChildSpawnerCommands, square_id: u8) {
    // Initial size will be updated by update_square_sizes system
    let initial_size = config::SQUARE_MIN_SIZE + config::SQUARE_SIZE_BONUS * 0.5;
    parent
        .spawn((
            SquareNode(square_id),
            Node {
                width: Val::Px(initial_size),
                height: Val::Px(initial_size),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
        ))
        .with_children(|square| {
            // Square number label
            square.spawn((
                Text::new(format!("{}", square_id + 1)),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.4, 0.4, 0.4)),
            ));

            // Total chips in square
            square.spawn((
                SquareTotalText(square_id),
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
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
            ));

            // Player marker circle
            square.spawn((
                PlayerMarker(square_id),
                Node {
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    border: UiRect::all(Val::Px(6.0)),
                    ..default()
                },
                BorderColor::all(Color::NONE),
                BackgroundColor(Color::NONE),
                BorderRadius::all(Val::Px(6.0)),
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
            BackgroundColor(Color::BLACK),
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
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(if can_afford_next {
                        Color::WHITE
                    } else {
                        Color::srgb(0.3, 0.3, 0.3)
                    }),
                    BackgroundColor(Color::BLACK),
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
                            Color::WHITE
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
    mut text: Query<&mut Text, With<PlayerChipsText>>,
) {
    if let (Ok(chips), Ok(mut text)) = (human.single(), text.single_mut()) {
        text.0 = format!("Your Chips: {}", chips.0);
    }
}

fn update_timer_display(
    timer: Res<PhaseTimer>,
    phase: Res<State<GamePhase>>,
    mut text: Query<&mut Text, With<TimerText>>,
) {
    if let Ok(mut text) = text.single_mut() {
        match phase.get() {
            GamePhase::Movement => {
                text.0 = format!("{:.1}s", timer.0.remaining_secs());
            }
            GamePhase::Locked | GamePhase::Results => {
                text.0 = "LOCKED".to_string();
            }
            _ => {
                text.0 = "--".to_string();
            }
        }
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
    mut totals: Query<(&SquareTotalText, &mut Text), Without<SquarePercentText>>,
    mut percents: Query<(&SquarePercentText, &mut Text), Without<SquareTotalText>>,
    mut markers: Query<
        (&PlayerMarker, &mut BackgroundColor, &mut BorderColor),
        (Without<SquareTotalText>, Without<SquarePercentText>),
    >,
) {
    let (human_chips, human_square) = match human.single() {
        Ok(h) => h,
        Err(_) => return,
    };

    for (square, total) in squares.iter() {
        for (text_square, mut text) in totals.iter_mut() {
            if text_square.0 == square.0 {
                text.0 = format!("{}", total.0);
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

        for (marker_square, mut bg_color, mut border_color) in markers.iter_mut() {
            if marker_square.0 == square.0 {
                if human_square.0 == square.0 {
                    bg_color.0 = Color::WHITE;
                    *border_color = BorderColor::all(Color::WHITE);
                } else {
                    bg_color.0 = Color::NONE;
                    *border_color = BorderColor::all(Color::NONE);
                }
            }
        }
    }
}

fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    phase: Res<State<GamePhase>>,
    mut human: Query<&mut CurrentSquare, With<IsHuman>>,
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
    }
}
