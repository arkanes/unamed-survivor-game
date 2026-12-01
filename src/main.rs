use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;

use crate::sophie::PlayerPlugin;

mod sophie;

// fn startup(mut commands: Commands) {
//     commands.spawn((
//         Text2d::new("@"),
//         TextFont {
//             font_size: FontSize::Px(12.0),
//             font: default(),
//             ..default()
//         },
//         TextColor(Color::WHITE),
//         Transform::from_translation(Vec3::ZERO),
//         Player,
//     ));
// }

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(AssetPlugin {
            // Our assets live in `src/assets` for this project
            file_path: "src/assets".into(),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, setup_camera)
        .add_plugins(PlayerPlugin)
        .insert_resource(ClearColor(Color::WHITE))
        .run();
}
