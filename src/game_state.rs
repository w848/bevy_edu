use crate::score::Score;
use bevy::prelude::*;
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}
#[derive(Resource)]
struct Countdown(Timer);
pub struct GameStatePlugin;

#[derive(Component)]
struct TimeText;

#[derive(Resource)]
struct Round(u32);

fn say_playing(mut countdown: ResMut<Countdown>, mut round: ResMut<Round>) {
    countdown.0.reset();
    round.0 += 1;
    println!("playing");
}
fn press_esc(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
fn press_r(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::KeyR) {
        next_state.set(GameState::Playing);
    }
}

fn say_game_over(mut commands: Commands, round: ResMut<Round>, score: Res<Score>) {
    commands.spawn((
        Text::new(format!(
            "ROUND {} OVER - Score: {} - R: next round",
            round.0, score.value
        )), // after,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(45.0),
            left: Val::Percent(35.0),
            ..default()
        },
        DespawnOnExit(GameState::GameOver),
    ));
}
fn tick_countdown(
    time: Res<Time>,
    mut countdown: ResMut<Countdown>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    countdown.0.tick(time.delta());
    if countdown.0.just_finished() {
        next_state.set(GameState::GameOver);
    }
}

fn spawn_time_text(mut commands: Commands) {
    commands.spawn((
        TimeText,
        Text::new("Time: 30"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            right: Val::Px(10.0),
            ..default()
        },
    ));
}
fn update_time_text(countdown: Res<Countdown>, mut query: Query<&mut Text, With<TimeText>>) {
    for mut text in &mut query {
        text.0 = format!("Time {:.1}", countdown.0.remaining_secs());
    }
}
fn show_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        ImageNode::new(asset_server.load("menu.png")),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        DespawnOnExit(GameState::Menu), // vanishes when the game starts
    ));
}

fn press_space(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Playing);
    }
}

fn press_m(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::KeyM) {
        next_state.set(GameState::Menu);
    }
}

fn reset_round(mut round: ResMut<Round>) {
    round.0 = 0;
}

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_systems(OnEnter(GameState::Menu), show_menu);
        app.add_systems(OnEnter(GameState::Playing), say_playing);
        app.add_systems(OnEnter(GameState::GameOver), say_game_over);
        app.insert_resource(Round(0));
        app.insert_resource(Countdown(Timer::from_seconds(30.0, TimerMode::Once)));
        app.add_systems(Update, tick_countdown.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, press_r.run_if(in_state(GameState::GameOver)));
        app.add_systems(Update, press_esc);
        app.add_systems(Startup, spawn_time_text);
        app.add_systems(Update, update_time_text);
        app.add_systems(Update, press_space.run_if(in_state(GameState::Menu)));
        app.add_systems(Update, press_m.run_if(not(in_state(GameState::Menu))));
        app.add_systems(OnEnter(GameState::Menu), reset_round);
    }
}
