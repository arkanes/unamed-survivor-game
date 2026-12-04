use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy_embedded_assets::EmbeddedAssetPlugin;
use bevy_pixcam::{PixelViewport, PixelZoom};
use bevy_spritesheet_animation::plugin::SpritesheetAnimationPlugin;

mod cheese;
mod hud;
mod sophie;
mod splash;

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, PixelZoom::Fixed(1), PixelViewport));
}

// Enum that will be used as a global state for the game
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
enum GameState {
    #[default]
    Splash, // loading screen
    Game,     // actually playing
    GameOver, // you died
    Paused,   // pause / menu / etc
}

#[derive(Resource)]
struct Scoring {
    times_cheeseed: u32,
}

fn main() {
    App::new()
        // Note that order matters here
        .add_plugins(EmbeddedAssetPlugin {
            mode: bevy_embedded_assets::PluginMode::ReplaceAndFallback {
                path: "assets".to_string(),
            },
        })
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "src/assets".into(),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(bevy_pixcam::PixelCameraPlugin)
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::WHITE))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(SpritesheetAnimationPlugin)
        .add_plugins((sophie::PlayerPlugin, cheese::CheesePlugin, hud::HudPlugin))
        .add_systems(Startup, setup_camera)
        .add_plugins((splash::splash_plugin,))
        .insert_resource(Scoring { times_cheeseed: 0 })
        .run();
}
