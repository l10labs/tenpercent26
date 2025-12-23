use bevy::prelude::*;

/// Game configuration constants
#[derive(Resource)]
pub struct GameConfig {
    pub round_duration_secs: f32,
    pub movement_duration_secs: f32,
    pub num_rounds: u32,
    pub starting_chips: u32,
    pub num_bots: u32,
    pub loss_percentage: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            round_duration_secs: 6.0,
            movement_duration_secs: 5.0,
            num_rounds: 12,
            starting_chips: 1000,
            num_bots: 31,
            loss_percentage: 0.10,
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

/// Current round number (1-12)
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

pub fn plugin(app: &mut App) {
    app.init_resource::<GameConfig>()
        .init_resource::<CurrentRound>()
        .insert_resource(PhaseTimer(Timer::from_seconds(5.0, TimerMode::Once)))
        .init_state::<GamePhase>()
        .add_message::<RoundEndedMessage>()
        .add_message::<StartGameMessage>()
        .add_systems(Update, tick_phase_timer.run_if(in_state(GamePhase::Movement)))
        .add_systems(Update, handle_movement_end.run_if(in_state(GamePhase::Movement)))
        .add_systems(OnEnter(GamePhase::Movement), start_movement_phase)
        .add_systems(OnEnter(GamePhase::Locked), process_round)
        .add_systems(OnEnter(GamePhase::Results), start_results_display)
        .add_systems(Update, handle_results_end.run_if(in_state(GamePhase::Results)))
        .add_systems(Update, handle_start_game);
}

fn start_movement_phase(mut timer: ResMut<PhaseTimer>, config: Res<GameConfig>) {
    timer.0 = Timer::from_seconds(config.movement_duration_secs, TimerMode::Once);
}

fn tick_phase_timer(mut timer: ResMut<PhaseTimer>, time: Res<Time>) {
    timer.0.tick(time.delta());
}

fn handle_movement_end(
    timer: Res<PhaseTimer>,
    mut next_state: ResMut<NextState<GamePhase>>,
) {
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

fn start_results_display(mut timer: ResMut<PhaseTimer>, config: Res<GameConfig>) {
    let results_duration = config.round_duration_secs - config.movement_duration_secs;
    timer.0 = Timer::from_seconds(results_duration, TimerMode::Once);
}

fn handle_results_end(
    timer: Res<PhaseTimer>,
    mut next_state: ResMut<NextState<GamePhase>>,
    mut current_round: ResMut<CurrentRound>,
    config: Res<GameConfig>,
    time: Res<Time>,
    mut phase_timer: ResMut<PhaseTimer>,
) {
    phase_timer.0.tick(time.delta());
    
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
) {
    for _ in messages.read() {
        current_round.0 = 1;
        next_state.set(GamePhase::Movement);
    }
}
