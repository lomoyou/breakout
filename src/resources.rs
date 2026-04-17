use bevy::prelude::*;
use crate::config::Difficulty;

#[derive(Resource, Clone)]
pub struct SfxHandles {
    pub ping: Handle<AudioSource>,
}

#[derive(Resource)]
pub struct GameState {
    pub score: u32,
    pub lives: u8,
    pub started: bool,
    pub game_over: bool,
    pub difficulty: Difficulty,
    pub score_multiplier: u32, // 当前分数倍率（来自 x2/x3 buff，每回合重置）
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            score: 0,
            lives: 3,
            started: false,
            game_over: false,
            difficulty: Difficulty::default(),
            score_multiplier: 1,
        }
    }
}
