use crate::golf_course::{Hole, Position, Terrain};
use crate::golf_game::GameSession;
use macroquad::prelude::*;

pub struct Button {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub text: String,
    pub enabled: bool,
}

impl Button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, text: &str, enabled: bool) -> Self {
        Button {
            x,
            y,
            width,
            height,
            text: text.to_string(),
            enabled,
        }
    }

    pub fn draw(&self) {
        let bg_color = if self.enabled {
            Color::new(0.3, 0.3, 0.8, 1.0)
        } else {
            Color::new(0.2, 0.2, 0.2, 1.0)
        };

        let text_color = if self.enabled { WHITE } else { GRAY };

        draw_rectangle(self.x, self.y, self.width, self.height, bg_color);
        draw_rectangle_lines(self.x, self.y, self.width, self.height, 2.0, WHITE);

        let text_size = 20.0;
        let text_width = measure_text(&self.text, None, text_size as u16, 1.0).width;
        let text_x = self.x + (self.width - text_width) / 2.0;
        let text_y = self.y + self.height / 2.0 + text_size / 3.0;

        draw_text(&self.text, text_x, text_y, text_size, text_color);
    }

    pub fn is_clicked(&self, mx: f32, my: f32) -> bool {
        self.enabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }
}

// Color constants
pub const TEE_COLOR: Color = Color::new(0.8, 0.8, 0.0, 1.0);
pub const FAIRWAY_COLOR: Color = Color::new(0.2, 0.8, 0.2, 1.0);
pub const ROUGH_COLOR: Color = Color::new(0.1, 0.6, 0.1, 1.0);
pub const SAND_COLOR: Color = Color::new(0.9, 0.85, 0.6, 1.0);
pub const WATER_COLOR: Color = Color::new(0.2, 0.4, 0.8, 1.0);
pub const TREES_COLOR: Color = Color::new(0.0, 0.3, 0.0, 1.0);
pub const GREEN_COLOR: Color = Color::new(0.3, 0.9, 0.3, 1.0);
pub const HOLE_COLOR: Color = Color::new(0.0, 0.0, 0.0, 1.0);
pub const BALL_COLOR: Color = WHITE;
pub const HIGHLIGHT_COLOR: Color = Color::new(1.0, 1.0, 0.0, 0.6);
pub const SHOT_LINE_COLOR: Color = Color::new(1.0, 1.0, 1.0, 0.5);

fn terrain_color(terrain: Terrain) -> Color {
    match terrain {
        Terrain::Tee => TEE_COLOR,
        Terrain::Fairway => FAIRWAY_COLOR,
        Terrain::Rough => ROUGH_COLOR,
        Terrain::Sand => SAND_COLOR,
        Terrain::Water => WATER_COLOR,
        Terrain::Trees => TREES_COLOR,
        Terrain::Green => GREEN_COLOR,
        Terrain::Hole => HOLE_COLOR,
    }
}

fn draw_rounded_rectangle(x: f32, y: f32, width: f32, height: f32, radius: f32, color: Color) {
    // Draw center rectangles
    draw_rectangle(x + radius, y, width - radius * 2.0, height, color);
    draw_rectangle(x, y + radius, width, height - radius * 2.0, color);

    // Draw corner circles
    draw_circle(x + radius, y + radius, radius, color); // Top-left
    draw_circle(x + width - radius, y + radius, radius, color); // Top-right
    draw_circle(x + radius, y + height - radius, radius, color); // Bottom-left
    draw_circle(x + width - radius, y + height - radius, radius, color); // Bottom-right
}

