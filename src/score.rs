use bevy::prelude::*;
use crate::game_state::GameState;
#[derive(Component)]
struct ScoreText;

#[derive(Resource)]
pub struct Score{
    pub value: u32,
}

pub struct ScorePlugin;


fn spawn_score_text(mut commands: Commands, score: Res<Score>){
    commands.spawn((
        ScoreText,
        Text::new(format!("Score: {}", score.value)),
    ));
}

fn update_score_text(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>){
    for mut text in &mut query{
        text.0 = format!("Score: {}", score.value);
    }
}
fn reset_score(mut score: ResMut<Score>){
    score.value = 0;

}
impl Plugin for ScorePlugin{
    fn build(&self, app: &mut App){
        app.add_systems(Startup, spawn_score_text);
        app.add_systems(Update, update_score_text);
        app.add_systems(OnEnter(GameState::Playing), reset_score);
        app.insert_resource(Score { value: 0});
    }
}
