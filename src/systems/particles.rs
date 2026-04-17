use bevy::prelude::*;
use rand::Rng;
use crate::components::*;

pub fn spawn_particles(commands: &mut Commands, pos: Vec2, color: Color) {
    let mut rng = rand::rng();
    for _ in 0..8 {
        let vel = Vec2::new(rng.random_range(-200.0..200.0), rng.random_range(-200.0..200.0));
        commands.spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::splat(4.0)),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 1.0),
            Particle {
                lifetime: Timer::from_seconds(0.4, TimerMode::Once),
                velocity: vel,
            },
        ));
    }
}

pub fn tick_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Particle, Entity)>,
) {
    for (mut tf, mut particle, entity) in &mut query {
        particle.lifetime.tick(time.delta());
        if particle.lifetime.finished() {
            commands.entity(entity).despawn();
        } else {
            tf.translation.x += particle.velocity.x * time.delta_secs();
            tf.translation.y += particle.velocity.y * time.delta_secs();
            tf.scale = Vec3::splat(1.0 - particle.lifetime.fraction());
        }
    }
}
