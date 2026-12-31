use bevy::prelude::*;
mod camera;
mod player;
mod enemy;
mod collision;
mod score;
mod game_state;
mod arena;
mod music;


use crate::camera::CameraPlugin;
use crate::player::PlayerPlugin;
use crate::enemy::EnemyPlugin;
use crate::collision::CollisionPlugin;
use crate::score::ScorePlugin;
use crate::game_state::GameStatePlugin;
use crate::arena::ArenaPlugin;
use crate::music::MusicPlugin;

fn main() {
    App::new().add_plugins((
        DefaultPlugins, 
        CameraPlugin, 
        PlayerPlugin, 
        EnemyPlugin,
        CollisionPlugin,
        ScorePlugin,
        GameStatePlugin,
        ArenaPlugin,
        MusicPlugin,
    )).run();
}
