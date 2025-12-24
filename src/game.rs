use bevy::prelude::*;

use crate::config;

/// Game configuration - runtime resource initialized from config constants
#[derive(Resource)]
pub struct GameConfig {
    pub movement_duration_secs: f32,
    pub num_rounds: u32,
    pub entry_cost: u32,
    pub num_bots: u32,
    pub num_squares: u8,
    pub loss_percentage: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            movement_duration_secs: config::MOVEMENT_DURATION_SECS,
            num_rounds: config::NUM_ROUNDS,
            entry_cost: config::ENTRY_COST,
            num_bots: config::NUM_BOTS,
            num_squares: config::NUM_SQUARES,
            loss_percentage: config::LOSS_PERCENTAGE,
        }
    }
}

/// Player's persistent wallet - chips that persist between games
#[derive(Resource)]
pub struct PlayerWallet {
    pub chips: u32,
}

impl Default for PlayerWallet {
    fn default() -> Self {
        Self {
            chips: config::INITIAL_WALLET_CHIPS,
        }
    }
}

/// Current phase of the game round
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GamePhase {
    #[default]
    WaitingToStart,
    Movement,
    Locked,
    Results,
    GameOver,
}

/// Timer for the current phase
#[derive(Resource)]
pub struct PhaseTimer(pub Timer);

/// Current round number (1-based)
#[derive(Resource)]
pub struct CurrentRound(pub u32);

impl Default for CurrentRound {
    fn default() -> Self {
        Self(1)
    }
}

/// Message fired when a round ends and results should be calculated
#[derive(Message)]
pub struct RoundEndedMessage;

/// Message fired when the game should start
#[derive(Message)]
pub struct StartGameMessage;

/// Message fired when game ends and winnings should be collected
#[derive(Message)]
pub struct CollectWinningsMessage {
    pub final_chips: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<GameConfig>()
        .init_resource::<CurrentRound>()
        .init_resource::<PlayerWallet>()
        .insert_resource(PhaseTimer(Timer::from_seconds(
            config::MOVEMENT_DURATION_SECS,
            TimerMode::Once,
        )))
        .init_state::<GamePhase>()
        .add_message::<RoundEndedMessage>()
        .add_message::<StartGameMessage>()
        .add_message::<CollectWinningsMessage>()
        .add_systems(
            Update,
            tick_phase_timer.run_if(in_state(GamePhase::Movement)),
        )
        .add_systems(
            Update,
            handle_movement_end.run_if(in_state(GamePhase::Movement)),
        )
        .add_systems(OnEnter(GamePhase::Movement), start_movement_phase)
        .add_systems(OnEnter(GamePhase::Locked), process_round)
        .add_systems(OnEnter(GamePhase::Results), start_results_display)
        .add_systems(
            Update,
            handle_results_end.run_if(in_state(GamePhase::Results)),
        )
        .add_systems(Update, handle_start_game)
        .add_systems(Update, handle_collect_winnings);
}

fn start_movement_phase(mut timer: ResMut<PhaseTimer>, config: Res<GameConfig>) {
    timer.0 = Timer::from_seconds(config.movement_duration_secs, TimerMode::Once);
}

fn tick_phase_timer(mut timer: ResMut<PhaseTimer>, time: Res<Time>) {
    timer.0.tick(time.delta());
}

fn handle_movement_end(timer: Res<PhaseTimer>, mut next_state: ResMut<NextState<GamePhase>>) {
    if timer.0.just_finished() {
        next_state.set(GamePhase::Locked);
    }
}

fn process_round(
    mut next_state: ResMut<NextState<GamePhase>>,
    mut round_ended: MessageWriter<RoundEndedMessage>,
) {
    // Fire message so chip calculation systems can respond
    round_ended.write(RoundEndedMessage);
    // Immediately transition to results
    next_state.set(GamePhase::Results);
}

fn start_results_display(mut timer: ResMut<PhaseTimer>) {
    timer.0 = Timer::from_seconds(config::RESULTS_DURATION_SECS, TimerMode::Once);
}

fn handle_results_end(
    mut timer: ResMut<PhaseTimer>,
    mut next_state: ResMut<NextState<GamePhase>>,
    mut current_round: ResMut<CurrentRound>,
    config: Res<GameConfig>,
    time: Res<Time>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        current_round.0 += 1;

        if current_round.0 > config.num_rounds {
            next_state.set(GamePhase::GameOver);
        } else {
            next_state.set(GamePhase::Movement);
        }
    }
}

fn handle_start_game(
    mut messages: MessageReader<StartGameMessage>,
    mut next_state: ResMut<NextState<GamePhase>>,
    mut current_round: ResMut<CurrentRound>,
    mut wallet: ResMut<PlayerWallet>,
    config: Res<GameConfig>,
) {
    for _ in messages.read() {
        // Check if player can afford to play
        if wallet.chips >= config.entry_cost {
            // Deduct entry cost
            wallet.chips -= config.entry_cost;
            current_round.0 = 1;
            next_state.set(GamePhase::Movement);
        }
    }
}

fn handle_collect_winnings(
    mut messages: MessageReader<CollectWinningsMessage>,
    mut wallet: ResMut<PlayerWallet>,
) {
    for msg in messages.read() {
        // Add the final chips from the game back to wallet
        wallet.chips += msg.final_chips;
    }
}
