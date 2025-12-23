use bevy::prelude::*;

#[derive(Component)]
pub struct Player(pub u32);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (spawn_player, print_player_count));
}

fn spawn_player(mut commands: Commands) {
    commands.spawn(Player(0));
}

fn print_player_count(query: Query<&Player>) {
    println!("Player count: {}", query.iter().count());
}
