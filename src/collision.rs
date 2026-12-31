use bevy::prelude::*;

use crate::player::Player;
use crate::enemy::Enemy;
use crate::score::Score;
use crate::game_state::GameState;
pub struct CollisionPlugin;

fn check_collisions(mut score: ResMut<Score>, mut commands: Commands,
                    players: Query<&Transform, With<Player>>, 
                    enemies: Query<(Entity, &Transform), With<Enemy>>,
                    asset_server: Res<AssetServer>){

    let Ok(player) = players.single() else{
        return;
    };
    for (entity, enemy) in &enemies{
        if player.translation.distance(enemy.translation) < 45.0{
            commands.entity(entity).despawn();
            score.value += 1;
               commands.spawn((
                AudioPlayer::new(asset_server.load("eat.ogg")),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
   
}
impl Plugin for CollisionPlugin{
    fn build(&self, app: &mut App){
        
        app.add_systems(Update, check_collisions.run_if(in_state(GameState::Playing)));
    }
}
