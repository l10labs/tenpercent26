//! UI Module - Bevy UI for the TenPercent game
//!
//! This module is organized into:
//! - `theme`: Colors, typography, and styling constants
//! - `components`: Reusable UI building blocks (functions returning `impl Bundle`)
//! - `views`: Complete screen layouts composed from components
//!
//! ## Architecture
//!
//! Following Bevy's component pattern, UI elements are created as functions
//! that return `impl Bundle`. This allows for declarative composition using
//! the `children!` macro:
//!
//! ```rust,ignore
//! commands.spawn((
//!     root_container(),
//!     children![
//!         brand("10%"),
//!         chip_block_static("CHIPS", 1000),
//!     ],
//! ));
//! ```

pub mod components;
pub mod theme;
pub mod views;

use bevy::prelude::*;

use crate::animation::{
    AnimatedValue, CountdownAnimation, DangerState, FlashEffect, GlowEffect, ShakeEffect,
    get_timer_color, lerp_color,
};
use crate::config;
use crate::game::{CurrentRound, GameConfig, GamePhase, PhaseTimer, StartGameMessage};
use crate::player::{ChipStack, CurrentSquare, IsHuman, Player};
use crate::square::{Square, TotalChips};

// Re-export commonly used items
pub use components::*;
pub use theme::format_number;
pub use views::*;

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
pub struct FinalChipCount(pub u32);

/// Stores the last pressed key for highlight effect
#[derive(Resource, Default)]
struct LastKeyPress {
    square: Option<u8>,
    timer: f32,
}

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
        .add_systems(OnEnter(ViewState::Title), views::spawn_title_view)
        .add_systems(OnExit(ViewState::Title), despawn_view::<TitleView>)
        .add_systems(Update, handle_start_button.run_if(in_state(ViewState::Title)))
        // Game view
        .add_systems(OnEnter(ViewState::Game), views::spawn_game_view)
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
        .add_systems(OnEnter(ViewState::GameOver), views::spawn_game_over_view)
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

fn despawn_with_children(
    commands: &mut Commands,
    entity: Entity,
    children_query: &Query<&Children>,
) {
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

fn capture_final_chips(human: Query<&ChipStack, With<IsHuman>>, mut final_chips: ResMut<FinalChipCount>) {
    if let Ok(chips) = human.single() {
        final_chips.0 = chips.0;
    }
}

// =============================================================================
// Button Handlers
// =============================================================================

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
        anim.set_target(chips.0);
        let display_value = anim.display_value();
        text.0 = format_number(display_value);

        let diff = chips.0 as f32 - anim.current;
        if diff > 10.0 {
            color.0 = theme::highlight();
        } else if diff < -10.0 {
            color.0 = theme::primary();
        } else {
            color.0 = theme::white();
        }
    }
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
                color.0 = theme::primary();
            }
            _ => {
                text.0 = "--".to_string();
                color.0 = theme::white();
            }
        }
    }
}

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

        if current_second != anim.last_second && current_second >= 0 {
            anim.last_second = current_second;
            anim.pulse_timer.reset();
        }

        anim.pulse_timer.tick(time.delta());

        let base_size = theme::font_size::INFO;
        let boundary_pulse = if !anim.pulse_timer.is_finished() {
            let t = anim.pulse_timer.fraction();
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
                color.0 = theme::primary();
            }
            GamePhase::Locked => {
                text.0 = "LOCKED".to_string();
                color.0 = theme::highlight();
            }
            GamePhase::Results => {
                text.0 = "RESULTS".to_string();
                color.0 = theme::white();
            }
            _ => {
                text.0 = "--".to_string();
                color.0 = theme::white();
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
        let flex_grow = 0.5 + (proportion * 1.5);
        node.flex_grow = flex_grow;
    }
}

