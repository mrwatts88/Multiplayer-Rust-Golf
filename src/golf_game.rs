use crate::golf_course::{Course, Hole, Position, Terrain};
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameState {
    WaitingForRoll,      // Waiting for user to click "Roll Dice"
    ShowingDestinations, // Showing valid destinations after roll
    HoleComplete,        // Current hole finished
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CommittedAction {
    None,        // Haven't chosen yet this turn
    Roll,        // Committed to a roll
    Putt,        // Committed to a putt
}

#[derive(Clone)]
struct HoleState {
    ball_position: Position,
    strokes: i32,
    state: GameState,
    dice_roll: Option<i32>,
    valid_destinations: Vec<Position>,
    shot_history: Vec<Position>,
    committed_action: CommittedAction,
}

impl HoleState {
    fn new(tee_pos: Position) -> Self {
        HoleState {
            ball_position: tee_pos,
            strokes: 0,
            state: GameState::WaitingForRoll,
            dice_roll: None,
            valid_destinations: Vec::new(),
            shot_history: vec![tee_pos],
            committed_action: CommittedAction::None,
        }
    }
}

pub struct GameSession {
    pub course: Course,
    pub current_hole_idx: usize,
    pub ball_position: Position,
    pub strokes: Vec<i32>,  // Strokes for each hole (18 elements)
    pub current_hole_strokes: i32,
    pub state: GameState,
    pub dice_roll: Option<i32>,
    pub valid_destinations: Vec<Position>,
    pub shot_history: Vec<Position>,  // Path of ball for current hole
    hole_states: Vec<HoleState>,  // State for all 18 holes
    pub committed_action: CommittedAction,
}

impl GameSession {
    pub fn new_game() -> Self {
        let course = Course::new();
        let ball_position = course.holes[0].tee_pos;

        // Initialize hole states for all 18 holes
        let mut hole_states = Vec::new();
        for i in 0..18 {
            let tee_pos = course.holes[i].tee_pos;
            hole_states.push(HoleState::new(tee_pos));
        }

        GameSession {
            course,
            current_hole_idx: 0,
            ball_position,
            strokes: vec![0; 18],
            current_hole_strokes: 0,
            state: GameState::WaitingForRoll,
            dice_roll: None,
            valid_destinations: Vec::new(),
            shot_history: vec![ball_position],
            hole_states,
            committed_action: CommittedAction::None,
        }
    }

    pub fn current_hole(&self) -> &Hole {
        &self.course.holes[self.current_hole_idx]
    }

    pub fn is_on_green(&self) -> bool {
        let hole = self.current_hole();
        match hole.get_terrain(&self.ball_position) {
            Some(Terrain::Green) => true,
            _ => false,
        }
    }

    pub fn roll_dice(&mut self) -> i32 {
        // Only allow if not already committed to an action
        if self.committed_action != CommittedAction::None {
            return self.dice_roll.unwrap_or(0); // Return existing roll, don't change
        }

        let mut rng = rand::thread_rng();

        // Calculate distance to hole using Pythagorean theorem
        let hole = self.current_hole();
        let distance_to_hole = self.ball_position.distance_to(&hole.hole_pos);

        // Choose roll range based on distance
        let base_roll = if distance_to_hole > 10.0 {
            rng.random_range(5..=12)  // Far from hole: 5-12
        } else {
            rng.random_range(2..=8)   // Close to hole: 2-8
        };

        // Apply terrain modifiers
        let modified_distance = self.get_distance_with_terrain_modifier(base_roll);

        self.dice_roll = Some(modified_distance);
        self.valid_destinations = self.calculate_valid_destinations(modified_distance);
        self.state = GameState::ShowingDestinations;
        self.committed_action = CommittedAction::Roll;

        modified_distance
    }

    pub fn start_putt(&mut self) {
        // Only allow if not already committed to an action
        if self.committed_action != CommittedAction::None {
            return; // Don't change anything
        }

        self.dice_roll = Some(1); // Display as "Putt: 1" or "Roll: 1"
        self.valid_destinations = self.calculate_adjacent_destinations();
        self.state = GameState::ShowingDestinations;
        self.committed_action = CommittedAction::Putt;
    }

    fn auto_putt(&mut self) {
        // Auto-putt when landing on green - doesn't commit to prevent locking
        self.dice_roll = Some(1);
        self.valid_destinations = self.calculate_adjacent_destinations();
        self.state = GameState::ShowingDestinations;
        // Don't set committed_action - let user choose Roll or Putt
    }

    fn calculate_adjacent_destinations(&self) -> Vec<Position> {
        let mut destinations = Vec::new();

        // Check all 8 directions: N, NE, E, SE, S, SW, W, NW
        let offsets = [
            (-1, -1), (0, -1), (1, -1), // Top row
            (-1, 0), (1, 0),             // Middle row
            (-1, 1), (0, 1), (1, 1),     // Bottom row
        ];

        for (dx, dy) in offsets.iter() {
            let pos = Position::new(self.ball_position.x + dx, self.ball_position.y + dy);

            if self.is_valid_landing_spot(&pos) {
                destinations.push(pos);
            }
        }

        destinations
    }

    fn get_distance_with_terrain_modifier(&self, base_distance: i32) -> i32 {
        let hole = self.current_hole();
        let terrain = hole.get_terrain(&self.ball_position);

        match terrain {
            Some(Terrain::Fairway) => (base_distance + 1).min(12).max(1),
            Some(Terrain::Sand) => (base_distance - 1).max(1),
            _ => base_distance,
        }
    }

    fn calculate_valid_destinations(&self, distance: i32) -> Vec<Position> {
        let mut destinations = Vec::new();
        let hole = self.current_hole();
        let distance_f = distance as f32;

        // Check all grid positions
        for y in 0..hole.height() {
            for x in 0..hole.width() {
                let pos = Position::new(x, y);
                let dist = self.ball_position.distance_to(&pos);

                // Check if within distance threshold (within 0.5 grid cells)
                if (dist - distance_f).abs() < 0.5 && self.is_valid_landing_spot(&pos) {
                    destinations.push(pos);
                }
            }
        }

        destinations
    }

    fn is_valid_landing_spot(&self, pos: &Position) -> bool {
        let hole = self.current_hole();

        // Check if position is within bounds
        if pos.x < 0 || pos.x >= hole.width() || pos.y < 0 || pos.y >= hole.height() {
            return false;
        }

        // Check terrain
        match hole.get_terrain(pos) {
            Some(Terrain::Water) | Some(Terrain::Trees) => false,
            Some(_) => true,
            None => false,
        }
    }

    pub fn select_destination(&mut self, pos: Position) -> bool {
        // Check if the position is in valid destinations
        if !self.valid_destinations.contains(&pos) {
            return false;
        }

        // Move the ball
        self.ball_position = pos;
        self.current_hole_strokes += 1;
        self.shot_history.push(pos);

        // Clear destinations and dice roll
        self.valid_destinations.clear();
        self.dice_roll = None;
        self.committed_action = CommittedAction::None;

        // Check if hole is complete
        if self.check_hole_complete() {
            self.state = GameState::HoleComplete;
            self.strokes[self.current_hole_idx] = self.current_hole_strokes;
            self.save_current_hole_state(); // Save completed state
        } else {
            // Auto-select putt mode if on green, otherwise wait for roll
            if self.is_on_green() {
                self.auto_putt(); // Use auto_putt to avoid committing
            } else {
                self.state = GameState::WaitingForRoll;
            }
            self.save_current_hole_state(); // Save in-progress state
        }

        true
    }

    pub fn check_hole_complete(&self) -> bool {
        let hole = self.current_hole();
        self.ball_position == hole.hole_pos
    }

    pub fn next_hole(&mut self) {
        if self.current_hole_idx < 17 {
            // Save current hole state before switching
            self.save_current_hole_state();
            self.current_hole_idx += 1;
            self.load_hole_state();
        }
    }

    pub fn prev_hole(&mut self) {
        if self.current_hole_idx > 0 {
            // Save current hole state before switching
            self.save_current_hole_state();
            self.current_hole_idx -= 1;
            self.load_hole_state();
        }
    }

    fn save_current_hole_state(&mut self) {
        let idx = self.current_hole_idx;
        self.hole_states[idx].ball_position = self.ball_position;
        self.hole_states[idx].strokes = self.current_hole_strokes;
        self.hole_states[idx].state = self.state;
        self.hole_states[idx].dice_roll = self.dice_roll;
        self.hole_states[idx].valid_destinations = self.valid_destinations.clone();
        self.hole_states[idx].shot_history = self.shot_history.clone();
        self.hole_states[idx].committed_action = self.committed_action;
    }

    fn load_hole_state(&mut self) {
        // Load the current hole's state (after index has been changed)
        let new_state = &self.hole_states[self.current_hole_idx];
        self.ball_position = new_state.ball_position;
        self.current_hole_strokes = new_state.strokes;
        self.state = new_state.state;
        self.dice_roll = new_state.dice_roll;
        self.valid_destinations = new_state.valid_destinations.clone();
        self.shot_history = new_state.shot_history.clone();
        self.committed_action = new_state.committed_action;
    }

    pub fn total_score(&self) -> i32 {
        self.strokes.iter().sum()
    }

    pub fn holes_completed(&self) -> usize {
        self.strokes.iter().filter(|&&s| s > 0).count()
    }

    pub fn is_hole_complete(&self) -> bool {
        self.state == GameState::HoleComplete || self.strokes[self.current_hole_idx] > 0
    }

    pub fn reset_game(&mut self) {
        // Reset all hole states to initial
        self.hole_states.clear();
        for i in 0..18 {
            let tee_pos = self.course.holes[i].tee_pos;
            self.hole_states.push(HoleState::new(tee_pos));
        }

        // Reset global state
        self.strokes = vec![0; 18];
        self.current_hole_idx = 0;

        // Load hole 1
        self.load_hole_state();
    }
}
