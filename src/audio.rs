use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::*;

use crate::{GameState, cheese::GotCheesed};

// Audio Channels

#[derive(Resource)]
struct Background;
#[derive(Resource)]
struct Hits;

fn setup(asset_server: Res<AssetServer>, audio: Res<AudioChannel<Background>>) {
    audio
        .play(asset_server.load("2- Dark Fantasy Studio - Start your engine.wav"))
        .fade_in(AudioTween::new(
            Duration::from_secs_f32(3.0),
            AudioEasing::OutPowi(2),
        ))
        .looped();
}

fn on_cheesed(
    _event: On<GotCheesed>,
    hits: Res<AudioChannel<Hits>>,
    asset_server: Res<AssetServer>,
) {
    hits.play(asset_server.load("Female_shout-of-pain_154.wav"));
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), setup)
            .add_audio_channel::<Background>()
            .add_audio_channel::<Hits>()
            .add_observer(on_cheesed);
    }
}