pub fn draw_grid(hole: &Hole, cell_size: f32, offset_x: f32, offset_y: f32) {
    for y in 0..hole.height() {
        for x in 0..hole.width() {
            let pos = Position::new(x, y);
            if let Some(terrain) = hole.get_terrain(&pos) {
                let screen_x = offset_x + x as f32 * cell_size;
                let screen_y = offset_y + y as f32 * cell_size;

                // Draw base terrain color
                draw_rectangle(
                    screen_x,
                    screen_y,
                    cell_size,
                    cell_size,
                    terrain_color(terrain),
                );

                // Special rendering for trees: two-tone with rounded inner square
                if terrain == Terrain::Trees {
                    // First fill entire square with rough color
                    draw_rectangle(screen_x, screen_y, cell_size, cell_size, ROUGH_COLOR);

                    // Now draw darker tree inner square with padding
                    let padding = cell_size * 0.15;
                    let inner_size = cell_size - (padding * 2.0);
                    let inner_x = screen_x + padding;
                    let inner_y = screen_y + padding;

                    // Draw rounded rectangle for tree center
                    let corner_radius = inner_size * 0.25;
                    draw_rounded_rectangle(
                        inner_x,
                        inner_y,
                        inner_size,
                        inner_size,
                        corner_radius,
                        TREES_COLOR,
                    );
                }

                // Draw grid lines
                draw_rectangle_lines(
                    screen_x,
                    screen_y,
                    cell_size,
                    cell_size,
                    0.5,
                    Color::new(0.0, 0.0, 0.0, 0.2),
                );

                // Draw center dot for position reference
                let center_x = screen_x + cell_size / 2.0;
                let center_y = screen_y + cell_size / 2.0;
                draw_circle(center_x, center_y, 1.5, Color::new(1.0, 1.0, 1.0, 0.3));
            }
        }
    }
}

pub fn draw_ball(pos: Position, cell_size: f32, offset: (f32, f32)) {
    let screen_x = offset.0 + pos.x as f32 * cell_size + cell_size / 2.0;
    let screen_y = offset.1 + pos.y as f32 * cell_size + cell_size / 2.0;

    // Draw shadow
    draw_circle(screen_x + 1.0, screen_y + 1.0, cell_size / 3.0, Color::new(0.0, 0.0, 0.0, 0.3));

    // Draw ball
    draw_circle(screen_x, screen_y, cell_size / 3.0, BALL_COLOR);
}

pub fn draw_shot_history(history: &[Position], cell_size: f32, offset: (f32, f32)) {
    if history.len() < 2 {
        return;
    }

    for i in 0..history.len() - 1 {
        let from = &history[i];
        let to = &history[i + 1];

        let x1 = offset.0 + from.x as f32 * cell_size + cell_size / 2.0;
        let y1 = offset.1 + from.y as f32 * cell_size + cell_size / 2.0;
        let x2 = offset.0 + to.x as f32 * cell_size + cell_size / 2.0;
        let y2 = offset.1 + to.y as f32 * cell_size + cell_size / 2.0;

        draw_line(x1, y1, x2, y2, 2.0, SHOT_LINE_COLOR);
    }
}

pub fn draw_valid_destinations(positions: &[Position], cell_size: f32, offset: (f32, f32)) {
    for pos in positions {
        let screen_x = offset.0 + pos.x as f32 * cell_size;
        let screen_y = offset.1 + pos.y as f32 * cell_size;

        draw_rectangle(screen_x, screen_y, cell_size, cell_size, HIGHLIGHT_COLOR);

        // Draw a small circle in the center
        let center_x = screen_x + cell_size / 2.0;
        let center_y = screen_y + cell_size / 2.0;
        draw_circle(center_x, center_y, cell_size / 4.0, Color::new(1.0, 0.8, 0.0, 0.8));
    }
}

