use crate::app::{
    App, // frame::render_frame
};

use app::frame::render_frame;

pub mod app;

fn main() {
    let app = App::new("00 - Window", 800.0, 600.0);
    println!("Metal device: {}", unsafe {
        app.device().name().to_string()
    });
    app.run(render_frame);
}
