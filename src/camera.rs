use bevy::prelude::*;

pub struct CameraPlugin;

fn spawn_camera(mut commands: Commands){
    commands.spawn((
        Camera3d::default(),    
        Transform::from_xyz(0.0, -400.0, 800.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_light(mut commands: Commands){
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(200.0, 300.0, 500.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

impl Plugin for CameraPlugin{

    fn build(&self, app: &mut App){
        app.add_systems(Startup, spawn_camera);
        app.add_systems(Startup, spawn_light);
    }
   
}
