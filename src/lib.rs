use bevy::prelude::*;

// add game configurations
#[derive(Resource)]
struct GameConfig {
    ground_y: f32,
    dino_size: Vec2,
    bg_color: Color,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            ground_y: -120.0,
            dino_size: Vec2::new(44.0, 48.0),
            bg_color: Color::WHITE,
        }
    }
}

// entry point for android
#[bevy_main]
fn main() {
    let config = GameConfig::default();
    App::new()
        .insert_resource(ClearColor(config.bg_color))
        .insert_resource(config)
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_world)
        .run();
}

fn setup_world(mut commands: Commands, config: Res<GameConfig>) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite::from_color(Color::srgb(0.35, 0.35, 0.35), Vec2::new(1200.0, 6.0)),
        Transform::from_xyz(0.0, config.ground_y, 0.0),
    ));

    commands.spawn((
        Sprite::from_color(Color::srgb(0.2, 0.65, 0.3), config.dino_size),
        Transform::from_xyz(0.0, config.ground_y + config.dino_size.y * 0.5, 1.0),
    ));
}
