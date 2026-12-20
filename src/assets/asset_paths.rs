use std::path::{Path, PathBuf};

pub const ESINEET_PATH: &[&str] = &["SpriteSheets", "Esineet.png"];
pub const PLAYER_PATH: &[&str] = &["SpriteSheets", "player-ship.png"];

pub fn asset_path<I, P>(parts: I) -> PathBuf
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let mut path = PathBuf::new();
    path.extend(parts);
    path
}
