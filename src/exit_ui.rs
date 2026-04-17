use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Component)]
pub struct ExitConfirmOverlay;

#[derive(Component)]
pub struct ExitConfirmYes;

#[derive(Component)]
pub struct ExitConfirmNo;

#[derive(Resource, Default)]
pub struct ExitConfirmShowing(pub bool);

/// Show exit confirmation when X is clicked — window stays open during dialog
pub fn on_window_close_request(
    mut events: EventReader<bevy::window::WindowCloseRequested>,
    mut showing: ResMut<ExitConfirmShowing>,
    existing: Query<Entity, With<ExitConfirmOverlay>>,
) {
    let count = events.len();
    for ev in events.read() {
        info!("WindowCloseRequested event received! window={:?}", ev.window);
        if !showing.0 && existing.is_empty() {
            showing.0 = true;
            info!("Exit confirm dialog shown");
        }
    }
    if count > 0 {
        info!("Processed {} WindowCloseRequested events, showing={}", count, showing.0);
    }
}

/// Spawn confirmation overlay
pub fn show_exit_confirm(
    mut commands: Commands,
    showing: Res<ExitConfirmShowing>,
    existing: Query<Entity, With<ExitConfirmOverlay>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    if !showing.0 || !existing.is_empty() {
        return;
    }
    if windows.is_empty() {
        return;
    }

    // Button layout: each button 110px wide, gap 24px → centered
    // Total row width = 110 + 24 + 110 = 244
    // Yes button left edge = center - 122, No button = center + 2
    // Button row vertical center = dialog center + 12 (matches dialog layout)

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        ExitConfirmOverlay,
    )).with_children(|parent| {
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(28.0),
                padding: UiRect::all(Val::Px(40.0)),
                width: Val::Px(320.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.12, 0.18, 0.95)),
            BorderRadius::all(Val::Px(16.0)),
            Outline {
                color: Color::srgba(1.0, 1.0, 1.0, 0.4),
                width: Val::Px(1.0),
                offset: Val::Px(0.0),
            },
        )).with_children(|dialog| {
            dialog.spawn((
                Text::new("Exit Game?"),
                TextFont { font_size: 32.0, ..default() },
                TextColor(Color::srgb(1.0, 1.0, 1.0)),
            ));
            dialog.spawn((
                Text::new("Your progress will not be saved"),
                TextFont { font_size: 14.0, ..default() },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.5)),
            ));

            dialog.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(24.0),
                    ..default()
                },
            )).with_children(|row| {
                // Exit (red)
                row.spawn((
                    Node {
                        width: Val::Px(110.0),
                        height: Val::Px(48.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.85, 0.2, 0.2)),
                    BorderRadius::all(Val::Px(10.0)),
                    Button,
                    ExitConfirmYes,
                )).with_children(|btn| {
                    btn.spawn((
                        Text::new("Exit"),
                        TextFont { font_size: 22.0, ..default() },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    ));
                });

                // Cancel (green)
                row.spawn((
                    Node {
                        width: Val::Px(110.0),
                        height: Val::Px(48.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.7, 0.3)),
                    BorderRadius::all(Val::Px(10.0)),
                    Button,
                    ExitConfirmNo,
                )).with_children(|btn| {
                    btn.spawn((
                        Text::new("Cancel"),
                        TextFont { font_size: 22.0, ..default() },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    ));
                });
            });
        });
    });
}

/// Handle button clicks via Bevy's native UI interaction system.
pub fn handle_exit_buttons(
    mut commands: Commands,
    mut showing: ResMut<ExitConfirmShowing>,
    overlay_query: Query<Entity, With<ExitConfirmOverlay>>,
    yes_interaction_q: Query<&Interaction, (Changed<Interaction>, With<ExitConfirmYes>)>,
    no_interaction_q: Query<&Interaction, (Changed<Interaction>, With<ExitConfirmNo>)>,
    mut exit_writer: EventWriter<AppExit>,
) {
    if !showing.0 {
        return;
    }

    for interaction in &yes_interaction_q {
        if *interaction == Interaction::Pressed {
            showing.0 = false;
            for entity in &overlay_query {
                commands.entity(entity).despawn_recursive();
            }
            exit_writer.send(AppExit::Success);
            return;
        }
    }

    for interaction in &no_interaction_q {
        if *interaction == Interaction::Pressed {
            showing.0 = false;
            for entity in &overlay_query {
                commands.entity(entity).despawn_recursive();
            }
            return;
        }
    }
}

/// Debug: trigger exit dialog with F10 key (for testing)
pub fn debug_trigger_exit(
    keys: Res<ButtonInput<KeyCode>>,
    mut showing: ResMut<ExitConfirmShowing>,
    existing: Query<Entity, With<ExitConfirmOverlay>>,
) {
    if keys.just_pressed(KeyCode::F10) && !showing.0 && existing.is_empty() {
        showing.0 = true;
        info!("Exit dialog triggered by F10");
    }
}

/// Custom exit-on-all-closed that respects the confirmation dialog
pub fn custom_exit_on_all_closed(
    windows: Query<&Window, With<PrimaryWindow>>,
    showing: Res<ExitConfirmShowing>,
    mut exit_writer: EventWriter<AppExit>,
) {
    if windows.is_empty() && !showing.0 {
        exit_writer.send(AppExit::Success);
    }
}

/// When window closes and user hasn't cancelled, clean up overlay
pub fn cleanup_on_window_close(
    mut showing: ResMut<ExitConfirmShowing>,
    windows: Query<&Window, With<PrimaryWindow>>,
    overlay_query: Query<Entity, With<ExitConfirmOverlay>>,
    mut commands: Commands,
) {
    if windows.is_empty() && showing.0 {
        showing.0 = false;
        for entity in &overlay_query {
            commands.entity(entity).despawn_recursive();
        }
    }
}
