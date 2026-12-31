use bevy::prelude::*;
use crate::game_state::GameState;

use crate::arena::ARENA_HALF;

const ENEMY_HALF: f32 = 20.0;   // enemy cubes are 40 wide
// 🌀 standing on a corner, the tip is half × √3 ≈ 34.6 below the center:
//    lift the center so the tip just touches the floor (floor is at z = -25)
const ENEMY_Z: f32 = ENEMY_HALF * 1.732 - 25.0;
#[derive(Component)]
pub struct Enemy{
    speed: Vec2,   
}

#[derive(Resource)]
pub struct SpeedUpTimer(Timer);

#[derive(Debug, Resource)]
struct EnemySpeed(Vec2);


pub struct EnemyPlugin;



fn spawn_enemies(mut commands: Commands, speed_res: Res<EnemySpeed>, 
                 mut meshes: ResMut<Assets<Mesh>>, 
                 mut materials: ResMut<Assets<StandardMaterial>>){
    
        for (x, color) in [
            (-300.0, Color::srgb(0.2, 0.4, 1.0)),
                (0.0, Color::srgb(0.2, 1.0, 0.4)),
              (300.0, Color::srgb(1.0, 0.8, 0.2)),
        ]{
        commands.spawn((
            Enemy { speed: speed_res.0 },
            Mesh3d(meshes.add(Cuboid::new(40.0, 40.0, 40.0))),
            MeshMaterial3d(materials.add(color)),            
            // 🌀 tilt once: the corner-to-corner diagonal (1,1,1) now points up (+Z)
            Transform::from_xyz(x, 200.0, ENEMY_Z)
                .with_rotation(Quat::from_rotation_arc(Vec3::ONE.normalize(), Vec3::Z)),

        ));
    }
}
fn respawn_wave(commands: Commands, enemies: Query<&Enemy>,
                speed_res: Res<EnemySpeed>, 
                meshes: ResMut<Assets<Mesh>>, 
                materials: ResMut<Assets<StandardMaterial>>,){
    if enemies.is_empty(){
        spawn_enemies(commands, speed_res, meshes, materials);
    }
}

fn move_enemies(time: Res<Time>, mut query: Query<(&mut Transform, &mut Enemy)>){
    let limit = ARENA_HALF - Vec2::splat(ENEMY_HALF);

    for (mut transform, mut enemy) in &mut query{
        // move x and y at once: position + speed × time
        let position = transform.translation.truncate() + enemy.speed * time.delta_secs();

        // hit a wall → flip only that axis
        if position.x.abs() > limit.x {
            enemy.speed.x = -enemy.speed.x;
        }
        if position.y.abs() > limit.y {
            enemy.speed.y = -enemy.speed.y;
        }

        // stay on the floor, standing on the tip
        transform.translation = position.clamp(-limit, limit).extend(ENEMY_Z);
    }
}

fn speed_up(time: Res<Time>, mut timer: ResMut<SpeedUpTimer>, mut query: Query<&mut Enemy>,
mut speed_res: ResMut<EnemySpeed>){
    timer.0.tick(time.delta());
    if timer.0.just_finished(){
        speed_res.0 *= 1.1;
        for mut enemy in &mut query{       
            enemy.speed *= 1.1;
        }

            
        
    }
}
fn reset_enemies(mut commands: Commands, enemies: Query<Entity, With<Enemy>>){
    // 🧹 every new round: clear the old wave (respawn_wave sends a fresh one)
    for enemy in enemies{
        commands.entity(enemy).despawn();
    }
}

fn reset_difficulty(mut speed_res: ResMut<EnemySpeed>, mut timer: ResMut<SpeedUpTimer>){
    // 🐢 only for a brand-new run (from the menu): back to slow
    timer.0.reset();
    speed_res.0 = Vec2::new(150.0, 100.0);
}

fn spin_enemies(time: Res<Time>, mut query: Query<&mut Transform, With<Enemy>>){
    for mut transform in &mut query{
        // 🌀 spin like a toupie around the vertical axis (Z points up, off the floor)
        transform.rotate_z(4.0 * time.delta_secs());
    }
}

impl Plugin for EnemyPlugin{
        fn build(&self, app: &mut App){
        app.add_systems(Startup, spawn_enemies);
        app.add_systems(Update, (move_enemies, respawn_wave, speed_up, spin_enemies)
            .run_if(in_state(GameState::Playing)));
        app.add_systems(OnEnter(GameState::Playing), reset_enemies);
        app.add_systems(OnEnter(GameState::Menu), reset_difficulty);
        app.insert_resource(EnemySpeed(Vec2::new(150.0, 100.0)));
        app.insert_resource(SpeedUpTimer(Timer::from_seconds(5.0, TimerMode::Repeating)));
    }
}
