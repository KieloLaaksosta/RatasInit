mod app;
mod assets;
mod rendering;
mod physics;
mod input;
mod objects;
mod prediction;
mod maps;

fn main() {
    app::build().run();
}