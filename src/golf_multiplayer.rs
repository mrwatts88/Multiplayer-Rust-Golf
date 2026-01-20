use crate::golf_course::Position;

/// State tracking for the opponent player
#[derive(Clone)]
pub struct OpponentState {
    pub hole_idx: usize,
    pub ball_position: Position,
    pub strokes: Vec<i32>, // All 18 holes
    pub last_roll: Option<i32>,
}

impl OpponentState {
    pub fn new() -> Self {
        OpponentState {
            hole_idx: 0,
            ball_position: Position::new(10, 27), // Default tee position
            strokes: vec![0; 18],
            last_roll: None,
        }
    }

    /// Update opponent's state from network message
    pub fn update(&mut self, hole_idx: usize, ball_position: Position, strokes: i32) {
        self.hole_idx = hole_idx;
        self.ball_position = ball_position;
        if hole_idx < 18 {
            self.strokes[hole_idx] = strokes;
        }
    }

    /// Update opponent's dice roll
    pub fn update_roll(&mut self, roll: i32) {
        self.last_roll = Some(roll);
    }

    /// Get total score for all completed holes
    pub fn total_score(&self) -> i32 {
        self.strokes.iter().sum()
    }

    /// Get number of completed holes
    pub fn holes_completed(&self) -> usize {
        self.strokes.iter().filter(|&&s| s > 0).count()
    }
}

impl Default for OpponentState {
    fn default() -> Self {
        Self::new()
    }
}
