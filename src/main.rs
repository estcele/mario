fn main() {
    macroquad::Window::new("Super Mario MVP", async { mario::app::run().await });
}