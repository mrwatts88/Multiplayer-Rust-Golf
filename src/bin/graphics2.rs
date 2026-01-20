use std::{thread, time::Duration};

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_height: 600,
        window_width: 900,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut dz = 0.0;
    let mut angle = 0.0;

    let vs = [
        [-0.5, 0.5, 1.0],
        [-0.5, -0.5, 1.0],
        [-0.5, 0.5, 2.0],
        [-0.5, -0.5, 2.0],
        [0.5, 0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 1.5],
        [0.5, -0.5, 1.5],
    ];

    // draw at coords where 0, 0 is center of screen.
    loop {
        draw_line(
            xcoord(-450.0),
            ycoord(0.0),
            xcoord(450.0),
            ycoord(0.0),
            1.0,
            GREEN,
        );
        draw_line(
            xcoord(0.0),
            ycoord(-300.0),
            xcoord(0.0),
            ycoord(300.0),
            1.0,
            GREEN,
        );

        // draw_line(500.0, 0.0, 500.0, 600.0, 1.0, WHITE);
        for v in &vs {
            let (rotx, roty, rotz) = rotate(v[0], v[1], v[2], angle);
            let x = xcoord(zcoordx(rotz + dz, rotx));
            let y = ycoord(zcoordy(rotz + dz, roty));

            draw_rectangle(x, y, 5.0, 5.0, RED);
        }

        // ~50 frames/sec
        thread::sleep(Duration::from_millis(20));
        // dz += 0.1;
        // if dz > 5.0 {
        //     dz = 0.0;
        // }
        // angle += 0.01;
        next_frame().await
    }
}

fn rotate(x: f32, y: f32, z: f32, angle: f32) -> (f32, f32, f32) {
    let c = f32::cos(angle);
    let s = f32::sin(angle);

    (x * c - z * s, y, x * s + z * c)
}

fn xcoord(x: f32) -> f32 {
    (x * 450.0 + 900.0 / 2.0)
}

fn ycoord(y: f32) -> f32 {
    600.0 - (y * 300.0 + 300.0)
}

fn zcoordx(z: f32, x: f32) -> f32 {
    x / z
}

fn zcoordy(z: f32, y: f32) -> f32 {
    y / z
}
