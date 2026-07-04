mod app;
mod audio;
mod collision;
mod entities;
mod input;
mod level;
mod math;
mod physics;
mod render;
mod state;

fn main() {
    macroquad::Window::new("Super Mario MVP", async { app::run().await });
}
