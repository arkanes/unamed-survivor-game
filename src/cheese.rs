use std::time::Duration;

use crate::{GameState, sophie::Player};
use avian2d::{
    collision::collider::Collider,
    debug_render::DebugRender,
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

fn spawn_cheese(
    mut commands: Commands,
    time: Res<Time>,
    mut spawn_timer: ResMut<CheeseSpawnTimer>,
    asset_server: Res<AssetServer>,
    mut gizmos: Gizmos,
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
            // Z axis in 2d is for z-layering. It doesn't matter now because we despawn as soon as they reach Sophie but this would render them on top of her
            .extend(1.0);

        commands.spawn((
            Sprite::from_image(texture),
            Transform::from_translation(spawn_point),
            CheeseDegradeTimer(Timer::from_seconds(10.0, TimerMode::Once)),
            Cheese { health: 10 },
            RigidBody::Dynamic,
            Restitution::new(1.0),
            Collider::rectangle(8.0, 8.0),
            DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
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
    let player_bb = Aabb2d::new(player_translation, Vec2 { x: 8., y: 8. });
    for (cheese_entity, mut cheese_transform, mut cheese_timer, mut linear_velocity) in cheese_query
    {
        cheese_timer.tick(time.delta());
        if cheese_timer.is_finished() {
            commands.entity(cheese_entity).despawn();
        } else {
            // // Seek out Sophie
            let to_player = (player_translation - cheese_transform.translation.xy()).normalize();
            let delta = to_player.normalize() * MOVE_SPEED * time.delta_secs();
            // cheese_transform.translation.x += delta.x;
            // cheese_transform.translation.y += delta.y;
            //let delta = linear_velocity.move_towards(player_translation, MOVE_SPEED);
            linear_velocity.x += delta.x;
            linear_velocity.y += delta.y;

            // // random walking
            // // They may rotate away from pointing directly at Sophie

            // // They may move from 80 to 150% of the normal distance

            // let cheese_bb = Aabb2d::new(cheese_transform.translation.xy(), Vec2 { x: 8.0, y: 8.0 });
            // if cheese_bb.intersects(&player_bb) {
            //     commands.trigger(GotCheesed);
            //     commands.entity(cheese_entity).despawn();
            // }
        }
    }
}

pub struct CheesePlugin;

impl Plugin for CheesePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CheeseSpawnTimer(Timer::from_seconds(
            0.3,
            TimerMode::Repeating,
        )));
        app.add_systems(
            FixedUpdate,
            (cheese_process, spawn_cheese).run_if(in_state(GameState::Game)),
        );
        app.add_observer(|_event: On<GotCheesed>| {
            info!("Got cheesed!");
        });
    }
}