pub fn draw_ui(game: &GameSession, _cell_size: f32, grid_offset_y: f32, grid_height: f32) -> Vec<Button> {
    let mut buttons = Vec::new();
    let hole = game.current_hole();

    // Draw header
    let header_text = format!(
        "Hole {}  Par {}  Strokes: {}",
        hole.number, hole.par, game.current_hole_strokes
    );
    draw_text(&header_text, 10.0, 25.0, 24.0, WHITE);

    // Draw buttons area (below grid)
    let button_y = grid_offset_y + grid_height + 10.0;

    // Determine if on green and if hole is complete
    let on_green = game.is_on_green();
    let hole_complete = game.is_hole_complete();

    // Always show all 5 buttons - just disable when not applicable
    let dice_text = if let Some(roll) = game.dice_roll {
        format!("Roll: {}", roll)
    } else {
        "Roll Dice".to_string()
    };

    // Enable Roll button when not hole complete and either waiting OR showing destinations BUT not committed to putt
    let can_roll = !hole_complete
        && (game.state == crate::golf_game::GameState::WaitingForRoll
            || game.state == crate::golf_game::GameState::ShowingDestinations)
        && game.committed_action != crate::golf_game::CommittedAction::Putt;

    // Enable Putt button when on green and not hole complete BUT not committed to roll
    let can_putt = !hole_complete
        && on_green
        && game.committed_action != crate::golf_game::CommittedAction::Roll;

    let roll_btn = Button::new(10.0, button_y, 90.0, 40.0, &dice_text, can_roll);
    let putt_btn = Button::new(110.0, button_y, 70.0, 40.0, "Putt", can_putt);
    let prev_btn = Button::new(190.0, button_y, 70.0, 40.0, "Prev", game.current_hole_idx > 0);
    let next_btn = Button::new(270.0, button_y, 70.0, 40.0, "Next", game.current_hole_idx < 17);
    let reset_btn = Button::new(350.0, button_y, 100.0, 40.0, "Reset", true);

    roll_btn.draw();
    putt_btn.draw();
    prev_btn.draw();
    next_btn.draw();
    reset_btn.draw();

    buttons.push(roll_btn);
    buttons.push(putt_btn);
    buttons.push(prev_btn);
    buttons.push(next_btn);
    buttons.push(reset_btn);

    // Draw hole complete message if applicable
    if game.state == crate::golf_game::GameState::HoleComplete {
        let msg = format!("Hole Complete! {} strokes", game.current_hole_strokes);
        draw_text(&msg, 10.0, button_y + 65.0, 20.0, Color::new(0.0, 1.0, 0.0, 1.0));
    }

    // Draw scorecard
    draw_scorecard(game, button_y + 85.0);

    buttons
}

fn draw_scorecard(game: &GameSession, start_y: f32) {
    draw_text("Scorecard:", 10.0, start_y, 18.0, WHITE);

    let cell_width = 25.0;
    let start_x = 10.0;

    // Draw all 18 holes in a single row
    for i in 0..18 {
        let x = start_x + i as f32 * cell_width;

        // Hole number
        draw_text(&format!("{}", i + 1), x, start_y + 20.0, 14.0, WHITE);

        // Score with par indicator
        let score_text = if game.strokes[i] > 0 {
            let par = game.course.holes[i].par;
            let strokes = game.strokes[i];
            format!("{}/{}", strokes, par)
        } else {
            "-".to_string()
        };

        // Color based on score relative to par
        let score_color = if i == game.current_hole_idx {
            Color::new(1.0, 1.0, 0.0, 1.0) // Yellow for current hole
        } else if game.strokes[i] > 0 {
            let par = game.course.holes[i].par;
            let strokes = game.strokes[i];
            if strokes < par {
                Color::new(0.0, 1.0, 0.0, 1.0) // Green for under par
            } else if strokes > par {
                Color::new(1.0, 0.0, 0.0, 1.0) // Red for over par
            } else {
                WHITE // White for par
            }
        } else {
            WHITE
        };
        draw_text(&score_text, x, start_y + 35.0, 12.0, score_color);
    }

    // Always show total score
    let total_score = game.total_score();
    let total_par: i32 = game.course.holes.iter().map(|h| h.par).sum();
    let score_diff = total_score - total_par;
    let total_text = if score_diff == 0 {
        format!("Total: {} (E)", total_score)
    } else if score_diff > 0 {
        format!("Total: {} (+{})", total_score, score_diff)
    } else {
        format!("Total: {} ({})", total_score, score_diff)
    };

    // Draw total score to the right of the scorecard
    let total_x = start_x + 18.0 * cell_width + 10.0;
    draw_text(&total_text, total_x, start_y + 27.0, 16.0, WHITE);
}

pub fn draw_button(x: f32, y: f32, width: f32, height: f32, text: &str, enabled: bool) {
    let bg_color = if enabled {
        Color::new(0.3, 0.3, 0.8, 1.0)
    } else {
        Color::new(0.2, 0.2, 0.2, 1.0)
    };

    let text_color = if enabled { WHITE } else { GRAY };

    draw_rectangle(x, y, width, height, bg_color);
    draw_rectangle_lines(x, y, width, height, 2.0, WHITE);

    let text_size = 20.0;
    let text_width = measure_text(text, None, text_size as u16, 1.0).width;
    let text_x = x + (width - text_width) / 2.0;
    let text_y = y + height / 2.0 + text_size / 3.0;

    draw_text(text, text_x, text_y, text_size, text_color);
}

