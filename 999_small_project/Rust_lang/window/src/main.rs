//! Entry point: build the `App`, print the GPU name, run the render loop.

// AppKit wrapper methods keep their Objective-C selector names
// (`setReleasedWhenClosed`, …) on purpose.
#![allow(non_snake_case)]

mod app;

use app::{App, frame::render_frame};

fn main() {
    let app = App::new("00 - Window", 800.0, 600.0);
    println!("Metal device: {}", unsafe {
        app.device().name().to_string()
    });
    app.run(render_frame);
}
