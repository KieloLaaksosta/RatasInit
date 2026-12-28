use std::path::{Path, PathBuf};

pub const ESINEET_PATH: &[&str] = &["sprite_sheets", "Esineet.png"];
pub const PLAYER_PATH: &[&str] = &["sprite_sheets", "player-ship.png"];
pub const FONT_PATH: &[&str] = &["sprite_sheets", "font.png"];

pub fn asset_path<I, P>(parts: I) -> PathBuf
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let mut path = PathBuf::new();
    path.extend(parts);
    path
}
