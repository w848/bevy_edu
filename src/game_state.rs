use bevy::prelude::*;
use crate::score::Score;
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
}
#[derive(Resource)]
struct Countdown(Timer);
pub struct GameStatePlugin;

fn say_playing(mut countdown: ResMut<Countdown>){
        countdown.0.reset();
        println!("playing");

    
}

fn press_r(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>){
    if keys.just_pressed(KeyCode::KeyR){
        next_state.set(GameState::Playing);
    }
}  

fn say_game_over(mut commands: Commands, score: Res<Score>){
    commands.spawn((
    Text::new(format!("GAME OVER: Score --> {} R to replay", score.value)),
    Node{
        position_type: PositionType::Absolute,
        top: Val::Percent(45.0),
        left: Val::Percent(35.0),
        ..default()
    },
    DespawnOnExit(GameState::GameOver),
    ));
}
fn tick_countdown(time: Res<Time>,mut countdown: ResMut<Countdown>,
 mut next_state: ResMut<NextState<GameState>>){
    countdown.0.tick(time.delta());
        if countdown.0.just_finished(){
        next_state.set(GameState::GameOver);
        }
    
}

impl Plugin for GameStatePlugin{
    fn build(&self, app: &mut App){
        
        app.init_state::<GameState>();
        app.add_systems(OnEnter(GameState::Playing), say_playing);
        app.add_systems(OnEnter(GameState::GameOver), say_game_over);
        app.insert_resource(Countdown(Timer::from_seconds(30.0, TimerMode::Once)));
        app.add_systems(Update, tick_countdown.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, press_r.run_if(in_state(GameState::GameOver)));
    }
}
