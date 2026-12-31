use bevy::prelude::*;

pub struct MusicPlugin;

fn start_music_system(mut commands: Commands, assets_server: Res<AssetServer>){
    commands.spawn((
        AudioPlayer::new(assets_server.load("music.ogg")),
        PlaybackSettings::LOOP,
    ));
}

impl Plugin for MusicPlugin{
    fn build(&self, app: &mut App){
        app.add_systems(Startup, start_music_system);
    }
}
