use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;

fn startup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, startup)
        .run();
}
