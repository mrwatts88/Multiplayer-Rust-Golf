use ::rand::Rng;
use macroquad::prelude::*;

// Golf game modules
pub mod golf_course;
pub mod golf_game;
pub mod golf_rendering;
pub mod golf_network;
pub mod golf_multiplayer;

#[allow(dead_code)]
pub struct Agent {
    x: f32,
    y: f32,
    last_x_or_y: i32,
    last_pos_or_neg: i32,
    path: Vec<(f32, f32)>,
    color: Color,
    step_size: i32,
}

impl Agent {
    pub fn new(x: f32, y: f32) -> Self {
        let mut rng = ::rand::rng();
        let x_or_y = rng.random_range(0..=1);
        let pos_or_neg = rng.random_range(0..=1);

        let r: f32 = rng.random_range(0.0..=1.0);
        let g: f32 = rng.random_range(0.0..=1.0);
        let b: f32 = rng.random_range(0.0..=1.0);

        Agent {
            x,
            y,
            last_x_or_y: x_or_y,
            last_pos_or_neg: pos_or_neg,
            path: vec![(x, y)],
            color: Color { r, g, b, a: 1.0 },
            step_size: rng.random_range(5..=15),
        }
    }

    pub fn render(&self) {
        for (x, y) in &self.path {
            draw_rectangle(*x, *y, 2.0, 2.0, self.color);
        }
    }

    pub fn move_random(&mut self) {
        let mut rng = ::rand::rng();
        let mut x_or_y = rng.random_range(0..=1);
        let mut pos_or_neg = rng.random_range(0..=1);

        // disallow backtracking
        while self.last_x_or_y == x_or_y && self.last_pos_or_neg != pos_or_neg {
            x_or_y = rng.random_range(0..=1);
            pos_or_neg = rng.random_range(0..=1);
        }

        self.last_x_or_y = x_or_y;
        self.last_pos_or_neg = pos_or_neg;

        // let scale = 5;
        let movement = if pos_or_neg == 0 { 1.0 } else { -1.0 };

        for _i in 1..=rng.random_range(5..=15) {
            // for _i in 1..=self.step_size {
            if x_or_y == 0 {
                self.x += movement;
            } else {
                self.y += movement;
            }

            self.path.push((self.x, self.y));
        }
    }
}

#[cfg(target_os = "macos")]
pub fn run<T, F: FnOnce() -> T + Send + 'static>(main: F) -> T
where
    T: Send + 'static,
{
    use std::{
        ffi::c_void,
        sync::mpsc::{Sender, channel},
        thread,
    };

    use cocoa::{
        appkit::{NSApplication, NSWindow},
        base::id,
        delegate,
    };
    use objc::{
        msg_send,
        runtime::{Object, Sel},
        sel, sel_impl,
    };

    unsafe {
        let app = cocoa::appkit::NSApp();
        let (send, recv) = channel::<()>();

        extern "C" fn on_finish_launching(this: &Object, _cmd: Sel, _notification: id) {
            let send = unsafe {
                let send_pointer = *this.get_ivar::<*const c_void>("send");
                let boxed = Box::from_raw(send_pointer as *mut Sender<()>);
                *boxed
            };
            send.send(()).unwrap();
        }

        let delegate = delegate!("AppDelegate", {
            app: id = app,
            send: *const c_void = Box::into_raw(Box::new(send)) as *const c_void,
            (applicationDidFinishLaunching:) => on_finish_launching as extern fn(&Object, Sel, id)
        });
        app.setDelegate_(delegate);

        let t = thread::spawn(move || {
            // Wait for the NSApp to launch to avoid possibly calling stop_() too early
            recv.recv().unwrap();

            let res = main();

            let app = cocoa::appkit::NSApp();
            app.stop_(cocoa::base::nil);

            // Stopping the event loop requires an actual event
            let event = cocoa::appkit::NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2_(
                cocoa::base::nil,
                cocoa::appkit::NSEventType::NSApplicationDefined,
                cocoa::foundation::NSPoint { x: 0.0, y: 0.0 },
                cocoa::appkit::NSEventModifierFlags::empty(),
                0.0,
                0,
                cocoa::base::nil,
                cocoa::appkit::NSEventSubtype::NSApplicationActivatedEventType,
                0,
                0,
            );
            app.postEvent_atStart_(event, cocoa::base::YES);

            res
        });

        app.run();

        t.join().unwrap()
    }
}
