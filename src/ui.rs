use bevy::prelude::*;

use crate::game::{CurrentRound, GameConfig, GamePhase, PhaseTimer, StartGameMessage};
use crate::player::{ChipStack, CurrentSquare, IsHuman};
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
#[allow(dead_code)]
struct SquareUi(u8);

#[derive(Component)]
struct SquareTotalText(u8);

#[derive(Component)]
struct SquarePercentText(u8);

#[derive(Component)]
struct PlayerMarker(u8);

#[derive(Component)]
struct StartButton;

#[derive(Component)]
struct StartScreen;

#[derive(Component)]
struct GameOverScreen;

#[derive(Component)]
struct GameOverText;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup_ui)
        .add_systems(Update, update_player_chips_display)
        .add_systems(Update, update_timer_display)
        .add_systems(Update, update_round_display)
        .add_systems(Update, update_square_displays)
        .add_systems(Update, handle_keyboard_input)
        .add_systems(Update, handle_start_button)
        .add_systems(OnEnter(GamePhase::WaitingToStart), show_start_screen)
        .add_systems(OnExit(GamePhase::WaitingToStart), hide_start_screen)
        .add_systems(OnEnter(GamePhase::GameOver), show_game_over_screen)
        .add_systems(OnExit(GamePhase::GameOver), hide_game_over_screen);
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
                        Text::new("Round 1/12"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    // Timer display
                    header.spawn((
                        TimerText,
                        Text::new("5.0s"),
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
                    width: Val::Px(500.0),
                    height: Val::Px(500.0),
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
                        spawn_square_ui(row, 0);
                        spawn_square_ui(row, 1);
                    });

                    // Bottom row
                    grid.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(50.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|row| {
                        spawn_square_ui(row, 2);
                        spawn_square_ui(row, 3);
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

fn spawn_square_ui(parent: &mut ChildSpawnerCommands, square_id: u8) {
    parent
        .spawn((
            SquareUi(square_id),
            Node {
                width: Val::Percent(50.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::all(Val::Px(4.0)),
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
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.4, 0.4, 0.4)),
            ));

            // Total chips in square
            square.spawn((
                SquareTotalText(square_id),
                Text::new("0"),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Player percentage / marker
            square.spawn((
                SquarePercentText(square_id),
                Text::new("0%"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.6)),
            ));

            // Player marker (dot when player is in this square)
            square.spawn((
                PlayerMarker(square_id),
                Text::new(""),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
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
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
                ))
                .with_children(|overlay| {
                    overlay
                        .spawn((
                            StartButton,
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(40.0), Val::Px(20.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BorderColor::all(Color::WHITE),
                            BackgroundColor(Color::BLACK),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("START GAME"),
                                TextFont {
                                    font_size: 32.0,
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
                    overlay.spawn((
                        Text::new("GAME OVER"),
                        TextFont {
                            font_size: 48.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    overlay.spawn((
                        GameOverText,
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

                    let result = if final_chips > 1000 {
                        format!("+{} profit!", final_chips - 1000)
                    } else if final_chips < 1000 {
                        format!("-{} loss", 1000 - final_chips)
                    } else {
                        "Break even!".to_string()
                    };

                    overlay.spawn((
                        Text::new(result),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(if final_chips >= 1000 {
                            Color::srgb(0.3, 0.8, 0.3)
                        } else {
                            Color::srgb(0.8, 0.3, 0.3)
                        }),
                    ));
                });
        });
    }
}

fn hide_game_over_screen(mut commands: Commands, screen: Query<Entity, With<GameOverScreen>>) {
    for entity in screen.iter() {
        commands.entity(entity).despawn();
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

fn update_square_displays(
    squares: Query<(&Square, &TotalChips)>,
    human: Query<(&ChipStack, &CurrentSquare), With<IsHuman>>,
    mut totals: Query<(&SquareTotalText, &mut Text), Without<SquarePercentText>>,
    mut percents: Query<(&SquarePercentText, &mut Text), Without<SquareTotalText>>,
    mut markers: Query<(&PlayerMarker, &mut Text), (Without<SquareTotalText>, Without<SquarePercentText>)>,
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
                    text.0 = "0%".to_string();
                }
            }
        }

        // Update marker
        for (marker_square, mut text) in markers.iter_mut() {
            if marker_square.0 == square.0 {
                if human_square.0 == square.0 {
                    text.0 = "●".to_string();
                } else {
                    text.0 = "".to_string();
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
