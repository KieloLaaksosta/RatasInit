mod app;
mod assets;
mod gameplay;
mod input;
mod loader;
mod localization;
mod maps;
mod menu;
mod objects;
mod physics;
mod postprocess;
mod rendering;
mod save;
mod states;
mod text_renderer;
mod tracking;

fn main() {
    app::build().run();
}
