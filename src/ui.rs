use bevy::prelude::*;

use crate::game::{CurrentRound, GameConfig, GamePhase, PhaseTimer, StartGameMessage};
use crate::player::{ChipStack, CurrentSquare, IsHuman, Player};
use crate::square::{Square, TotalChips};

// UI marker components
#[derive(Component)]
struct UiRoot;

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
struct StartScreen;

#[derive(Component)]
struct GameOverScreen;

#[derive(Component)]
struct GridContainer;

/// Timer for fixed-rate square size updates (4 times per second)
#[derive(Resource)]
struct SquareSizeUpdateTimer(Timer);

impl Default for SquareSizeUpdateTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.25, TimerMode::Repeating))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<SquareSizeUpdateTimer>()
        .add_systems(Startup, (setup_ui, show_start_screen).chain())
        .add_systems(Update, update_player_chips_display)
        .add_systems(Update, update_timer_display)
        .add_systems(Update, update_round_display)
        .add_systems(Update, update_square_displays)
        .add_systems(Update, update_square_sizes)
        .add_systems(Update, handle_keyboard_input)
        .add_systems(Update, handle_start_button)
        .add_systems(Update, handle_restart_button)
        .add_systems(OnExit(GamePhase::WaitingToStart), hide_start_screen)
        .add_systems(OnEnter(GamePhase::GameOver), show_game_over_screen)
        .add_systems(OnExit(GamePhase::GameOver), hide_game_over_screen)
        .add_systems(OnEnter(GamePhase::Movement), reset_player_chips_on_restart);
}

fn setup_ui(mut commands: Commands) {
    // Camera
    commands.spawn(Camera2d);

    // Main UI container
    commands
        .spawn((
            UiRoot,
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
                    // Round display
                    header.spawn((
                        RoundText,
                        Text::new("Round 1/4"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    // Timer display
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

            // Grid container - 2x2 grid where each square scales from inner corner outward
            parent
                .spawn((
                    GridContainer,
                    Node {
                        width: Val::Px(520.0),
                        height: Val::Px(520.0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                ))
                .with_children(|grid| {
                    // Top row
                    grid.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(50.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        // Square 0 (top-left): align to bottom-right (inner corner)
                        spawn_square_cell(row, 0, AlignItems::End, JustifyContent::End);
                        // Square 1 (top-right): align to bottom-left (inner corner)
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
                        // Square 2 (bottom-left): align to top-right (inner corner)
                        spawn_square_cell(row, 2, AlignItems::Start, JustifyContent::End);
                        // Square 3 (bottom-right): align to top-left (inner corner)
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
    // Container cell that positions the square at the inner corner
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
    parent
        .spawn((
            SquareNode(square_id),
            Node {
                width: Val::Px(200.0),
                height: Val::Px(200.0),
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
                Text::new("0%"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
            ));

            // Player marker - a small white circle (using a Node with border-radius effect)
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

fn show_start_screen(mut commands: Commands, ui_root: Query<Entity, With<UiRoot>>) {
    if let Ok(root) = ui_root.single() {
        commands.entity(root).with_children(|parent| {
            parent
                .spawn((
                    StartScreen,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
                ))
                .with_children(|overlay| {
                    // Title
                    overlay.spawn((
                        Text::new("TENPERCENT"),
                        TextFont {
                            font_size: 48.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            margin: UiRect::bottom(Val::Px(40.0)),
                            ..default()
                        },
                    ));

                    // Start button
                    overlay
                        .spawn((
                            StartButton,
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(40.0), Val::Px(16.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(Color::WHITE),
                            BackgroundColor(Color::BLACK),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("START"),
                                TextFont {
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
        });
    }
}

fn hide_start_screen(mut commands: Commands, screen: Query<Entity, With<StartScreen>>) {
    for entity in screen.iter() {
        commands.entity(entity).despawn();
    }
}

fn show_game_over_screen(
    mut commands: Commands,
    ui_root: Query<Entity, With<UiRoot>>,
    human: Query<&ChipStack, With<IsHuman>>,
) {
    let final_chips = human.single().map(|c| c.0).unwrap_or(0);

    if let Ok(root) = ui_root.single() {
        commands.entity(root).with_children(|parent| {
            parent
                .spawn((
                    GameOverScreen,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
                ))
                .with_children(|overlay| {
                    // Game over title
                    overlay.spawn((
                        Text::new("GAME OVER"),
                        TextFont {
                            font_size: 48.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    // Final chips
                    overlay.spawn((
                        Text::new(format!("Final Chips: {}", final_chips)),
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

                    // Profit/loss result
                    let (result_text, result_color) = if final_chips > 1000 {
                        (
                            format!("+{} profit", final_chips - 1000),
                            Color::srgb(0.3, 0.8, 0.3),
                        )
                    } else if final_chips < 1000 {
                        (
                            format!("-{} loss", 1000 - final_chips),
                            Color::srgb(0.8, 0.3, 0.3),
                        )
                    } else {
                        ("Break even".to_string(), Color::srgb(0.6, 0.6, 0.6))
                    };

                    overlay.spawn((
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

                    // Restart button
                    overlay
                        .spawn((
                            RestartButton,
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(40.0), Val::Px(16.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(Color::WHITE),
                            BackgroundColor(Color::BLACK),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("PLAY AGAIN"),
                                TextFont {
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
        });
    }
}

fn hide_game_over_screen(mut commands: Commands, screen: Query<Entity, With<GameOverScreen>>) {
    for entity in screen.iter() {
        commands.entity(entity).despawn();
    }
}

fn reset_player_chips_on_restart(
    mut players: Query<&mut ChipStack, With<Player>>,
    config: Res<GameConfig>,
    round: Res<CurrentRound>,
) {
    // Only reset chips on round 1 (start of new game)
    if round.0 == 1 {
        for mut chips in players.iter_mut() {
            chips.0 = config.starting_chips;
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
    // Only update 10 times per second
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    // Calculate total chips in game
    let total_chips: u32 = players.iter().map(|c| c.0).sum();
    if total_chips == 0 {
        return;
    }

    // Get chip counts per square
    let mut square_chips = [0u32; 4];
    for (square, total) in squares.iter() {
        square_chips[square.0 as usize] = total.0;
    }

    // Calculate sizes - base size plus proportional bonus
    let base_size = 120.0_f32;
    let max_bonus = 100.0_f32;

    for (square_node, mut node) in square_nodes.iter_mut() {
        let chips = square_chips[square_node.0 as usize] as f32;
        let proportion = chips / total_chips as f32;
        let size = base_size + (proportion * max_bonus * 2.0);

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
        // Update total text
        for (text_square, mut text) in totals.iter_mut() {
            if text_square.0 == square.0 {
                text.0 = format!("{}", total.0);
            }
        }

        // Update percent text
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

        // Update marker - show white circle when player is in this square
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
