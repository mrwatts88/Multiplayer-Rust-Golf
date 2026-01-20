use crate::golf_course::Position;
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum NetworkMessage {
    // Connection handshake
    Hello { player_id: u8, version: u8 },
    HelloAck { player_id: u8 },

    // Game state synchronization
    StateUpdate {
        hole_idx: usize,
        ball_position: Position,
        strokes: i32,
        game_state: GameStateSnapshot,
    },

    // Action notifications (for real-time feedback)
    DiceRolled { hole_idx: usize, roll: i32 },
    DestinationSelected { hole_idx: usize, position: Position },
    HoleCompleted { hole_idx: usize, strokes: i32 },
    HoleChanged { new_hole_idx: usize },

    // Connection management
    Ping,
    Pong,
    Disconnect,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum GameStateSnapshot {
    WaitingForRoll,
    ShowingDestinations,
    HoleComplete,
}

#[derive(Debug, Clone)]
pub enum ConnectionStatus {
    Connecting,
    Connected { opponent_id: u8 },
    Disconnected,
    Error(String),
}

/// Send a message over TCP stream as JSON line
fn send_message(stream: &mut TcpStream, msg: NetworkMessage) -> io::Result<()> {
    let json = serde_json::to_string(&msg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let line = format!("{}\n", json);
    stream.write_all(line.as_bytes())?;
    stream.flush()?;
    Ok(())
}

/// Read messages from TCP stream (non-blocking)
/// Returns all complete messages found in the buffer
fn read_messages(
    stream: &mut TcpStream,
    buffer: &mut String,
) -> io::Result<Vec<NetworkMessage>> {
    let mut temp_buf = [0u8; 4096];
    let mut messages = Vec::new();

    // Read all available data (non-blocking)
    loop {
        match stream.read(&mut temp_buf) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    "Connection closed",
                ))
            }
            Ok(n) => {
                buffer.push_str(&String::from_utf8_lossy(&temp_buf[..n]));

                // Process complete lines (messages)
                while let Some(newline_pos) = buffer.find('\n') {
                    let line = buffer.drain(..=newline_pos).collect::<String>();
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        match serde_json::from_str::<NetworkMessage>(trimmed) {
                            Ok(msg) => messages.push(msg),
                            Err(e) => {
                                eprintln!("Failed to deserialize message: {} ({})", trimmed, e);
                            }
                        }
                    }
                }
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                break; // No more data available right now
            }
            Err(e) => return Err(e),
        }
    }

    Ok(messages)
}

