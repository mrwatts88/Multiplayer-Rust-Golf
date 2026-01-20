use std::{thread, time::Duration};

use macroquad::prelude::*;
use sandbox::Agent;

const NUM_AGENTS: i32 = 10;

fn window_conf() -> Conf {
    Conf {
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut agents: Vec<Agent> = Vec::new();

    for _i in 1..=NUM_AGENTS {
        let agent = Agent::new(screen_width() / 2.0, screen_height() / 2.0);
        agents.push(agent);
    }

    loop {
        for agent in agents.iter_mut() {
            agent.move_random();
            agent.render();
        }

        // ~50 frames/sec
        thread::sleep(Duration::from_millis(20));
        next_frame().await
    }
}
