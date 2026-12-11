use avian2d::{
    collision::collider::Collider, debug_render::DebugRender, dynamics::rigid_body::RigidBody,
};
// just walls for now, will eventually load from a map asset
use bevy::prelude::*;

use crate::GameState;
pub struct MapPlugin;

fn setup(mut commands: Commands) {
    commands.spawn((
        RigidBody::Static,
        Collider::rectangle(1000.0, 10.0),
        //Transform::from_xyz(200.0, 200.0, 0.0),
        Transform::from_translation(Vec3::ZERO),
        DebugRender::default().with_collider_color(Color::srgb(0.0, 0.0, 0.0)),
    ));
}

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), setup);
    }
}