/// Network thread for Player 1 (server)
pub fn network_thread_server(
    outbound_rx: mpsc::Receiver<NetworkMessage>,
    inbound_tx: mpsc::Sender<NetworkMessage>,
    status_tx: mpsc::Sender<ConnectionStatus>,
) {
    // Bind to port 8001
    let listener = match TcpListener::bind("127.0.0.1:8001") {
        Ok(l) => l,
        Err(e) => {
            status_tx
                .send(ConnectionStatus::Error(format!("Failed to bind: {}", e)))
                .ok();
            return;
        }
    };

    status_tx.send(ConnectionStatus::Connecting).ok();
    println!("[Server] Listening on port 8001...");

    // Accept connection (blocking)
    let (mut stream, addr) = match listener.accept() {
        Ok(s) => s,
        Err(e) => {
            status_tx
                .send(ConnectionStatus::Error(format!("Failed to accept: {}", e)))
                .ok();
            return;
        }
    };

    println!("[Server] Client connected from {}", addr);
    stream.set_nonblocking(true).ok();

    // Handshake
    if let Err(e) = send_message(
        &mut stream,
        NetworkMessage::Hello {
            player_id: 1,
            version: 1,
        },
    ) {
        eprintln!("[Server] Failed to send hello: {}", e);
        status_tx.send(ConnectionStatus::Disconnected).ok();
        return;
    }

    let mut read_buffer = String::new();
    let mut last_ping = Instant::now();
    let mut last_pong = Instant::now();
    let mut connected = false;

    loop {
        // Send outbound messages (non-blocking try_recv)
        while let Ok(msg) = outbound_rx.try_recv() {
            if let Err(e) = send_message(&mut stream, msg) {
                eprintln!("[Server] Failed to send message: {}", e);
                status_tx.send(ConnectionStatus::Disconnected).ok();
                return;
            }
        }

        // Read inbound messages (non-blocking)
        match read_messages(&mut stream, &mut read_buffer) {
            Ok(messages) => {
                for msg in messages {
                    match msg {
                        NetworkMessage::Hello { player_id: 2, .. } => {
                            println!("[Server] Received hello from player 2");
                            send_message(&mut stream, NetworkMessage::HelloAck { player_id: 1 })
                                .ok();
                            status_tx
                                .send(ConnectionStatus::Connected { opponent_id: 2 })
                                .ok();
                            connected = true;
                            last_pong = Instant::now();
                        }
                        NetworkMessage::Ping => {
                            send_message(&mut stream, NetworkMessage::Pong).ok();
                        }
                        NetworkMessage::Pong => {
                            last_pong = Instant::now();
                        }
                        NetworkMessage::Disconnect => {
                            println!("[Server] Client disconnected");
                            status_tx.send(ConnectionStatus::Disconnected).ok();
                            return;
                        }
                        _ => {
                            // Forward to game thread
                            inbound_tx.send(msg).ok();
                        }
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                // No data available, continue
            }
            Err(e) => {
                eprintln!("[Server] Connection error: {}", e);
                status_tx.send(ConnectionStatus::Disconnected).ok();
                return;
            }
        }

        // Send periodic ping
        if connected && last_ping.elapsed() > Duration::from_secs(5) {
            send_message(&mut stream, NetworkMessage::Ping).ok();
            last_ping = Instant::now();
        }

        // Check for ping timeout
        if connected && last_pong.elapsed() > Duration::from_secs(15) {
            eprintln!("[Server] Ping timeout");
            status_tx.send(ConnectionStatus::Disconnected).ok();
            return;
        }

        thread::sleep(Duration::from_millis(10)); // 100Hz polling
    }
}

/// Network thread for Player 2 (client)
pub fn network_thread_client(
    outbound_rx: mpsc::Receiver<NetworkMessage>,
    inbound_tx: mpsc::Sender<NetworkMessage>,
    status_tx: mpsc::Sender<ConnectionStatus>,
) {
    status_tx.send(ConnectionStatus::Connecting).ok();
    println!("[Client] Connecting to server...");

    // Connect to server
    let mut stream = match TcpStream::connect("127.0.0.1:8001") {
        Ok(s) => s,
        Err(e) => {
            status_tx
                .send(ConnectionStatus::Error(format!("Failed to connect: {}", e)))
                .ok();
            return;
        }
    };

    println!("[Client] Connected to server");
    stream.set_nonblocking(true).ok();

    // Handshake
    if let Err(e) = send_message(
        &mut stream,
        NetworkMessage::Hello {
            player_id: 2,
            version: 1,
        },
    ) {
        eprintln!("[Client] Failed to send hello: {}", e);
        status_tx.send(ConnectionStatus::Disconnected).ok();
        return;
    }

    let mut read_buffer = String::new();
    let mut last_ping = Instant::now();
    let mut last_pong = Instant::now();
    let mut connected = false;

    loop {
        // Send outbound messages (non-blocking try_recv)
        while let Ok(msg) = outbound_rx.try_recv() {
            if let Err(e) = send_message(&mut stream, msg) {
                eprintln!("[Client] Failed to send message: {}", e);
                status_tx.send(ConnectionStatus::Disconnected).ok();
                return;
            }
        }

        // Read inbound messages (non-blocking)
        match read_messages(&mut stream, &mut read_buffer) {
            Ok(messages) => {
                for msg in messages {
                    match msg {
                        NetworkMessage::Hello { player_id: 1, .. } => {
                            println!("[Client] Received hello from player 1");
                            send_message(&mut stream, NetworkMessage::HelloAck { player_id: 2 })
                                .ok();
                            last_pong = Instant::now();
                        }
                        NetworkMessage::HelloAck { player_id: 1 } => {
                            println!("[Client] Connected to player 1");
                            status_tx
                                .send(ConnectionStatus::Connected { opponent_id: 1 })
                                .ok();
                            connected = true;
                        }
                        NetworkMessage::Ping => {
                            send_message(&mut stream, NetworkMessage::Pong).ok();
                        }
                        NetworkMessage::Pong => {
                            last_pong = Instant::now();
                        }
                        NetworkMessage::Disconnect => {
                            println!("[Client] Server disconnected");
                            status_tx.send(ConnectionStatus::Disconnected).ok();
                            return;
                        }
                        _ => {
                            // Forward to game thread
                            inbound_tx.send(msg).ok();
                        }
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                // No data available, continue
            }
            Err(e) => {
                eprintln!("[Client] Connection error: {}", e);
                status_tx.send(ConnectionStatus::Disconnected).ok();
                return;
            }
        }

        // Send periodic ping
        if connected && last_ping.elapsed() > Duration::from_secs(5) {
            send_message(&mut stream, NetworkMessage::Ping).ok();
            last_ping = Instant::now();
        }

        // Check for ping timeout
        if connected && last_pong.elapsed() > Duration::from_secs(15) {
            eprintln!("[Client] Ping timeout");
            status_tx.send(ConnectionStatus::Disconnected).ok();
            return;
        }

        thread::sleep(Duration::from_millis(10)); // 100Hz polling
    }
}