fn update_square_displays(
    squares: Query<(&Square, &TotalChips)>,
    human: Query<(&ChipStack, &CurrentSquare), With<IsHuman>>,
    mut totals: Query<
        (&SquareTotalText, &mut Text, &mut AnimatedValue),
        Without<SquarePercentText>,
    >,
    mut percents: Query<
        (&SquarePercentText, &mut Text, &mut TextColor),
        (Without<SquareTotalText>, Without<SquareIdText>),
    >,
    mut markers: Query<
        (
            &PlayerMarker,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut PlayerMarkerAnimation,
        ),
        (
            Without<SquareTotalText>,
            Without<SquarePercentText>,
            Without<SquareNode>,
            Without<SquareAccentBar>,
        ),
    >,
    mut square_nodes: Query<
        (&SquareNode, &mut BackgroundColor),
        (Without<PlayerMarker>, Without<SquareAccentBar>),
    >,
    mut accent_bars: Query<
        (&SquareAccentBar, &mut BackgroundColor),
        (Without<SquareNode>, Without<PlayerMarker>),
    >,
    mut id_texts: Query<
        (&SquareIdText, &mut TextColor),
        (Without<SquarePercentText>, Without<SquareTotalText>),
    >,
    mut total_colors: Query<
        (&SquareTotalText, &mut TextColor),
        (Without<SquarePercentText>, Without<SquareIdText>),
    >,
    danger: Res<DangerState>,
) {
    let (human_chips, human_square) = match human.single() {
        Ok(h) => h,
        Err(_) => return,
    };

    for (square, total) in squares.iter() {
        let is_active = human_square.0 == square.0;
        let is_losing = danger.losing_square == Some(square.0);

        // Update square background
        for (node, mut bg) in square_nodes.iter_mut() {
            if node.0 == square.0 {
                if is_losing {
                    bg.0 = theme::black();
                } else if is_active {
                    bg.0 = theme::highlight();
                } else {
                    bg.0 = theme::white();
                }
            }
        }

        // Update accent bar
        for (bar, mut bg) in accent_bars.iter_mut() {
            if bar.0 == square.0 {
                if is_losing {
                    bg.0 = theme::primary();
                } else if is_active {
                    bg.0 = theme::black();
                } else {
                    bg.0 = theme::light_gray();
                }
            }
        }

        // Update ID text color
        for (id_text, mut color) in id_texts.iter_mut() {
            if id_text.0 == square.0 {
                if is_losing {
                    color.0 = theme::primary();
                } else if is_active {
                    color.0 = theme::black();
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
                    color.0 = theme::white();
                } else {
                    color.0 = theme::black();
                }
            }
        }

        // Update percentage text
        for (text_square, mut text, mut color) in percents.iter_mut() {
            if text_square.0 == square.0 {
                if is_active && total.0 > 0 {
                    let percent = (human_chips.0 as f32 / total.0 as f32 * 100.0) as u32;
                    text.0 = format!("{}%", percent);
                    color.0 = theme::black();
                } else {
                    text.0 = "0%".to_string();
                    if is_losing {
                        color.0 = theme::primary();
                    } else {
                        color.0 = theme::gray();
                    }
                }
            }
        }

        // Update player markers
        for (marker_square, mut bg_color, mut border_color, mut marker_anim) in markers.iter_mut() {
            if marker_square.0 == square.0 {
                if human_square.0 == square.0 {
                    if marker_anim.target_square != square.0 {
                        marker_anim.current_square = marker_anim.target_square;
                        marker_anim.target_square = square.0;
                        marker_anim.progress = 0.0;
                    }
                    let alpha = marker_anim.progress.min(1.0);
                    let marker_color = if is_losing {
                        theme::primary()
                    } else {
                        theme::black()
                    };
                    bg_color.0 = marker_color.with_alpha(alpha);
                    *border_color = BorderColor::all(marker_color.with_alpha(alpha));
                } else {
                    let alpha = (1.0 - marker_anim.progress).max(0.0);
                    if marker_anim.current_square == square.0 && marker_anim.target_square != square.0 {
                        bg_color.0 = theme::black().with_alpha(alpha * 0.3);
                        *border_color = BorderColor::all(theme::black().with_alpha(alpha * 0.3));
                    } else {
                        bg_color.0 = Color::NONE;
                        *border_color = BorderColor::all(Color::NONE);
                    }
                }
            }
        }
    }
}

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

fn update_square_danger_visuals(
    danger: Res<DangerState>,
    phase: Res<State<GamePhase>>,
    flash_squares: Query<(&SquareNode, &FlashEffect)>,
) {
    if *phase.get() == GamePhase::Results || *phase.get() == GamePhase::Locked {
        return;
    }

    let _flashing: Vec<u8> = flash_squares.iter().map(|(s, _)| s.0).collect();
    let _ = danger;
}

fn update_player_marker_animation(time: Res<Time>, mut markers: Query<&mut PlayerMarkerAnimation>) {
    for mut anim in markers.iter_mut() {
        if anim.progress < 1.0 {
            anim.progress += time.delta_secs() * 5.0;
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
        last_key.square = Some(square);
        last_key.timer = 0.3;
    }
}

fn update_key_highlights(
    time: Res<Time>,
    mut last_key: ResMut<LastKeyPress>,
    mut _squares: Query<(&KeyHighlight, &mut Node)>,
) {
    if last_key.timer > 0.0 {
        last_key.timer -= time.delta_secs();
        if last_key.timer <= 0.0 {
            last_key.square = None;
        }
    }
}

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

fn trigger_results_effects(
    mut commands: Commands,
    squares: Query<(Entity, &Square, &TotalChips)>,
    square_nodes: Query<(Entity, &SquareNode)>,
) {
    let mut max_chips = 0u32;
    let mut losing_square_id = None;

    for (_, square, total) in squares.iter() {
        if total.0 > max_chips {
            max_chips = total.0;
            losing_square_id = Some(square.0);
        }
    }

    for (entity, square_node) in square_nodes.iter() {
        if Some(square_node.0) == losing_square_id {
            commands.entity(entity).insert((
                FlashEffect::new(theme::primary(), theme::black(), 0.5),
                ShakeEffect::new(8.0, 0.4, Vec2::ZERO),
            ));
        } else {
            commands
                .entity(entity)
                .insert(GlowEffect::new(theme::highlight(), 0.5, 0.6));
        }
    }
}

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
        if let Some(flash) = flash {
            bg_color.0 = flash.current_color();
        }

        if let Some(shake) = shake {
            let offset = shake.current_offset();
            node.margin = UiRect {
                left: Val::Px(offset.x),
                top: Val::Px(offset.y),
                ..default()
            };
        } else {
            node.margin = UiRect::default();
        }

        if let Some(glow) = glow {
            let intensity = glow.current_intensity();
            let glow_color = lerp_color(theme::white(), theme::highlight(), intensity);
            bg_color.0 = glow_color;
        }
    }
}
