use clap::Parser;
use macroquad::prelude::*;
use sandbox::golf_course::Position;
use sandbox::golf_game::{GameSession, GameState};
use sandbox::golf_multiplayer::OpponentState;
use sandbox::golf_network::{
    network_thread_client, network_thread_server, ConnectionStatus, GameStateSnapshot,
    NetworkMessage,
};
use sandbox::golf_rendering;
use std::sync::mpsc;
use std::thread;

const CELL_SIZE: f32 = 18.0;
const GRID_OFFSET_X: f32 = 10.0;
const GRID_OFFSET_Y: f32 = 40.0;
const GRID_WIDTH: f32 = 20.0 * CELL_SIZE; // 20 cells wide
const GRID_HEIGHT: f32 = 30.0 * CELL_SIZE; // 30 cells tall

#[derive(Parser, Debug)]
#[command(name = "Paper Apps Golf - Multiplayer")]
#[command(about = "2-player networked golf game", long_about = None)]
struct Args {
    /// Player number (1 or 2)
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
    player: u8,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Paper Apps Golf - Multiplayer".to_owned(),
        window_width: 600,
        window_height: 850, // Taller for opponent scorecard
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args = Args::parse();
    let player_id = args.player;

    println!("Starting as Player {}", player_id);

    // Set up network channels
    let (outbound_tx, outbound_rx) = mpsc::channel();
    let (inbound_tx, inbound_rx) = mpsc::channel();
    let (status_tx, status_rx) = mpsc::channel();

    // Spawn network thread
    let _network_handle = thread::spawn(move || {
        if player_id == 1 {
            network_thread_server(outbound_rx, inbound_tx, status_tx)
        } else {
            network_thread_client(outbound_rx, inbound_tx, status_tx)
        }
    });

    // Initialize game state
    let mut game = GameSession::new_game();
    let mut opponent_state = OpponentState::new();
    let mut connection_status = ConnectionStatus::Connecting;

