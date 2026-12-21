mod app;
mod assets;
mod gameplay;
mod input;
mod loader;
mod maps;
mod objects;
mod physics;
mod rendering;
mod tracking;

fn main() {
    app::build().run();
}
