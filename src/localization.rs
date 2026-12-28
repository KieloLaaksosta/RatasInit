use std::{collections::HashMap, fs, path::Path};

use bevy::prelude::*;

pub const DEFAULT_LANGUAGE: &str = "finnish";

#[derive(Resource, Debug, Default)]
pub struct Localisation {
    scopes: HashMap<String, HashMap<String, String>>,
}

impl Localisation {
    pub fn load(language: &str) -> Self {
        let mut localisation = Self {
            scopes: HashMap::new(),
        };
        let directory = Path::new("assets").join(language);
        let Ok(entries) = fs::read_dir(&directory) else {
            warn!(
                "Could not read localisation directory: {}",
                directory.display()
            );
            return localisation;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("csv") {
                continue;
            }
            let Some(scope) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            match fs::read_to_string(&path) {
                Ok(contents) => {
                    localisation
                        .scopes
                        .insert(scope.to_owned(), parse_csv(&contents));
                }
                Err(error) => warn!("Could not read {}: {error}", path.display()),
            }
        }
        localisation
    }

    pub fn get(&self, scope: &str, key: &str) -> String {
        self.scopes
            .get(scope)
            .and_then(|entries| entries.get(key))
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }
}

pub struct LocalisationPlugin;

impl Plugin for LocalisationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Localisation::load(DEFAULT_LANGUAGE));
    }
}

fn parse_csv(contents: &str) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    for (line_number, line) in contents.lines().enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(';') else {
            warn!(
                "Invalid localisation CSV row {}: missing ';'",
                line_number + 1
            );
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            warn!(
                "Invalid localisation CSV row {}: empty key",
                line_number + 1
            );
            continue;
        }
        entries.insert(key.to_owned(), value.replace("\\n", "\n"));
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::parse_csv;

    #[test]
    fn parses_semicolon_values_and_newline_escapes() {
        let entries = parse_csv("hello;first\\nsecond\nwith;semicolon\n");
        assert_eq!(entries["hello"], "first\nsecond");
        assert_eq!(entries["with"], "semicolon");
    }
}
