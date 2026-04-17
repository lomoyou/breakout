use bevy::prelude::*;

pub const PADDLE_HEIGHT: f32 = 16.0;
pub const PADDLE_SPEED: f32 = 800.0;
pub const BALL_SIZE: f32 = 12.0;
pub const BRICK_WIDTH: f32 = 70.0;
pub const BRICK_HEIGHT: f32 = 24.0;
pub const BRICK_GAP: f32 = 4.0;
pub const BRICK_COLS: usize = 10;

/// Game area dimensions (left part with walls)
pub const GAME_WIDTH: f32 = 800.0;
pub const GAME_HEIGHT: f32 = 600.0;

/// UI panel width (right part, no walls)
pub const PANEL_WIDTH: f32 = 200.0;

/// Total window = game area + UI panel
pub const WINDOW_WIDTH: f32 = GAME_WIDTH + PANEL_WIDTH;  // 1000
pub const WINDOW_HEIGHT: f32 = GAME_HEIGHT;               // 600

/// Keep gameplay area visually on the left side.
pub const GAME_CENTER_X: f32 = -PANEL_WIDTH / 2.0;
pub const GAME_LEFT_X: f32 = GAME_CENTER_X - GAME_WIDTH / 2.0;
pub const GAME_RIGHT_X: f32 = GAME_CENTER_X + GAME_WIDTH / 2.0;

/// UI panel starts at this x in window-pixel coordinates (for Bevy UI Node::left).
pub const PANEL_LEFT_PX: f32 = GAME_WIDTH;

pub const WALL_THICKNESS: f32 = 10.0;
pub const WALL_COLOR: Color = Color::srgb(0.93, 0.93, 0.93);
pub const FRAME_COLOR: Color = Color::srgb(0.45, 0.45, 0.48);

pub const PADDLE_Y: f32 = -240.0;
pub const BALL_Y: f32 = -220.0;

pub const PADDLE_COLOR: Color = WALL_COLOR;
pub const BALL_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);

pub const BRICK_COLORS: [Color; 6] = [
    Color::srgb(1.0, 0.3, 0.3),
    Color::srgb(1.0, 0.5, 0.2),
    Color::srgb(1.0, 0.9, 0.2),
    Color::srgb(0.3, 1.0, 0.3),
    Color::srgb(0.3, 0.7, 1.0),
    Color::srgb(0.7, 0.3, 1.0),
];

/// Difficulty presets
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];

    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
        }
    }

    pub fn ball_speed(self) -> f32 {
        match self {
            Self::Easy => 300.0,
            Self::Normal => 400.0,
            Self::Hard => 520.0,
        }
    }

    pub fn paddle_width(self) -> f32 {
        match self {
            Self::Easy => 160.0,
            Self::Normal => 120.0,
            Self::Hard => 80.0,
        }
    }

    pub fn lives(self) -> u8 {
        match self {
            Self::Easy => 5,
            Self::Normal => 3,
            Self::Hard => 2,
        }
    }

    pub fn brick_rows(self) -> usize {
        match self {
            Self::Easy => 5,
            Self::Normal => 6,
            Self::Hard => 8,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::Easy => Color::srgb(0.3, 1.0, 0.3),
            Self::Normal => Color::srgb(1.0, 1.0, 0.3),
            Self::Hard => Color::srgb(1.0, 0.3, 0.3),
        }
    }
}
