use bevy::prelude::*;

// add game configurations
#[derive(Resource)]
struct GameConfig {
    ground_y: f32,
    dino_size: Vec2,
    bg_color: Color,
    gravity: f32,
    jump_velocity: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            ground_y: -120.0,
            dino_size: Vec2::new(44.0, 48.0),
            bg_color: Color::WHITE,
            gravity: -1600.0,
            jump_velocity: 620.0,
        }
    }
}

#[derive(Component)]
struct Dino;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component, PartialEq, Eq)]
enum DinoState {
    Grounded,
    Airborne,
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
        .add_systems(Update, (dino_jump_input, coyote_or_fast_fall, apply_gravity_and_clamp))
        .run();
}

fn setup_world(mut commands: Commands, config: Res<GameConfig>) {
    commands.spawn(Camera2d);

    // الارضية
    commands.spawn((
        Sprite::from_color(Color::srgb(0.35, 0.35, 0.35), Vec2::new(1200.0, 6.0)),
        Transform::from_xyz(0.0, config.ground_y, 0.0),
    ));

    // الديناصور مع الحالة و السرعة
    let floor_y = config.ground_y + config.dino_size.y * 0.5;
    commands.spawn((
        Sprite::from_color(Color::srgb(0.2, 0.65, 0.3), config.dino_size),
        Transform::from_xyz(0.0, floor_y, 1.0),
        Dino,
        Velocity(Vec2::ZERO),
        DinoState::Grounded,
    ));
}

// jump input for pc and android
fn dino_jump_input(
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
    mut query: Query<(&mut Velocity, &mut DinoState), With<Dino>>,
) {
    let touched = touches.any_just_pressed() || keys.just_pressed(KeyCode::Space);

    if !touched {
        return;
    }
    for (mut velocity, mut state) in &mut query {
        if *state == DinoState::Grounded {
            velocity.0.y = config.jump_velocity; // push up
            *state = DinoState::Airborne;
        }
    }
}

fn coyote_or_fast_fall(
    time: Res<Time>,
    config: Res<GameConfig>,
    mut query: Query<(&mut Velocity, &mut DinoState), With<Dino>>
){
    let dt = time.delta_secs();
    for (mut velocity, mut state) in &mut query {
        // coyote time logic
       if *state == DinoState::Airborne && velocity.0.y < 0.0 {
            // if the dino is airborne and falling, we can allow a small window for coyote time
            // this is a simple implementation, you might want to add a timer or counter for more control
            // for now, we just check if the dino is falling and allow a jump if the player presses jump
            // within this frame
            if velocity.0.y > -config.jump_velocity * 0.5 * dt {
                // allow jump during coyote time
                velocity.0.y = config.jump_velocity; // push up
                *state = DinoState::Airborne;
            }
        }
        // fast fall
        if *state == DinoState::Airborne && velocity.0.y < 0.0 {
            velocity.0.y += config.gravity * 0.5 * dt; // increase gravity for fast fall
        }
    }
}

// apply gravity and jump height
fn apply_gravity_and_clamp(
    time: Res<Time>,
    config: Res<GameConfig>,
    mut query: Query<(&mut Transform, &mut Velocity, &mut DinoState), With<Dino>>,
) {
    let dt = time.delta_secs();
    let floor_y = config.ground_y + config.dino_size.y * 0.5;

    for (mut transform, mut velocity, mut state) in &mut query {
        velocity.0.y += config.gravity * dt;
        transform.translation.y += velocity.0.y * dt;

        // prevent go underground
        if transform.translation.y <= floor_y {
            transform.translation.y = floor_y;
            velocity.0.y = 0.0;
            *state = DinoState::Grounded;
        }
    }
}