pub fn is_button_clicked(x: f32, y: f32, width: f32, height: f32, mx: f32, my: f32) -> bool {
    mx >= x && mx <= x + width && my >= y && my <= y + height
}

pub fn draw_course_complete(grid_width: f32, grid_height: f32, offset_x: f32, offset_y: f32) {
    // Draw semi-transparent overlay
    draw_rectangle(
        offset_x,
        offset_y,
        grid_width,
        grid_height,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );

    // Draw "Course complete!" text in center
    let text = "Course complete!";
    let text_size = 48.0;
    let text_dims = measure_text(text, None, text_size as u16, 1.0);
    let text_x = offset_x + (grid_width - text_dims.width) / 2.0;
    let text_y = offset_y + grid_height / 2.0;

    // Draw text shadow
    draw_text(text, text_x + 2.0, text_y + 2.0, text_size, Color::new(0.0, 0.0, 0.0, 0.8));

    // Draw text
    draw_text(text, text_x, text_y, text_size, Color::new(0.0, 1.0, 0.0, 1.0));
}

// Multiplayer rendering functions
pub const OPPONENT_BALL_COLOR: Color = Color::new(1.0, 0.5, 0.0, 1.0); // Orange

pub fn draw_opponent_ball(pos: crate::golf_course::Position, cell_size: f32, offset: (f32, f32)) {
    let screen_x = offset.0 + pos.x as f32 * cell_size + cell_size / 2.0;
    let screen_y = offset.1 + pos.y as f32 * cell_size + cell_size / 2.0;

    // Draw shadow
    draw_circle(screen_x + 1.0, screen_y + 1.0, cell_size / 3.0, Color::new(0.0, 0.0, 0.0, 0.3));

    // Draw opponent ball (orange)
    draw_circle(screen_x, screen_y, cell_size / 3.0, OPPONENT_BALL_COLOR);

    // Draw outline to distinguish from player ball
    draw_circle_lines(screen_x, screen_y, cell_size / 3.0, 2.0, WHITE);
}

pub fn draw_opponent_scorecard(
    opponent: &crate::golf_multiplayer::OpponentState,
    course: &crate::golf_course::Course,
    start_y: f32,
) {
    draw_text("Opponent:", 10.0, start_y, 18.0, OPPONENT_BALL_COLOR);

    let cell_width = 25.0;
    let start_x = 10.0;

    // Draw all 18 holes (same layout as player scorecard)
    for i in 0..18 {
        let x = start_x + i as f32 * cell_width;

        // Hole number
        draw_text(&format!("{}", i + 1), x, start_y + 20.0, 14.0, WHITE);

        // Score with par indicator
        let score_text = if opponent.strokes[i] > 0 {
            let par = course.holes[i].par;
            let strokes = opponent.strokes[i];
            format!("{}/{}", strokes, par)
        } else {
            "-".to_string()
        };

        // Color based on score relative to par
        let score_color = if i == opponent.hole_idx {
            OPPONENT_BALL_COLOR // Orange for current hole
        } else if opponent.strokes[i] > 0 {
            let par = course.holes[i].par;
            let strokes = opponent.strokes[i];
            if strokes < par {
                Color::new(0.0, 1.0, 0.0, 1.0) // Green for under par
            } else if strokes > par {
                Color::new(1.0, 0.0, 0.0, 1.0) // Red for over par
            } else {
                WHITE // White for par
            }
        } else {
            WHITE
        };
        draw_text(&score_text, x, start_y + 35.0, 12.0, score_color);
    }

    // Total score
    let total_score = opponent.total_score();
    let total_par: i32 = course.holes.iter().map(|h| h.par).sum();
    let score_diff = total_score - total_par;
    let total_text = if score_diff == 0 {
        format!("Total: {} (E)", total_score)
    } else if score_diff > 0 {
        format!("Total: {} (+{})", total_score, score_diff)
    } else {
        format!("Total: {} ({})", total_score, score_diff)
    };

    let total_x = start_x + 18.0 * cell_width + 10.0;
    draw_text(&total_text, total_x, start_y + 27.0, 16.0, OPPONENT_BALL_COLOR);
}
