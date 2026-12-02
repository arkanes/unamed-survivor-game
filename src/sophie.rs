// Accreditation for the sprite sheet be sure to include this
// body/bodies/female/sit.png

// see details at https://opengameart.org/content/lpc-character-bases

// Licenses: OGA-BY 3.0, CC-BY-SA 3.0, GPL 3.0

// Authors: Benjamin K. Smith (BenCreating), bluecarrot16, TheraHedwig, Evert, MuffinElZangano, Durrani, Pierre Vigier (pvigier), ElizaWy, Matthew Krohn (makrohn), Johannes Sjölund (wulax), Stephen Challener (Redshrike)
// head/heads/human/male/sit.png

// original head by Redshrike, tweaks by BenCreating, modular version by bluecarrot16

// Licenses: OGA-BY 3.0, CC-BY-SA 3.0, GPL 3.0

// Authors: bluecarrot16, Benjamin K. Smith (BenCreating), Stephen Challener (Redshrike)
// head/faces/male/neutral/sit.png

// Original by Redshrike, Expressions by ElizaWy, mapped to all frames by JaidynReiman

// Licenses: OGA-BY 3.0

// Authors: JaidynReiman, ElizaWy, Stephen Challener (Redshrike)

use bevy::{prelude::*, render::extract_resource::ExtractResource, sprite};
use bevy_spritesheet_animation::prelude::*;

use crate::{GameState, cheese::GotCheesed};

// Atlas constants
const TILE_SIZE: usize = 64; // 64x64 tiles
const MOVE_SPEED: f32 = 140.0; // pixels per second FPS)
const COLS: usize = 13;
const ROWS: usize = 54;

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    Up = 0,
    Left = 1,
    Down = 2,
    Right = 3,
}

#[derive(Resource)]
struct PlayerAnimations {
    // TODO different facings
    run: PlayerAnimation,
    idle: PlayerAnimation,
    ouch: PlayerAnimation,
    die: PlayerAnimation,
}

#[derive(Resource)]
struct PlayerAnimation {
    up: Handle<Animation>,
    left: Handle<Animation>,
    down: Handle<Animation>,
    right: Handle<Animation>,
}

enum SpriteSheetEntry {
    Spellcast = 0,
    Thrust = 1,
    Walk = 2,
    Slash,
    Shoot,
    Hurt,
    Climb,
    Idle = 26,
    Jump,
    Run = 38,
    Watering,
    CombatIdle,
}

// spritesheet layout:
// 13 animations
// 4 facings for each anim
// 0 spellcast
// 1 thrust
// 2 walk
// 3 slash
// 4 shoot
// 5 hurt
// 6 climb
// 7 Idle
// 8 jump
// 9 sit
// 10 emote
// 11 run
// watering
// combat idle
// 1H slash
// 1H Backslash
// 1H halfslash

fn row_for_anim(anim: SpriteSheetEntry, facing: Facing) -> usize {
    return (anim as usize) + (facing as usize);
}

