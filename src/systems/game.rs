use bevy::prelude::*;
use bevy::audio::Volume;
use rand::Rng;
use crate::circle_material::CircleMaterial;
use crate::components::*;
use crate::config::*;
use crate::resources::*;
use super::particles::spawn_particles;

/// 每局 buff 砖块数量
const BUFF_BRICK_COUNT: usize = 10;

/// 标记 buff 文字实体，跟随砖块移动
#[derive(Component)]
pub struct BuffText {
    pub brick_entity: Entity,
}

/// Spawn ball as a shader circle on a quad
pub fn spawn_ball(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CircleMaterial>,
    speed: f32,
) {
    let mut rng = rand::rng();
    let angle = rng.random_range(-0.5_f32..0.5_f32);
    let dir = if rng.random_bool(0.5) { 1.0 } else { -1.0 };

    let c = BALL_COLOR.to_linear();
    let color = Vec4::new(c.red, c.green, c.blue, c.alpha);

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(BALL_SIZE / 2.0))),
        MeshMaterial2d(materials.add(CircleMaterial {
            color,
            radius: 1.0,
            feather: 0.08,
        })),
        Transform::from_xyz(GAME_CENTER_X, BALL_Y, 0.0),
        Ball {
            velocity: Vec2::new(dir * speed * angle.cos(), speed * 0.8),
        },
    ));
}

/// Spawn brick grid with random buff bricks — buff text tracked separately
pub fn spawn_bricks(commands: &mut Commands, rows: usize) {
    let mut rng = rand::rng();
    let total_width = BRICK_COLS as f32 * (BRICK_WIDTH + BRICK_GAP) - BRICK_GAP;
    let start_x = GAME_CENTER_X - total_width / 2.0 + BRICK_WIDTH / 2.0;
    let start_y = 230.0;
    let total_bricks = rows * BRICK_COLS;

    let mut buff_positions: Vec<usize> = (0..total_bricks).collect();
    for i in (0..buff_positions.len()).rev() {
        let j = rng.random_range(0..=i);
        buff_positions.swap(i, j);
    }
    let buff_set: std::collections::HashSet<usize> = buff_positions.iter().take(BUFF_BRICK_COUNT).cloned().collect();

    for row in 0..rows {
        for col in 0..BRICK_COLS {
            let x = start_x + col as f32 * (BRICK_WIDTH + BRICK_GAP);
            let y = start_y - row as f32 * (BRICK_HEIGHT + BRICK_GAP);
            let idx = row * BRICK_COLS + col;
            let color = BRICK_COLORS[row.min(5)];

            if buff_set.contains(&idx) {
                let buff_type = BuffType::random(&mut rng);
                let label = buff_type.label();

                let entity = commands.spawn((
                    Sprite {
                        color,
                        custom_size: Some(Vec2::new(BRICK_WIDTH, BRICK_HEIGHT)),
                        ..default()
                    },
                    Transform::from_xyz(x, y, 0.0),
                    Brick,
                    BrickBuff { buff_type },
                )).id();

                commands.spawn((
                    Text::new(label),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    TextLayout::new_with_justify(JustifyText::Center),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x + WINDOW_WIDTH / 2.0),
                        top: Val::Px(GAME_HEIGHT / 2.0 - y - 8.0),
                        ..default()
                    },
                    BuffText { brick_entity: entity },
                ));
            } else {
                commands.spawn((
                    Sprite {
                        color,
                        custom_size: Some(Vec2::new(BRICK_WIDTH, BRICK_HEIGHT)),
                        ..default()
                    },
                    Transform::from_xyz(x, y, 0.0),
                    Brick,
                ));
            }
        }
    }
}

/// Buff 文字实体跟随砖块移动
pub fn follow_buff_texts(
    mut commands: Commands,
    brick_q: Query<&Transform, With<Brick>>,
    mut text_q: Query<(Entity, &mut Node, &BuffText)>,
) {
    for (text_entity, mut node, buff_text) in &mut text_q {
        if let Ok(tf) = brick_q.get(buff_text.brick_entity) {
            let bx = tf.translation.x;
            let by = tf.translation.y;
            node.left = Val::Px(bx + WINDOW_WIDTH / 2.0);
            node.top = Val::Px(GAME_HEIGHT / 2.0 - by - 8.0);
        } else {
            commands.entity(text_entity).despawn();
        }
    }
}

