use bevy::prelude::*;

// 🟫 Half the floor size: the walls of the game, in world units
pub const ARENA_HALF: Vec2 = Vec2::new(640.0, 360.0);

pub struct ArenaPlugin;

fn spawn_floor(mut commands: Commands, mut floor: ResMut<Assets<Mesh>>, 
               mut material: ResMut<Assets<StandardMaterial>>,){
    commands.spawn((
        
        Mesh3d(floor.add(Plane3d::new(Vec3::Z, ARENA_HALF))),
        MeshMaterial3d(material.add(Color::srgb(0.15,0.15, 0.2))),
        Transform::from_xyz(0.0, 0.0, -25.0),
            
    ));

} 


impl Plugin for ArenaPlugin{
    fn build(&self,app: &mut App){
        app.add_systems(Startup, spawn_floor);
    }
}
