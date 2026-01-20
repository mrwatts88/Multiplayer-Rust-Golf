use macroquad::prelude::*;
use sandbox::golf_course::Position;
use sandbox::golf_game::{GameSession, GameState};
use sandbox::golf_rendering;

const CELL_SIZE: f32 = 18.0;
const GRID_OFFSET_X: f32 = 10.0;
const GRID_OFFSET_Y: f32 = 40.0;
const GRID_WIDTH: f32 = 20.0 * CELL_SIZE;  // 20 cells wide
const GRID_HEIGHT: f32 = 30.0 * CELL_SIZE; // 30 cells tall

fn window_conf() -> Conf {
    Conf {
        window_title: "Paper Apps Golf".to_owned(),
        window_width: 600,
        window_height: 750,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = GameSession::new_game();

    loop {
        // Rendering (do this first to generate buttons)
        clear_background(Color::new(0.15, 0.15, 0.15, 1.0));

        // Draw the grid
        golf_rendering::draw_grid(game.current_hole(), CELL_SIZE, GRID_OFFSET_X, GRID_OFFSET_Y);

        // Draw shot history
        golf_rendering::draw_shot_history(
            &game.shot_history,
            CELL_SIZE,
            (GRID_OFFSET_X, GRID_OFFSET_Y),
        );

        // Draw valid destinations if showing
        if game.state == GameState::ShowingDestinations {
            golf_rendering::draw_valid_destinations(
                &game.valid_destinations,
                CELL_SIZE,
                (GRID_OFFSET_X, GRID_OFFSET_Y),
            );
        }

        // Draw the ball
        golf_rendering::draw_ball(
            game.ball_position,
            CELL_SIZE,
            (GRID_OFFSET_X, GRID_OFFSET_Y),
        );

        // Draw "Course complete!" overlay if all 18 holes are finished
        if game.holes_completed() == 18 {
            golf_rendering::draw_course_complete(GRID_WIDTH, GRID_HEIGHT, GRID_OFFSET_X, GRID_OFFSET_Y);
        }

        // Draw UI elements and get buttons for this frame
        let buttons = golf_rendering::draw_ui(&game, CELL_SIZE, GRID_OFFSET_Y, GRID_HEIGHT);

        // Input handling (after rendering so we have current buttons)

        // Keyboard input
        if is_key_pressed(KeyCode::R) {
            if game.state == GameState::HoleComplete {
                // On completed hole, go to next hole
                game.next_hole();
            } else if game.state == GameState::WaitingForRoll || game.state == GameState::ShowingDestinations {
                // Otherwise, roll the dice
                game.roll_dice();
            }
        }

        // Mouse input
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();

            // Check button clicks using buttons from current frame
            for button in &buttons {
                if button.is_clicked(mx, my) {
                    match button.text.as_str() {
                        text if text.starts_with("Roll") => {
                            if game.state == GameState::WaitingForRoll || game.state == GameState::ShowingDestinations {
                                game.roll_dice();
                            }
                        }
                        "Putt" => {
                            if game.state == GameState::WaitingForRoll || game.state == GameState::ShowingDestinations {
                                game.start_putt();
                            }
                        }
                        "Prev" => game.prev_hole(),
                        "Next" => game.next_hole(),
                        "Reset" => game.reset_game(),
                        _ => {}
                    }
                    break; // Only process one button click per frame
                }
            }

            // Check if clicked on a valid destination (when showing destinations)
            if game.state == GameState::ShowingDestinations {
                if let Some(pos) = clicked_destination(mx, my, &game) {
                    game.select_destination(pos);
                }
            }
        }

        next_frame().await
    }
}

fn clicked_destination(mx: f32, my: f32, game: &GameSession) -> Option<Position> {
    // Convert mouse position to grid coordinates
    let grid_x = ((mx - GRID_OFFSET_X) / CELL_SIZE).floor() as i32;
    let grid_y = ((my - GRID_OFFSET_Y) / CELL_SIZE).floor() as i32;

    let pos = Position::new(grid_x, grid_y);

    // Check if this position is in valid destinations
    if game.valid_destinations.contains(&pos) {
        Some(pos)
    } else {
        None
    }
}