/// 更新浮动文字（向上飘动 + 逐渐消失）
pub fn tick_float_texts(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut FloatText), With<FloatText>>,
) {
    for (entity, mut tf, mut ft) in &mut query {
        ft.lifetime.tick(time.delta());
        if ft.lifetime.finished() {
            commands.entity(entity).despawn();
        } else {
            tf.translation.y += 60.0 * time.delta_secs();
            let alpha = 1.0 - ft.lifetime.fraction();
            tf.scale = Vec3::splat(0.8 + 0.4 * alpha);
        }
    }
}

/// Animate starfield background: drift + twinkle.
pub fn tick_background_stars(
    time: Res<Time>,
    mut stars: Query<(&mut Transform, &mut Sprite, &mut BackgroundStar)>,
) {
    let mut rng = rand::rng();
    for (mut tf, mut sprite, mut star) in &mut stars {
        tf.translation.y -= star.speed * time.delta_secs();
        if tf.translation.y < -WINDOW_HEIGHT / 2.0 - 4.0 {
            tf.translation.y = WINDOW_HEIGHT / 2.0 + 4.0;
            tf.translation.x = rng.random_range(-WINDOW_WIDTH / 2.0..WINDOW_WIDTH / 2.0);
        }

        star.phase += star.twinkle_speed * time.delta_secs();
        let shimmer = 0.4 + 0.35 * (star.phase.sin() * 0.5 + 0.5);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, shimmer);
    }
}

