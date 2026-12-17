use std::time::Duration;

use crate::{GameState, sophie::Player};
use avian2d::{
    collision::collider::Collider,
    dynamics::rigid_body::{
        LinearVelocity, LockedAxes, Restitution, RigidBody, mass_properties::components::Mass,
    },
};
use bevy::prelude::*;

#[derive(Component)]
pub struct Cheese {
    health: u8,
}

#[derive(Resource, Deref, DerefMut)]
struct CheeseSpawnTimer(Timer);

#[derive(Component, Deref, DerefMut)]
struct CheeseDegradeTimer(Timer);

#[derive(Event)]
pub struct GotCheesed;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct CheeseSpawnGizmos;

fn spawn_cheese(
    mut commands: Commands,
    time: Res<Time>,
    mut spawn_timer: ResMut<CheeseSpawnTimer>,
    asset_server: Res<AssetServer>,
    mut gizmos: Gizmos<CheeseSpawnGizmos>,
    player: Single<&Transform, With<Player>>,
) {
    // Sophie says her favorite cheese is Grana Padano, but this was her second choice
    let texture = asset_server.load("parmigiano_reggiano.png"); // TODO not sure if this is something we can or should load as a resource

    let ring = Annulus::new(64.0, 128.0);
    let player_loc = Isometry2d::from_translation(player.translation.truncate());
    gizmos.primitive_2d(&ring, player_loc, Color::linear_rgb(0.0, 1.0, 0.0));

    if spawn_timer.tick(time.delta()).just_finished() {
        let spawn_point = player_loc
            .transform_point(ring.sample_interior(&mut rand::rng()))
            .extend(1000.0);

        commands.spawn((
            Sprite::from_image(texture),
            Transform::from_translation(spawn_point),
            CheeseDegradeTimer(Timer::from_seconds(10.0, TimerMode::Once)),
            Cheese { health: 10 },
            RigidBody::Dynamic,
            Restitution::new(1.0),
            Collider::rectangle(8.0, 8.0),
            Mass(10.0),
            LockedAxes::ROTATION_LOCKED,
        ));
        let new_duration = Duration::max(
            spawn_timer.duration() - Duration::from_millis(10),
            Duration::from_millis(100),
        );

        spawn_timer.set_duration(new_duration);
    };
}

const MOVE_SPEED: f32 = 70.0; // pixels per second

fn cheese_process(
    mut commands: Commands,
    time: Res<Time>,
    player: Single<(&Transform, &Sprite), With<Player>>,
    cheese_query: Query<
        (
            Entity,
            &mut Transform,
            &mut CheeseDegradeTimer,
            &mut LinearVelocity,
        ),
        Without<Player>,
    >,
) {
    let player_translation = player.0.translation.xy();
    for (cheese_entity, cheese_transform, mut cheese_timer, mut linear_velocity) in cheese_query {
        cheese_timer.tick(time.delta());
        if cheese_timer.is_finished() {
            commands.entity(cheese_entity).despawn();
        } else {
            // // Seek out Sophie
            let to_player = (player_translation - cheese_transform.translation.xy()).normalize();
            let delta = to_player.normalize() * MOVE_SPEED * time.delta_secs();
            linear_velocity.x += delta.x;
            linear_velocity.y += delta.y;
        }
    }
}

pub struct CheesePlugin;

impl Plugin for CheesePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CheeseSpawnTimer(Timer::from_seconds(
            0.3,
            TimerMode::Repeating,
        )))
        .add_systems(
            FixedUpdate,
            (cheese_process, spawn_cheese).run_if(in_state(GameState::Game)),
        )
        .insert_gizmo_config(
            CheeseSpawnGizmos::default(),
            GizmoConfig {
                enabled: false,
                ..Default::default()
            },
        );
    }
}
