use bevy::prelude::*;
use rand::Rng;
use crate::config::Difficulty;

#[derive(Component)]
pub struct Paddle;

#[derive(Component)]
pub struct Ball {
    pub velocity: Vec2,
}

#[derive(Component)]
pub struct Brick;

/// 标记砖块带有 buff
#[derive(Component)]
pub struct BrickBuff {
    pub buff_type: BuffType,
}

/// buff 类型定义
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuffType {
    Plus10,   // +10 分
    Plus20,   // +20 分
    Times2,   // 本块分数 x2
    Times3,   // 本块分数 x3
    PlusLife, // +1 生命
}

impl BuffType {
    /// 随机生成一个 buff
    pub fn random(rng: &mut rand::rngs::ThreadRng) -> Self {
        let all = [Self::Plus10, Self::Plus20, Self::Times2, Self::Times3, Self::PlusLife];
        // 权重：加分类 60%，倍率类 30%，生命 10%
        let weights = [30, 30, 20, 15, 5];
        let total: u32 = weights.iter().sum();
        let mut roll = rng.random_range(0..total);
        for (i, w) in weights.iter().enumerate() {
            if roll < *w { return all[i]; }
            roll -= *w;
        }
        Self::Plus10
    }

    /// buff 显示文字
    pub fn label(self) -> &'static str {
        match self {
            Self::Plus10 => "+10",
            Self::Plus20 => "+20",
            Self::Times2 => "x2",
            Self::Times3 => "x3",
            Self::PlusLife => "+1",
        }
    }
}

/// 浮动文字组件（击中砖块时的得分飘字）
#[derive(Component)]
pub struct FloatText {
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct Particle {
    pub lifetime: Timer,
    pub velocity: Vec2,
}

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct LivesText;

#[derive(Component)]
pub struct GameOverText;

#[derive(Component)]
pub struct GameOverRetryButton;

#[derive(Component)]
pub struct GameOverExitButton;

#[derive(Component)]
pub struct DifficultyText;

#[derive(Component)]
pub struct DifficultyButton(pub Difficulty);

#[derive(Component)]
pub struct StartPromptText;

#[derive(Component)]
pub struct BackgroundStar {
    pub speed: f32,
    pub twinkle_speed: f32,
    pub phase: f32,
}