/// Core game tick: move paddle, move ball, check collisions
pub fn game_tick(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    sfx: Option<Res<SfxHandles>>,
    mut game: ResMut<GameState>,
    mut paddle_q: Query<(&mut Transform, &mut Sprite), With<Paddle>>,
    mut ball_q: Query<(&mut Transform, &mut Ball), Without<Paddle>>,
    brick_q: Query<(Entity, &Transform, &Brick), (Without<Paddle>, Without<Ball>)>,
    buff_q: Query<&BrickBuff>,
    text_q: Query<(Entity, &BuffText)>,
) {
    let paddle_width = game.difficulty.paddle_width();

    let mut direction = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        direction -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        direction += 1.0;
    }

    let paddle_x = if let Ok((mut ptf, mut sprite)) = paddle_q.get_single_mut() {
        let half_w = GAME_WIDTH / 2.0 - paddle_width / 2.0;
        ptf.translation.x += direction * PADDLE_SPEED * time.delta_secs();
        ptf.translation.x = ptf.translation.x.clamp(GAME_CENTER_X - half_w, GAME_CENTER_X + half_w);
        sprite.custom_size = Some(Vec2::new(paddle_width, PADDLE_HEIGHT));
        ptf.translation.x
    } else {
        0.0
    };

    if !game.started || game.game_over {
        return;
    }

    let paddle_pos = Vec2::new(paddle_x, PADDLE_Y);
    for (mut ball_tf, mut ball) in &mut ball_q {
        ball_tf.translation.x += ball.velocity.x * time.delta_secs();
        ball_tf.translation.y += ball.velocity.y * time.delta_secs();

        let half_w = GAME_WIDTH / 2.0 - WALL_THICKNESS - BALL_SIZE / 2.0;
        let half_h = GAME_HEIGHT / 2.0 - WALL_THICKNESS - BALL_SIZE / 2.0;
        let left_bound = GAME_CENTER_X - half_w;
        let right_bound = GAME_CENTER_X + half_w;

        if ball_tf.translation.x <= left_bound || ball_tf.translation.x >= right_bound {
            ball.velocity.x *= -1.0;
            ball_tf.translation.x = ball_tf.translation.x.clamp(left_bound, right_bound);
            if let Some(sfx) = sfx.as_ref() {
                play_ping(&mut commands, sfx, 0.14, 1.35);
            }
        }
        if ball_tf.translation.y >= half_h {
            ball.velocity.y *= -1.0;
            ball_tf.translation.y = half_h;
            if let Some(sfx) = sfx.as_ref() {
                play_ping(&mut commands, sfx, 0.14, 1.35);
            }
        }

        let ball_pos = ball_tf.translation.truncate();
        let ball_half = BALL_SIZE / 2.0;

        let pad_half_w = paddle_width / 2.0;
        let pad_top = paddle_pos.y + PADDLE_HEIGHT / 2.0;
        let ball_bottom = ball_pos.y - ball_half;

        if ball.velocity.y < 0.0
            && ball_pos.x > paddle_pos.x - pad_half_w - ball_half
            && ball_pos.x < paddle_pos.x + pad_half_w + ball_half
            && ball_bottom <= pad_top
            && ball_bottom > pad_top - 12.0
        {
            let hit = (ball_pos.x - paddle_pos.x) / pad_half_w;
            let speed = ball.velocity.length();
            let angle = hit * std::f32::consts::FRAC_PI_3;
            ball.velocity.x = speed * angle.sin();
            ball.velocity.y = speed * angle.cos().abs();
            ball_tf.translation.y = pad_top + ball_half + 1.0;
            if let Some(sfx) = sfx.as_ref() {
                play_ping(&mut commands, sfx, 0.18, 1.3);
            }
        }

        let brk_h = Vec2::new(BRICK_WIDTH / 2.0, BRICK_HEIGHT / 2.0);
        for (entity, brick_tf, _brick) in &brick_q {
            let bp = brick_tf.translation.truncate();
            let d = ball_pos - bp;
            let ox = ball_half + brk_h.x - d.x.abs();
            let oy = ball_half + brk_h.y - d.y.abs();
            if ox > 0.0 && oy > 0.0 {
                if ox < oy {
                    ball.velocity.x *= -1.0;
                } else {
                    ball.velocity.y *= -1.0;
                }
                if let Some(sfx) = sfx.as_ref() {
                    play_ping(&mut commands, sfx, 0.22, 1.28);
                }
                let row = ((bp.y - start_y_for_row()).abs() / (BRICK_HEIGHT + BRICK_GAP)).round() as usize;
                spawn_particles(&mut commands, bp, BRICK_COLORS[row.min(5)]);

                let mut points: u32 = 10;
                let mut float_text_opt: Option<String> = None;
                if let Ok(buff) = buff_q.get(entity) {
                    match buff.buff_type {
                        BuffType::Plus10 => {
                            points = 20;
                            float_text_opt = Some(format!("+{}", game.score_multiplier * points));
                        }
                        BuffType::Plus20 => {
                            points = 30;
                            float_text_opt = Some(format!("+{}", game.score_multiplier * points));
                        }
                        BuffType::Times2 => {
                            game.score_multiplier = 2;
                            float_text_opt = Some("x2!".to_string());
                        }
                        BuffType::Times3 => {
                            game.score_multiplier = 3;
                            float_text_opt = Some("x3!".to_string());
                        }
                        BuffType::PlusLife => {
                            game.lives = (game.lives + 1).min(9);
                            float_text_opt = Some("+1".to_string());
                        }
                    }
                }

                if let Some(text) = float_text_opt {
                    let start_y = if bp.y > GAME_HEIGHT / 2.0 - 90.0 {
                        bp.y - 28.0
                    } else {
                        bp.y + 20.0
                    };
                    commands.spawn((
                        Text2d::new(text),
                        TextFont { font_size: 24.0, ..default() },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        TextLayout::new_with_justify(JustifyText::Center),
                        Transform::from_xyz(bp.x, start_y, 5.0),
                        FloatText {
                            lifetime: Timer::from_seconds(0.9, TimerMode::Once),
                        },
                    ));
                }

                game.score += game.score_multiplier * points;

                for (text_entity, buff_text) in text_q.iter() {
                    if buff_text.brick_entity == entity {
                        commands.entity(text_entity).despawn();
                    }
                }

                commands.entity(entity).despawn();
                break;
            }
        }
    }

    if brick_q.iter().next().is_none() {
        spawn_bricks(&mut commands, game.difficulty.brick_rows());
    }
}

