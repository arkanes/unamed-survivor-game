use avian2d::{
    collision::collider::Collider, debug_render::DebugRender, dynamics::rigid_body::RigidBody,
};
use bevy::prelude::*;
use bevy_ecs_ldtk::{
    LdtkPlugin, LdtkProjectHandle, LdtkSettings, LdtkWorldBundle, LevelSelection,
    assets::LdtkProject,
};

use crate::GameState;
pub struct MapPlugin;

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let ldtk_h: Handle<LdtkProject> = assets.load("sample.ldtk");
    // the "door" we want centered is at grid coordiante 7,23
    // the map uses 8px cells
    // the "door" is 2x1 grid cells so to match our Sophie sprite we want to scale
    // Sophie is 64px square
    // there's some helper methods to find grid offsets probably want to use those
    // the ldtk grid origin is in the upper left, it's really frustrating that
    // bevy_ecs_ldtk makes the origin the bottom left
    let t = Transform::from_translation(Vec3 {
        y: -(34.0 - 23.0) * 8.0 * 4.0,
        x: -7.0 * 8.0 * 4.0,
        z: 1.0,
    })
    .with_scale(Vec3::new(4.0, 4.0, 4.0));

    commands.spawn(LdtkWorldBundle {
        ldtk_handle: ldtk_h.into(),
        transform: t,
        ..Default::default()
    });
}

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), setup)
            .add_plugins(LdtkPlugin)
            .insert_resource(LdtkSettings {
                int_grid_rendering: bevy_ecs_ldtk::IntGridRendering::Invisible,
                ..Default::default()
            })
            .insert_resource(LevelSelection::index(0));
    }
}
