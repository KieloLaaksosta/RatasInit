mod app;
mod assets;
mod gameplay;
mod input;
mod loader;
mod maps;
mod objects;
mod physics;
mod postprocess;
mod rendering;
mod states;
mod tracking;
mod menu;
mod text_renderer;

fn main() {
    app::build().run();
}