fn start_y_for_row() -> f32 {
    230.0
}

fn play_ping(commands: &mut Commands, sfx: &SfxHandles, volume: f32, speed: f32) {
    commands.spawn((
        AudioPlayer::new(sfx.ping.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::new(volume))
            .with_speed(speed),
    ));
}

fn score_review(score: u32) -> (&'static str, &'static str) {
    match score {
        0..=100 => ("D", "Getting Started"),
        101..=220 => ("C", "On The Rise"),
        221..=380 => ("B", "Solid Rhythm"),
        381..=560 => ("A", "On Fire"),
        _ => ("S", "Brick Master"),
    }
}

/// Detect ball falling below screen
pub fn detect_death(
    mut commands: Commands,
    mut game: ResMut<GameState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut circle_materials: ResMut<Assets<CircleMaterial>>,
    ball_q: Query<(Entity, &Transform), With<Ball>>,
    brick_q: Query<Entity, (With<Brick>, Without<Ball>)>,
    buff_text_q: Query<Entity, With<BuffText>>,
) {
    if game.game_over || !game.started {
        return;
    }
    for (ball_entity, tf) in &ball_q {
        if tf.translation.y < -GAME_HEIGHT / 2.0 - 50.0 {
            game.lives -= 1;
            if game.lives == 0 {
                game.game_over = true;
                let (rank, review) = score_review(game.score);
                commands.entity(ball_entity).despawn();
                for e in &brick_q {
                    commands.entity(e).despawn();
                }
                for e in &buff_text_q {
                    commands.entity(e).despawn();
                }

                commands.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(180.0),
                        top: Val::Px(170.0),
                        width: Val::Px(440.0),
                        height: Val::Px(230.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.95)),
                    BorderRadius::all(Val::Px(14.0)),
                    Outline {
                        color: Color::srgba(1.0, 1.0, 1.0, 0.4),
                        width: Val::Px(1.0),
                        offset: Val::Px(0.0),
                    },
                    GameOverText,
                )).with_children(|parent| {
                    parent.spawn((
                        Text::new("Game Over"),
                        TextFont { font_size: 38.0, ..default() },
                        TextColor(Color::srgb(1.0, 0.4, 0.4)),
                    ));
                    parent.spawn((
                        Text::new(format!(
                            "Difficulty: {}    Score: {}",
                            game.difficulty.short_label(),
                            game.score
                        )),
                        TextFont { font_size: 20.0, ..default() },
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
                    ));
                    parent.spawn((
                        Text::new(format!("Rating: {}", rank)),
                        TextFont { font_size: 26.0, ..default() },
                        TextColor(Color::srgb(1.0, 0.9, 0.35)),
                    ));
                    parent.spawn((
                        Text::new(review),
                        TextFont { font_size: 18.0, ..default() },
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
                    ));

                    parent.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(18.0),
                            margin: UiRect::top(Val::Px(12.0)),
                            ..default()
                        },
                    )).with_children(|row| {
                        row.spawn((
                            Node {
                                width: Val::Px(130.0),
                                height: Val::Px(44.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 0.65, 1.0)),
                            BorderRadius::all(Val::Px(10.0)),
                            Button,
                            GameOverRetryButton,
                        )).with_children(|btn| {
                            btn.spawn((
                                Text::new("Retry"),
                                TextFont { font_size: 22.0, ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });

                        row.spawn((
                            Node {
                                width: Val::Px(130.0),
                                height: Val::Px(44.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.8, 0.25, 0.25)),
                            BorderRadius::all(Val::Px(10.0)),
                            Button,
                            GameOverExitButton,
                        )).with_children(|btn| {
                            btn.spawn((
                                Text::new("Exit"),
                                TextFont { font_size: 22.0, ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });
                });
            } else {
                commands.entity(ball_entity).despawn();
                spawn_ball(&mut commands, &mut meshes, &mut circle_materials, game.difficulty.ball_speed());
            }
        }
    }
}
