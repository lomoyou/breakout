use bevy::prelude::*;
use crate::components::*;
use crate::config::*;
use crate::exit_ui::ExitConfirmShowing;
use crate::resources::*;
use crate::circle_material::CircleMaterial;
use super::game::spawn_ball;

/// Handle difficulty button clicks + start game
pub fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    exit_showing: Res<ExitConfirmShowing>,
    mut game: ResMut<GameState>,
    button_query: Query<(&Interaction, &DifficultyButton), With<DifficultyButton>>,
) {
    if exit_showing.0 {
        return;
    }

    // Number keys to switch difficulty before game starts
    if !game.started && !game.game_over {
        if keys.just_pressed(KeyCode::Digit1) {
            game.difficulty = Difficulty::Easy;
            return;
        }
        if keys.just_pressed(KeyCode::Digit2) {
            game.difficulty = Difficulty::Normal;
            return;
        }
        if keys.just_pressed(KeyCode::Digit3) {
            game.difficulty = Difficulty::Hard;
            return;
        }
    }

    if !game.started && !game.game_over && keys.just_pressed(KeyCode::Space) {
        game.started = true;
        game.lives = game.difficulty.lives();
        return;
    }

    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    if game.started || game.game_over {
        return;
    }

    let mut clicked_button = false;
    for (interaction, btn) in &button_query {
        if *interaction == Interaction::Pressed {
            game.difficulty = btn.0;
            clicked_button = true;
        }
    }

    if !clicked_button {
        game.started = true;
        game.lives = game.difficulty.lives();
    }
}

/// Show difficulty selector in the right panel (before game starts)
pub fn show_difficulty_menu(
    mut commands: Commands,
    game: Res<GameState>,
    existing: Query<Entity, With<DifficultyButton>>,
) {
    if !existing.is_empty() || game.started {
        return;
    }

    let panel_left = PANEL_LEFT_PX + 20.0;
    let panel_w = PANEL_WIDTH - 40.0;
    let btn_h = 34.0;
    let btn_gap = 40.0;
    let btn_top_start = 98.0;

    // Difficulty section label
    commands.spawn((
        Text::new("Difficulty"),
        TextFont { font_size: 16.0, ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(panel_left),
            top: Val::Px(68.0),
            width: Val::Px(panel_w),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        DifficultyText,
    ));

    for (i, diff) in Difficulty::ALL.iter().enumerate() {
        let is_selected = *diff == game.difficulty;
        let border_color = if is_selected {
            Color::srgb(0.35, 0.8, 1.0)
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.3)
        };

        let top_px = btn_top_start + i as f32 * btn_gap;

        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(panel_left),
                top: Val::Px(top_px),
                width: Val::Px(panel_w),
                height: Val::Px(btn_h),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(if is_selected {
                Color::srgba(0.12, 0.2, 0.3, 0.95)
            } else {
                Color::srgba(0.1, 0.1, 0.15, 0.9)
            }),
            Outline {
                color: border_color,
                width: if is_selected { Val::Px(2.5) } else { Val::Px(1.0) },
                offset: Val::Px(0.0),
            },
            BorderRadius::all(Val::Px(8.0)),
            Button,
            DifficultyButton(*diff),
        )).with_children(|parent| {
            parent.spawn((
                Text::new(diff.label()),
                TextFont { font_size: 14.0, ..default() },
                TextColor(if is_selected { Color::WHITE } else { diff.color() }),
            ));
        });
    }

    commands.spawn((
        Text::new("Use 1 / 2 / 3 or click"),
        TextFont { font_size: 12.0, ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.5)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(panel_left),
            top: Val::Px(220.0),
            width: Val::Px(panel_w),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        DifficultyText,
    ));
}

/// Keep difficulty button styles in sync with the current selection.
pub fn refresh_difficulty_button_styles(
    game: Res<GameState>,
    mut btn_q: Query<(&DifficultyButton, &mut BackgroundColor, &mut Outline, &Children)>,
    mut text_q: Query<&mut TextColor>,
) {
    if !game.is_changed() {
        return;
    }

    for (btn, mut bg, mut outline, children) in &mut btn_q {
        let is_selected = btn.0 == game.difficulty;
        bg.0 = if is_selected {
            Color::srgba(0.12, 0.2, 0.3, 0.95)
        } else {
            Color::srgba(0.1, 0.1, 0.15, 0.9)
        };
        outline.color = if is_selected {
            Color::srgb(0.35, 0.8, 1.0)
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.3)
        };
        outline.width = if is_selected { Val::Px(2.5) } else { Val::Px(1.0) };

        for child in children.iter() {
            if let Ok(mut color) = text_q.get_mut(*child) {
                color.0 = if is_selected { Color::WHITE } else { btn.0.color() };
            }
        }
    }
}