pub fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut animations: ResMut<Assets<Animation>>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture = asset_server.load("sophie-spritesheet.png");

    let spritesheet = Spritesheet::new(&texture, COLS, ROWS);
    // TODO once we have the splash screen pre-loading our assets,
    // switch to with_loaded_image
    let atlas = spritesheet
        .with_size_hint(
            (TILE_SIZE * COLS).try_into().unwrap(),
            (TILE_SIZE * ROWS).try_into().unwrap(),
        )
        .atlas(&mut atlas_layouts);
    let idle_down = animations.add(
        spritesheet
            .create_animation()
            .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Down))
            .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Down))
            .add_cell(1, row_for_anim(SpriteSheetEntry::Idle, Facing::Down))
            .build(),
    );
    let animations = PlayerAnimations {
        run: PlayerAnimation {
            up: animations.add(
                spritesheet
                    .create_animation()
                    .add_partial_row(row_for_anim(SpriteSheetEntry::Run, Facing::Up), 0..8)
                    .build(),
            ),
            left: animations.add(
                spritesheet
                    .create_animation()
                    .add_partial_row(row_for_anim(SpriteSheetEntry::Run, Facing::Left), 0..8)
                    .build(),
            ),
            down: animations.add(
                spritesheet
                    .create_animation()
                    .add_partial_row(row_for_anim(SpriteSheetEntry::Run, Facing::Down), 0..8)
                    .build(),
            ),
            right: animations.add(
                spritesheet
                    .create_animation()
                    .add_partial_row(row_for_anim(SpriteSheetEntry::Run, Facing::Right), 0..8)
                    .build(),
            ),
        },
        idle: PlayerAnimation {
            up: animations.add(
                spritesheet
                    .create_animation()
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Up))
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Up))
                    .add_cell(1, row_for_anim(SpriteSheetEntry::Idle, Facing::Up))
                    .build(),
            ),
            left: animations.add(
                spritesheet
                    .create_animation()
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Left))
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Left))
                    .add_cell(1, row_for_anim(SpriteSheetEntry::Idle, Facing::Left))
                    .build(),
            ),
            down: idle_down.clone(),
            right: animations.add(
                spritesheet
                    .create_animation()
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Right))
                    .add_cell(0, row_for_anim(SpriteSheetEntry::Idle, Facing::Right))
                    .add_cell(1, row_for_anim(SpriteSheetEntry::Idle, Facing::Right))
                    .build(),
            ),
        },
        ouch: PlayerAnimation {
            up: animations.add(spritesheet.create_animation().add_row(3).build()),
            left: animations.add(spritesheet.create_animation().add_row(3).build()),
            down: animations.add(spritesheet.create_animation().add_row(3).build()),
            right: animations.add(spritesheet.create_animation().add_row(3).build()),
        },
        die: PlayerAnimation {
            up: animations.add(spritesheet.create_animation().add_row(3).build()),
            left: animations.add(spritesheet.create_animation().add_row(3).build()),
            down: animations.add(spritesheet.create_animation().add_row(3).build()),
            right: animations.add(spritesheet.create_animation().add_row(3).build()),
        },
    };

    commands.insert_resource(animations);

    commands.spawn((
        Sprite {
            image: texture,
            texture_atlas: Some(atlas),
            // custom_size: Some(Vec2 {
            //     x: 64. * 3.,
            //     y: 64. * 3.,
            // }),
            image_mode: SpriteImageMode::Scale(SpriteScalingMode::FillCenter),
            ..default()
        },
        (Transform::from_translation(Vec3::ZERO), Player),
        SpritesheetAnimation::new(idle_down),
    ));
}

fn switch_if(mut ss: Mut<SpritesheetAnimation>, anim: Handle<Animation>) {
    if ss.animation != anim {
        ss.switch(anim);
    }
}

fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player_animations: Res<PlayerAnimations>,
    mut player: Single<(&mut Transform, &mut SpritesheetAnimation), With<Player>>,
) {
    let (mut transform, mut anim) = player.into_inner();

    let mut direction = Vec2::ZERO;
    if input.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if input.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    if input.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if input.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }

    if direction != Vec2::ZERO {
        let run_anim = match direction.x.abs() > direction.y.abs() {
            true => {
                if direction.x > 0.0 {
                    player_animations.run.right.clone()
                } else {
                    player_animations.run.left.clone()
                }
            }
            false => {
                if direction.y > 0.0 {
                    player_animations.run.up.clone()
                } else {
                    player_animations.run.down.clone()
                }
            }
        };
        switch_if(anim, run_anim.clone());
        let delta = direction.normalize() * MOVE_SPEED * time.delta_secs();
        transform.translation.x += delta.x;
        transform.translation.y += delta.y;
    } else {
        switch_if(anim, player_animations.idle.down.clone());
    }
}

fn animate_player(time: Res<Time>, mut player: Single<(&mut Sprite), With<Player>>) {}

fn got_cheesed(_event: On<GotCheesed>) {
    // TODO we will want to get the colliding cheese so we can apply knockback
}
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), spawn_player)
            .add_systems(
                Update,
                (move_player, animate_player).run_if(in_state(GameState::Game)),
            )
            .add_observer(got_cheesed);
    }
}
