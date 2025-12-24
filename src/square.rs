use bevy::prelude::*;

use crate::config;
use crate::game::{GameConfig, GamePhase, RoundEndedMessage};
use crate::player::{ChipStack, CurrentSquare, IsBot, IsHuman, Player, PlayerBundle};

/// Marker component for square entities
#[derive(Component)]
pub struct Square(pub u8);

/// Cached total chips in this square (updated each frame during movement)
#[derive(Component)]
pub struct TotalChips(pub u32);

/// Marker for the losing square (highest total)
#[derive(Component)]
#[allow(dead_code)]
pub struct IsLosingSquare;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup_squares)
        .add_systems(Startup, spawn_players)
        .add_systems(
            Update,
            update_square_totals.run_if(in_state(GamePhase::Movement)),
        )
        .add_systems(Update, calculate_round_results);
}

fn setup_squares(mut commands: Commands, config: Res<GameConfig>) {
    for i in 0..config.num_squares {
        commands.spawn((Square(i), TotalChips(0)));
    }
}

fn spawn_players(mut commands: Commands, config: Res<GameConfig>) {
    // Spawn human player in square 0 (starts with entry_cost chips per game)
    commands.spawn((PlayerBundle::new(config.entry_cost, 0), IsHuman));

    // Spawn bots distributed across squares (each bot also has entry_cost chips)
    for i in 0..config.num_bots {
        let square = (i as u8) % config.num_squares;
        commands.spawn((PlayerBundle::new(config.entry_cost, square), IsBot));
    }
}

fn update_square_totals(
    players: Query<(&ChipStack, &CurrentSquare), With<Player>>,
    mut squares: Query<(&Square, &mut TotalChips)>,
) {
    // Reset totals
    for (_, mut total) in squares.iter_mut() {
        total.0 = 0;
    }

    // Sum chips per square
    for (chips, current_square) in players.iter() {
        for (square, mut total) in squares.iter_mut() {
            if square.0 == current_square.0 {
                total.0 += chips.0;
            }
        }
    }
}

fn calculate_round_results(
    mut messages: MessageReader<RoundEndedMessage>,
    mut players: Query<(&mut ChipStack, &CurrentSquare), With<Player>>,
    config: Res<GameConfig>,
) {
    for _ in messages.read() {
        // First, calculate totals for each square
        let mut square_totals = vec![0u32; config::NUM_SQUARES as usize];
        for (chips, current_square) in players.iter() {
            square_totals[current_square.0 as usize] += chips.0;
        }

        // Find the losing square (highest total)
        let losing_square = square_totals
            .iter()
            .enumerate()
            .max_by_key(|(_, total)| *total)
            .map(|(idx, _)| idx)
            .unwrap_or(0);

        // Calculate total chips lost and total chips in winning squares
        let mut total_lost: u32 = 0;
        let mut total_in_winning_squares: u32 = 0;

        for (chips, current_square) in players.iter() {
            if current_square.0 as usize == losing_square {
                total_lost += (chips.0 as f32 * config.loss_percentage) as u32;
            } else {
                total_in_winning_squares += chips.0;
            }
        }

        // Two-pass approach: first calculate, then apply
        let player_data: Vec<_> = players
            .iter()
            .map(|(chips, square)| (chips.0, square.0))
            .collect();

        // Calculate new chip values
        let mut idx = 0;
        for (mut chips, current_square) in players.iter_mut() {
            if current_square.0 as usize == losing_square {
                // Lose configured percentage
                let loss = (chips.0 as f32 * config.loss_percentage) as u32;
                chips.0 = chips.0.saturating_sub(loss);
            } else if total_in_winning_squares > 0 {
                // Gain proportional share
                let original_chips = player_data[idx].0;
                let share =
                    (total_lost as f64 * original_chips as f64 / total_in_winning_squares as f64)
                        as u32;
                chips.0 += share;
            }
            idx += 1;
        }

        info!(
            "Round ended: Square {} lost (had {} chips). {} chips redistributed.",
            losing_square + 1,
            square_totals[losing_square],
            total_lost
        );
    }
}
