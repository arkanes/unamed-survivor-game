use std::time::Duration;

use bevy::{prelude::*, ui::update};
use bevy_kira_audio::prelude::*;

use crate::{GameState, cheese::GotCheesed};

// Audio Channels

#[derive(Resource)]
struct Background;
#[derive(Resource)]
struct Hits;

#[derive(Resource)]
struct VolumeSliders {
    master_slider: f32,
    bg_slider: f32,
    hit_slider: f32,
}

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

fn update_audio_volume(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut sliders: ResMut<VolumeSliders>,
    bg: Res<AudioChannel<Background>>,
    hits: Res<AudioChannel<Hits>>,
) {
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        sliders.master_slider += 1.0;
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        sliders.master_slider -= 1.0;
    }

    if keyboard.just_pressed(KeyCode::ArrowRight) {
        if keyboard.pressed(KeyCode::ShiftLeft) {
            sliders.hit_slider += 1.0;
        } else {
            sliders.bg_slider += 1.0;
        }
    }
    if keyboard.just_pressed(KeyCode::ArrowLeft) {
        if keyboard.pressed(KeyCode::ShiftLeft) {
            sliders.hit_slider -= 1.0;
        } else {
            sliders.bg_slider -= 1.0;
        }
    }

    sliders.master_slider = sliders.master_slider.clamp(0.0, 100.0);
    sliders.bg_slider = sliders.bg_slider.clamp(0.0, 100.0);
    let master_db = squared(sliders.master_slider);
    let bg_db = log(sliders.bg_slider);
    let final_bg_db = master_db + bg_db;

    info!(
        "bg: {} [master: {}% {}dB bg: {}% {}dB]",
        final_bg_db, sliders.master_slider, master_db, sliders.bg_slider, bg_db
    );

    bg.set_volume(final_bg_db);

    let hits_db = log(sliders.hit_slider);
    let final_hits_db = master_db + hits_db;

    info!(
        "hit: {} [master: {}% {}dB bg: {}% {}dB]",
        final_hits_db, sliders.master_slider, master_db, sliders.hit_slider, hits_db
    );
    hits.set_volume(final_hits_db);
}

// volume -> db curves from https://frequencydetector.com/volume-percentage-calculator/
fn squared(perc: f32) -> f32 {
    40.0 * (perc / 100.0).log10()
}

fn linear(perc: f32) -> f32 {
    20.0 * (perc / 100.0).log10()
}

fn log(perc: f32) -> f32 {
    -60.0 * (1.0 - perc / 100.0)
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        let volumes = VolumeSliders {
            master_slider: 100.0,
            bg_slider: 100.0,
            hit_slider: 100.0,
            // master: VolumeControlBuilder::new(1.0),
            // bg: VolumeControlBuilder::new(1.0),
        };

        let bg = AudioTrack::new();
        // .with_effect(volumes.master)
        // .with_effect(volumes.bg);

        app.add_systems(OnEnter(GameState::Game), setup)
            .insert_resource(volumes)
            .add_systems(Update, update_audio_volume)
            .add_audio_channel_with_track::<Background>(bg)
            .add_audio_channel::<Hits>()
            .add_observer(on_cheesed);
    }
}
