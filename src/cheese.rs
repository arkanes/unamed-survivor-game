use std::time::Duration;

use crate::{GameState, sophie::Player};
use bevy::prelude::*;

#[derive(Component)]
struct Cheese {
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
) {
    // Sophie says her favorite cheese is Grana Padano, but this was her second choice
    let texture = asset_server.load("parmigiano_reggiano.png"); // TODO not sure if this is something we can or should load as a resource

    // rectangle (well, square) centered on the origin
    // A better approach is probably to center it on the player, maybe make it a circle?
    // if we make it a circle, but with a "safe" circle around the player we can use the
    // Annulis(ring) shape
    let rectangle = Rectangle::new(400.0, 400.0);

    if spawn_timer.tick(time.delta()).just_finished() {
        let spawn_point = rectangle.sample_interior(&mut rand::rng());
        commands.spawn((
            Sprite::from_image(texture),
            Transform::from_translation(
                Vec3 {
                    x: spawn_point.x,
                    y: spawn_point.y,
                    // Z axis in 2d is for Z-ordering, this
                    // should render the cheese on top of the Sophie
                    z: -1.0,
                }
                .rotate_axis(Vec3::Y, 1.5),
            )
            .with_scale(Vec3 {
                x: 1.0,
                y: 1.0,
                z: 0.,
            }),
            CheeseDegradeTimer(Timer::from_seconds(10.0, TimerMode::Once)),
            Cheese { health: 10 },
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
    mut game_state: ResMut<NextState<GameState>>,
    player: Single<(&Transform, &Sprite), With<Player>>,
    cheese_query: Query<(Entity, &mut Transform, &mut CheeseDegradeTimer), Without<Player>>,
) {
    let player_translation = player.0.translation.xy();
    let player_bb = Aabb2d::new(player_translation, Vec2 { x: 32., y: 32. });
    // TODO: Is it more ECS-like to have this be 2 different systems, one for the moving and one for the timing
    for (cheese_entity, mut cheese_transform, mut cheese_timer) in cheese_query {
        cheese_timer.tick(time.delta());
        if cheese_timer.is_finished() {
            commands.entity(cheese_entity).despawn();
        } else {
            // Seek out Sophie
            let to_player = (player_translation - cheese_transform.translation.xy()).normalize();
            let delta = to_player.normalize() * MOVE_SPEED * time.delta_secs();
            cheese_transform.translation.x += delta.x;
            cheese_transform.translation.y += delta.y;

            // random walking
            // They may rotate away from pointing directly at Sophie

            // They may move from 80 to 150% of the normal distance

            let cheese_bb = Aabb2d::new(cheese_transform.translation.xy(), Vec2 { x: 8.0, y: 8.0 });
            if cheese_bb.intersects(&player_bb) {
                commands.trigger(GotCheesed);
                commands.entity(cheese_entity).despawn();
            }
        }
    }
}

pub struct CheesePlugin;

impl Plugin for CheesePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CheeseSpawnTimer(Timer::from_seconds(
            4.,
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