/// Title + start prompt in the right panel
pub fn show_start_prompt(mut commands: Commands, game: Res<GameState>) {
    if game.started {
        return;
    }

    let panel_left = PANEL_LEFT_PX;
    let panel_w = PANEL_WIDTH;

    // Title in the right panel
    commands.spawn((
        Text::new("BREAKOUT"),
        TextFont { font_size: 20.0, ..default() },
        TextColor(Color::srgb(0.2, 0.6, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(panel_left),
            top: Val::Px(515.0),
            width: Val::Px(panel_w),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        StartPromptText,
    ));

    // Start hint
    commands.spawn((
        Text::new("Press Space to Start"),
        TextFont { font_size: 14.0, ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(panel_left),
            top: Val::Px(542.0),
            width: Val::Px(panel_w),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        StartPromptText,
    ));
}

/// Restart / exit from game-over dialog buttons
pub fn restart_game(
    mut commands: Commands,
    exit_showing: Res<ExitConfirmShowing>,
    mut game: ResMut<GameState>,
    retry_interaction_q: Query<&Interaction, (Changed<Interaction>, With<GameOverRetryButton>)>,
    exit_interaction_q: Query<&Interaction, (Changed<Interaction>, With<GameOverExitButton>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut circle_materials: ResMut<Assets<CircleMaterial>>,
    mut exit_writer: EventWriter<AppExit>,
    game_over_q: Query<Entity, With<GameOverText>>,
    ball_q: Query<Entity, With<Ball>>,
    menu_q: Query<Entity, With<DifficultyText>>,
    btn_q: Query<Entity, With<DifficultyButton>>,
    prompt_q: Query<Entity, With<StartPromptText>>,
    mut score_q: Query<&mut Text, (With<ScoreText>, Without<LivesText>)>,
    mut lives_q: Query<&mut Text, (With<LivesText>, Without<ScoreText>)>,
) {
    if exit_showing.0 {
        return;
    }

    if !game.game_over {
        return;
    }

    let mut should_retry = false;
    for interaction in &retry_interaction_q {
        if *interaction == Interaction::Pressed {
            should_retry = true;
            break;
        }
    }

    for interaction in &exit_interaction_q {
        if *interaction == Interaction::Pressed {
            exit_writer.send(AppExit::Success);
            return;
        }
    }

    if !should_retry {
        return;
    }

    for e in &game_over_q {
        commands.entity(e).despawn_recursive();
    }

    game.score = 0;
    game.lives = game.difficulty.lives();
    game.game_over = false;
    game.started = false;
    game.score_multiplier = 1;

    // Force update score/lives display
    for mut t in &mut score_q.iter_mut() {
        t.0 = "Score: 0".to_string();
    }
    for mut t in &mut lives_q.iter_mut() {
        t.0 = format!("Lives: {}", game.lives);
    }

    for e in &ball_q {
        commands.entity(e).despawn();
    }
    spawn_ball(&mut commands, &mut meshes, &mut circle_materials, game.difficulty.ball_speed());
    for e in &menu_q {
        commands.entity(e).despawn();
    }
    for e in &btn_q {
        commands.entity(e).despawn();
    }
    for e in &prompt_q {
        commands.entity(e).despawn();
    }
}

/// Update score / lives text
pub fn update_ui(
    game: Res<GameState>,
    mut score_q: Query<&mut Text, (With<ScoreText>, Without<LivesText>)>,
    mut lives_q: Query<&mut Text, (With<LivesText>, Without<ScoreText>)>,
) {
    if game.is_changed() {
        for mut t in &mut score_q {
            t.0 = format!("Score: {}", game.score);
        }
        for mut t in &mut lives_q {
            t.0 = format!("Lives: {}", game.lives);
        }
    }
}

/// Clean up menu elements when game starts
pub fn cleanup_menu(
    mut commands: Commands,
    game: Res<GameState>,
    menu_q: Query<Entity, With<DifficultyText>>,
    btn_q: Query<Entity, With<DifficultyButton>>,
    prompt_q: Query<Entity, With<StartPromptText>>,
) {
    if game.started {
        for e in &menu_q {
            commands.entity(e).despawn();
        }
        for e in &btn_q {
            commands.entity(e).despawn();
        }
        for e in &prompt_q {
            commands.entity(e).despawn();
        }
    }
}
