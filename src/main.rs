pub mod app;
pub mod audio;
pub mod collision;
pub mod entities;
pub mod input;
pub mod level;
pub mod math;
pub mod physics;
pub mod render;
pub mod state;

fn main() {
    macroquad::Window::new("Super Mario MVP", async { app::run().await });
}
