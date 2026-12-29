use bevy::prelude::*;
use crate::game_state::GameState;
use crate::arena::ARENA_HALF;


const SPEED: f32 = 300.0;
const HALF: f32 = 25.0;
#[derive(Component)]
pub struct Player;

pub struct PlayerPlugin;

fn spawn_player(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, 
                mut materials: ResMut<Assets<StandardMaterial>>,){
    commands.spawn((
        Player, 
        Mesh3d(meshes.add(Cuboid::new(50.0,50.0,50.0))),
        MeshMaterial3d(materials.add(Color::srgb(1.0,0.2,0.2))),
        Transform::from_xyz(0.0,0.0,0.0)
    ));
}
fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
    ){
    let limit = ARENA_HALF - Vec2::splat(HALF);

    for mut transform in &mut query{
        if keys.pressed(KeyCode::ArrowRight){
            transform.translation.x += SPEED * time.delta_secs();        
        }
        if keys.pressed(KeyCode::ArrowLeft){
            transform.translation.x -= SPEED * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowUp){
            transform.translation.y += SPEED * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowDown){
            transform.translation.y -= SPEED * time.delta_secs();
        }
        transform.translation.x = transform.translation.x.clamp(-limit.x, limit.x);
        transform.translation.y = 
            transform.translation.y.clamp(-limit.y, limit.y);

    }
    
    
}

impl Plugin for PlayerPlugin{
    fn build(&self, app: &mut App){
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, move_player.run_if(in_state(GameState::Playing)));        
    }
    


}
