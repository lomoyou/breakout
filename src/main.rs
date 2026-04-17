#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod circle_material;
mod components;
mod config;
mod exit_ui;
mod resources;
mod systems;

use bevy::prelude::*;
use circle_material::CircleMaterial;
use rand::Rng;
use config::*;
use resources::*;
use systems::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Breakout — Bevy Game".to_string(),
                resolution: (config::WINDOW_WIDTH, config::WINDOW_HEIGHT).into(),
                resizable: false,
                enabled_buttons: bevy::window::EnabledButtons {
                    maximize: false,
                    ..default()
                },
                position: WindowPosition::Centered(MonitorSelection::Primary),
                ..default()
            }),
            close_when_requested: false,
            ..default()
        }))
        .add_plugins(bevy::sprite::Material2dPlugin::<CircleMaterial>::default())
        .init_resource::<GameState>()
        .init_resource::<exit_ui::ExitConfirmShowing>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                show_difficulty_menu,
                refresh_difficulty_button_styles,
                show_start_prompt,
                cleanup_menu,
                game_tick,
                tick_background_stars,
                tick_particles,
                update_ui,
                detect_death,
                restart_game,
                exit_ui::on_window_close_request,
                exit_ui::show_exit_confirm,
                exit_ui::handle_exit_buttons,
                exit_ui::debug_trigger_exit,
                systems::follow_buff_texts,
                systems::tick_float_texts,
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut circle_materials: ResMut<Assets<CircleMaterial>>,
) {
    commands.spawn(Camera2d);
    commands.insert_resource(SfxHandles {
        ping: asset_server.load("sfx/ping.wav"),
    });

    // Dynamic starfield background (visual only)
    let mut rng = rand::rng();
    for _ in 0..140 {
        let x = rng.random_range(-WINDOW_WIDTH / 2.0..WINDOW_WIDTH / 2.0);
        let y = rng.random_range(-WINDOW_HEIGHT / 2.0..WINDOW_HEIGHT / 2.0);
        let size = rng.random_range(1.0..2.8);
        let alpha = rng.random_range(0.25..0.75);

        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 1.0, 1.0, alpha),
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_xyz(x, y, -0.9),
            components::BackgroundStar {
                speed: rng.random_range(8.0..26.0),
                twinkle_speed: rng.random_range(1.5..4.5),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
            },
        ));
    }

    // --- Walls (left gameplay area) ---
    let half_gh = GAME_HEIGHT / 2.0;   // 300
    let wt = WALL_THICKNESS;
    let game_center_x = GAME_CENTER_X;
    let game_left = GAME_LEFT_X;
    let game_right = GAME_RIGHT_X;

    // Outer border (visual only)
    commands.spawn((
        Sprite {
            color: FRAME_COLOR,
            custom_size: Some(Vec2::new(WINDOW_WIDTH, 2.0)),
            ..default()
        },
        Transform::from_xyz(0.0, half_gh - 1.0, -1.0),
    ));
    commands.spawn((
        Sprite {
            color: FRAME_COLOR,
            custom_size: Some(Vec2::new(WINDOW_WIDTH, 2.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -half_gh + 1.0, -1.0),
    ));
    commands.spawn((
        Sprite {
            color: FRAME_COLOR,
            custom_size: Some(Vec2::new(2.0, WINDOW_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(-WINDOW_WIDTH / 2.0 + 1.0, 0.0, -1.0),
    ));
    commands.spawn((
        Sprite {
            color: FRAME_COLOR,
            custom_size: Some(Vec2::new(2.0, WINDOW_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(WINDOW_WIDTH / 2.0 - 1.0, 0.0, -1.0),
    ));

    // Top wall
    commands.spawn((
        Sprite {
            color: WALL_COLOR,
            custom_size: Some(Vec2::new(GAME_WIDTH, wt)),
            ..default()
        },
        Transform::from_xyz(game_center_x, half_gh - wt / 2.0, 0.0),
    ));

    // Left wall
    commands.spawn((
        Sprite {
            color: WALL_COLOR,
            custom_size: Some(Vec2::new(wt, GAME_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(game_left + wt / 2.0, 0.0, 0.0),
    ));

    // Right wall (game area right boundary)
    commands.spawn((
        Sprite {
            color: WALL_COLOR,
            custom_size: Some(Vec2::new(wt, GAME_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(game_right - wt / 2.0, 0.0, 0.0),
    ));

    // UI panel separator
    commands.spawn((
        Sprite {
            color: FRAME_COLOR,
            custom_size: Some(Vec2::new(2.0, GAME_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(game_right, 0.0, 0.0),
    ));

    // --- Paddle ---
    commands.spawn((
        Sprite {
            color: PADDLE_COLOR,
            custom_size: Some(Vec2::new(Difficulty::default().paddle_width(), PADDLE_HEIGHT)),
            ..default()
        },
        Transform::from_xyz(config::GAME_CENTER_X, config::PADDLE_Y, 0.0),
        components::Paddle,
    ));

    // --- Initial ball & bricks ---
    systems::spawn_ball(
        &mut commands,
        &mut meshes,
        &mut circle_materials,
        Difficulty::default().ball_speed(),
    );
    systems::spawn_bricks(&mut commands, Difficulty::default().brick_rows());

    // --- Score (right panel) ---
    commands.spawn((
        Text::new("Score: 0"),
        TextFont { font_size: 20.0, ..default() },
        TextColor(Color::srgb(1.0, 1.0, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(PANEL_LEFT_PX + 20.0),
            top: Val::Px(365.0),
            width: Val::Px(PANEL_WIDTH - 40.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        components::ScoreText,
    ));

    // --- Lives (right panel, below score) ---
    commands.spawn((
        Text::new(format!("Lives: {}", Difficulty::default().lives())),
        TextFont { font_size: 20.0, ..default() },
        TextColor(Color::srgb(1.0, 0.6, 0.6)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(PANEL_LEFT_PX + 20.0),
            top: Val::Px(395.0),
            width: Val::Px(PANEL_WIDTH - 40.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        components::LivesText,
    ));
}
