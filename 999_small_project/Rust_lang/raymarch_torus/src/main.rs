mod app;

const W: f64 = 960.0;
const H: f64 = 640.0;
const TOP_STRIP: f32 = 48.0;
const BOT_STRIP: f32 = 52.0;

const SHADER: &str = include_str!("../assets/raymarch_torus.metal");

fn main() {
    let app = app::gui::App::new("075 - Raymarch Torus", W, H);
    let pipeline = app::gui::make_pipeline(app.device(), SHADER);
    app.run(move |f| {
        f.set_clear(app::gui::Color::BLACK);

        let y0 = TOP_STRIP;
        let y1 = f.height - BOT_STRIP;
        let black = app::gui::Color::BLACK;
        let verts = [
            app::gui::Vertex::new(0.0, y0, black),
            app::gui::Vertex::new(f.width, y0, black),
            app::gui::Vertex::new(0.0, y1, black),
            app::gui::Vertex::new(f.width, y0, black),
            app::gui::Vertex::new(f.width, y1, black),
            app::gui::Vertex::new(0.0, y1, black),
        ];
        f.draw_custom(&pipeline, &[TOP_STRIP, BOT_STRIP], &verts);

        f.text(
            16.0,
            14.0,
            3.0,
            "RAYMARCHER - ROTATING TORUS",
            app::gui::Color::WHITE,
        );
        f.text(
            f.width - 16.0 - f.text_width(2.5, "CAMERA STATIC"),
            18.0,
            2.5,
            "CAMERA STATIC",
            app::gui::Color::CYAN,
        );
        f.text(
            16.0,
            f.height - 38.0,
            2.0,
            "SDF POINT SPUN AROUND Y - LAMBERT + FIXED-STEP SHADOW - ESC QUITS",
            app::gui::Color::GRAY,
        );
    });
}
