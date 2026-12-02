use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy_spritesheet_animation::plugin::SpritesheetAnimationPlugin;

mod cheese;
mod sophie;
mod splash;
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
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
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "src/assets".into(),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::WHITE))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(SpritesheetAnimationPlugin)
        .add_plugins((sophie::PlayerPlugin, cheese::CheesePlugin))
        .add_systems(Startup, setup_camera)
        .add_plugins((splash::splash_plugin,))
        .run();
}
