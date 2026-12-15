use avian2d::{collision::collider::Collider, dynamics::rigid_body::RigidBody};
use bevy::prelude::*;
use bevy_ecs_ldtk::{
    LdtkIntCell, LdtkPlugin, LdtkSettings, LdtkWorldBundle, LevelSelection, app::LdtkIntCellAppExt,
    assets::LdtkProject,
};

use crate::GameState;
pub struct MapPlugin;

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default, Component)]
pub struct Wall;

#[derive(Clone, Debug, Bundle, LdtkIntCell)]
pub struct WallBundle {
    wall: Wall,
    rigid_body: RigidBody,
    collider: Collider,
}

impl Default for WallBundle {
    fn default() -> Self {
        Self {
            rigid_body: RigidBody::Static,
            wall: Wall::default(),
            // these need to be the grid size of the map
            collider: Collider::rectangle(64.0, 64.0),
        }
    }
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let ldtk_h: Handle<LdtkProject> = assets.load("tile-based-game.ldtk");
    // the "door" we want centered is at grid coordiante 7,23
    // the map uses 8px cells
    // the "door" is 2x1 grid cells so to match our Sophie sprite we want to scale
    // Sophie is 64px square
    // there's some helper methods to find grid offsets probably want to use those
    // the ldtk grid origin is in the upper left, it's really frustrating that
    // bevy_ecs_ldtk makes the origin the bottom left
    // ^ is for sample.ldtk. Sample doesn't work right with this setup because all the play area cells are "walls". Not sure exactly how
    // you're intended to implement this probably there's extra data in there (whatever controls the tilemap selection that has the green "wally" bit)
    // Using tile based game now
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
            .register_ldtk_int_cell::<WallBundle>(1)
            .insert_resource(LevelSelection::index(0));
    }
}
