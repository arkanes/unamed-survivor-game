use avian2d::{
    PhysicsPlugins,
    debug_render::{PhysicsDebugPlugin, PhysicsGizmos},
    dynamics::{integrator::Gravity, rigid_body},
};
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy_embedded_assets::EmbeddedAssetPlugin;
use bevy_kira_audio::AudioPlugin;
use bevy_spritesheet_animation::plugin::SpritesheetAnimationPlugin;

mod audio;
mod cheese;
mod hud;
mod map;
mod sophie;
mod splash;

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scale: 1.0,
            scaling_mode: bevy::camera::ScalingMode::AutoMax {
                max_width: 800.0,
                max_height: 800.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::IDENTITY,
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

#[derive(Resource)]
struct Scoring {
    times_cheesed: u32,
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
        .add_plugins(AudioPlugin)
        .add_plugins((
            // Sophie is about 1 meter tall
            PhysicsPlugins::default().with_length_unit(64.0),
            // Enables debug rendering
            PhysicsDebugPlugin,
        ))
        .insert_gizmo_config(
            PhysicsGizmos::default(),
            GizmoConfig {
                enabled: false,
                ..Default::default()
            },
        )
        .insert_resource(Gravity::ZERO)
        .insert_resource(rigid_body::DefaultRestitution(
            rigid_body::Restitution::PERFECTLY_INELASTIC,
        ))
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::WHITE))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(SpritesheetAnimationPlugin)
        .add_plugins((
            sophie::PlayerPlugin,
            cheese::CheesePlugin,
            hud::HudPlugin,
            map::MapPlugin,
            audio::AudioPlugin,
        ))
        .add_systems(Startup, setup_camera)
        .add_plugins((splash::splash_plugin,))
        .insert_resource(Scoring { times_cheesed: 0 })
        .run();
}
