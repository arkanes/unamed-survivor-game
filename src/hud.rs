use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
};

use crate::{
    GameState::{self},
    Scoring,
    cheese::GotCheesed,
};

#[derive(Component, Default, Clone)]
struct CounterText;

fn setup(mut commands: Commands) {
    commands.spawn((
        //DespawnOnExit(GameState::Playing),
        CounterText,
        Text::new("Score:"),
        TextFont {
            font_size: FontSize::Px(33.0),
            ..default()
        },
        TextColor(Color::srgb(0.5, 0.5, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(5),
            left: px(5),
            ..default()
        },
    ));
}

fn update_counter_text(
    scores: Res<Scoring>,
    mut counter_text: Single<&mut Text, With<CounterText>>,
) {
    info!("Counter updated");
    counter_text.0 = format!("{}", scores.times_cheeseed);
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(UiTheme(create_dark_theme()))
            .add_plugins((FeathersPlugins,))
            .add_systems(OnEnter(GameState::Game), setup)
            .add_systems(
                Update,
                update_counter_text
                    .run_if(in_state(GameState::Game))
                    .run_if(resource_changed::<Scoring>),
            );
    }
}
