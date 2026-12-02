use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy_embedded_assets::EmbeddedAssetPlugin;
use bevy_pixcam::{PixelCameraPlugin, PixelViewport, PixelZoom};
use bevy_spritesheet_animation::plugin::SpritesheetAnimationPlugin;

mod cheese;
mod sophie;
mod splash;
fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        PixelZoom::FitSize {
            width: 640,
            height: 360,
        },
        PixelViewport,
    ));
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
        .add_plugins(PixelCameraPlugin)
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::WHITE))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(SpritesheetAnimationPlugin)
        .add_plugins((sophie::PlayerPlugin, cheese::CheesePlugin))
        .add_systems(Startup, setup_camera)
        .add_plugins((splash::splash_plugin,))
        .run();
}
