use std::fs;
use std::path::{Path, PathBuf};

fn themes_dir() -> PathBuf {
    let local = PathBuf::from("themes");
    if local.is_dir() {
        return local;
    }
    PathBuf::from("../themes")
}

fn is_valid_theme_name(name: &str) -> bool {
    !name.is_empty()
        && name.ends_with(".css")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
}

pub fn list_themes() -> Result<Vec<String>, String> {
    list_themes_in(&themes_dir())
}

pub fn list_themes_in(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut items = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("Failed to read themes dir: {e}"))? {
        let entry = entry.map_err(|e| format!("Failed to read theme entry: {e}"))?;
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.ends_with(".css") {
                    items.push(name.to_string());
                }
            }
        }
    }
    items.sort();
    Ok(items)
}

pub fn read_theme(name: &str) -> Result<String, String> {
    read_theme_in(&themes_dir(), name)
}

pub fn read_theme_in(dir: &Path, name: &str) -> Result<String, String> {
    if !is_valid_theme_name(name) {
        return Err(format!("Invalid theme name: {name}"));
    }

    let path = dir.join(name);
    fs::read_to_string(&path).map_err(|e| format!("Failed to read theme '{name}': {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        assert!(!is_valid_theme_name("../secret.css"));
        assert!(!is_valid_theme_name("sub/theme.css"));
        assert!(!is_valid_theme_name("theme.txt"));
        assert!(!is_valid_theme_name(""));
        assert!(is_valid_theme_name("graphite-glass.css"));
    }
}