    loop {
        // Process incoming network messages (non-blocking)
        while let Ok(msg) = inbound_rx.try_recv() {
            match msg {
                NetworkMessage::StateUpdate {
                    hole_idx,
                    ball_position,
                    strokes,
                    ..
                } => {
                    opponent_state.update(hole_idx, ball_position, strokes);
                }
                NetworkMessage::DiceRolled { roll, .. } => {
                    opponent_state.update_roll(roll);
                }
                NetworkMessage::HoleCompleted { hole_idx, strokes } => {
                    if hole_idx < 18 {
                        opponent_state.strokes[hole_idx] = strokes;
                    }
                }
                NetworkMessage::HoleChanged { new_hole_idx } => {
                    opponent_state.hole_idx = new_hole_idx;
                }
                _ => {}
            }
        }

        // Check connection status updates
        if let Ok(status) = status_rx.try_recv() {
            connection_status = status;
        }

        // Rendering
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

        // Draw opponent ball (if on same hole)
        if opponent_state.hole_idx == game.current_hole_idx {
            golf_rendering::draw_opponent_ball(
                opponent_state.ball_position,
                CELL_SIZE,
                (GRID_OFFSET_X, GRID_OFFSET_Y),
            );
        }

        // Draw local player ball
        golf_rendering::draw_ball(
            game.ball_position,
            CELL_SIZE,
            (GRID_OFFSET_X, GRID_OFFSET_Y),
        );

        // Draw "Course complete!" overlay if all 18 holes are finished
        if game.holes_completed() == 18 {
            golf_rendering::draw_course_complete(
                GRID_WIDTH,
                GRID_HEIGHT,
                GRID_OFFSET_X,
                GRID_OFFSET_Y,
            );
        }

        // Draw UI elements
        let buttons = golf_rendering::draw_ui(&game, CELL_SIZE, GRID_OFFSET_Y, GRID_HEIGHT);

        // Draw opponent scorecard below player scorecard
        let scorecard_y = GRID_OFFSET_Y + GRID_HEIGHT + 165.0; // Below player scorecard
        golf_rendering::draw_opponent_scorecard(&opponent_state, &game.course, scorecard_y);

        // Draw connection status
        let status_text = match &connection_status {
            ConnectionStatus::Connecting => "Connecting...",
            ConnectionStatus::Connected { opponent_id } => {
                if *opponent_id == 1 {
                    "Connected to Player 1"
                } else {
                    "Connected to Player 2"
                }
            }
            ConnectionStatus::Disconnected => "Disconnected",
            ConnectionStatus::Error(e) => e,
        };
        let status_color = match &connection_status {
            ConnectionStatus::Connected { .. } => Color::new(0.0, 1.0, 0.0, 1.0),
            ConnectionStatus::Connecting => Color::new(1.0, 1.0, 0.0, 1.0),
            _ => Color::new(1.0, 0.0, 0.0, 1.0),
        };
        draw_text(status_text, 10.0, scorecard_y + 65.0, 16.0, status_color);

        // Input handling
        // Keyboard input
        if is_key_pressed(KeyCode::R) {
            if game.state == GameState::HoleComplete {
                // On completed hole, go to next hole
                game.next_hole();

                // Send hole change notification
                outbound_tx
                    .send(NetworkMessage::HoleChanged {
                        new_hole_idx: game.current_hole_idx,
                    })
                    .ok();
            } else if game.state == GameState::WaitingForRoll
                || game.state == GameState::ShowingDestinations
            {
                // Otherwise, roll the dice
                let roll = game.roll_dice();

                // Send network updates
                outbound_tx
                    .send(NetworkMessage::DiceRolled {
                        hole_idx: game.current_hole_idx,
                        roll,
                    })
                    .ok();

                outbound_tx
                    .send(NetworkMessage::StateUpdate {
                        hole_idx: game.current_hole_idx,
                        ball_position: game.ball_position,
                        strokes: game.current_hole_strokes,
                        game_state: GameStateSnapshot::ShowingDestinations,
                    })
                    .ok();
            }
        }

        // Mouse input
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();

            // Check button clicks
            for button in &buttons {
                if button.is_clicked(mx, my) {
                    match button.text.as_str() {
                        text if text.starts_with("Roll") => {
                            if game.state == GameState::WaitingForRoll
                                || game.state == GameState::ShowingDestinations
                            {
                                let roll = game.roll_dice();

                                // Send network updates
                                outbound_tx
                                    .send(NetworkMessage::DiceRolled {
                                        hole_idx: game.current_hole_idx,
                                        roll,
                                    })
                                    .ok();

                                outbound_tx
                                    .send(NetworkMessage::StateUpdate {
                                        hole_idx: game.current_hole_idx,
                                        ball_position: game.ball_position,
                                        strokes: game.current_hole_strokes,
                                        game_state: GameStateSnapshot::ShowingDestinations,
                                    })
                                    .ok();
                            }
                        }
                        "Putt" => {
                            if game.state == GameState::WaitingForRoll
                                || game.state == GameState::ShowingDestinations
                            {
                                game.start_putt();

                                // Send network update
                                outbound_tx
                                    .send(NetworkMessage::StateUpdate {
                                        hole_idx: game.current_hole_idx,
                                        ball_position: game.ball_position,
                                        strokes: game.current_hole_strokes,
                                        game_state: GameStateSnapshot::ShowingDestinations,
                                    })
                                    .ok();
                            }
                        }
                        "Prev" => {
                            game.prev_hole();
                            outbound_tx
                                .send(NetworkMessage::HoleChanged {
                                    new_hole_idx: game.current_hole_idx,
                                })
                                .ok();
                        }
                        "Next" => {
                            game.next_hole();
                            outbound_tx
                                .send(NetworkMessage::HoleChanged {
                                    new_hole_idx: game.current_hole_idx,
                                })
                                .ok();
                        }
                        "Reset" => {
                            game.reset_game();
                            // Send reset state
                            outbound_tx
                                .send(NetworkMessage::StateUpdate {
                                    hole_idx: 0,
                                    ball_position: game.ball_position,
                                    strokes: 0,
                                    game_state: GameStateSnapshot::WaitingForRoll,
                                })
                                .ok();
                        }
                        _ => {}
                    }
                    break;
                }
            }

            // Check if clicked on a valid destination
            if game.state == GameState::ShowingDestinations {
                if let Some(pos) = clicked_destination(mx, my, &game) {
                    game.select_destination(pos);

                    // Send network update
                    outbound_tx
                        .send(NetworkMessage::DestinationSelected {
                            hole_idx: game.current_hole_idx,
                            position: pos,
                        })
                        .ok();

                    let game_state = if game.state == GameState::HoleComplete {
                        // Hole just completed
                        outbound_tx
                            .send(NetworkMessage::HoleCompleted {
                                hole_idx: game.current_hole_idx,
                                strokes: game.current_hole_strokes,
                            })
                            .ok();
                        GameStateSnapshot::HoleComplete
                    } else {
                        GameStateSnapshot::WaitingForRoll
                    };

                    outbound_tx
                        .send(NetworkMessage::StateUpdate {
                            hole_idx: game.current_hole_idx,
                            ball_position: game.ball_position,
                            strokes: game.current_hole_strokes,
                            game_state,
                        })
                        .ok();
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
