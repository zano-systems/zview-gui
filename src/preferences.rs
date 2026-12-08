//! Persisted user preferences: currently the header's light/dark choice.
//!
//! Native stores a small JSON file in the platform's configuration directory;
//! the browser uses `localStorage`. Storage is disabled until a host entry
//! point calls [`enable`], so tests and embedded uses never touch user state.
//! Failures are ignored: a preference that cannot be read or written only
//! means the app follows the system appearance.

use crate::theme::Appearance;
use std::cell::Cell;

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
}

/// Allow reading and writing the user's stored preferences.
pub(crate) fn enable() {
    ENABLED.with(|enabled| enabled.set(true));
}

fn enabled() -> bool {
    ENABLED.with(Cell::get)
}

/// The stored light/dark choice, if any.
pub(crate) fn load_theme() -> Option<Appearance> {
    if !enabled() {
        return None;
    }
    platform::load_theme()
}

/// Store the light/dark choice.
pub(crate) fn save_theme(appearance: Appearance) {
    if enabled() {
        platform::save_theme(appearance);
    }
}

#[cfg(not(target_family = "wasm"))]
mod platform {
    use crate::theme::Appearance;
    use std::path::{Path, PathBuf};

    const DIRECTORY: &str = "zview-gui";
    const FILE: &str = "preferences.json";

    /// The per-user configuration directory for this OS, from environment
    /// values supplied by `var` (injectable for tests).
    pub(super) fn config_dir(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
        let non_empty = |name: &str| var(name).filter(|value| !value.is_empty());
        if cfg!(target_os = "windows") {
            return non_empty("APPDATA").map(PathBuf::from);
        }
        if cfg!(target_os = "macos") {
            return non_empty("HOME").map(|home| {
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
            });
        }
        non_empty("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| non_empty("HOME").map(|home| PathBuf::from(home).join(".config")))
    }

    fn preferences_file() -> Option<PathBuf> {
        config_dir(|name| std::env::var(name).ok()).map(|dir| dir.join(DIRECTORY).join(FILE))
    }

    pub(super) fn read_theme(file: &Path) -> Option<Appearance> {
        let text = std::fs::read_to_string(file).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        Appearance::parse(value.get("theme")?.as_str()?)
    }

    pub(super) fn write_theme(file: &Path, appearance: Appearance) -> std::io::Result<()> {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::json!({ "theme": appearance.as_str() }).to_string();
        // Write a sibling file first so a crash never leaves partial JSON.
        let partial = file.with_extension("json.tmp");
        std::fs::write(&partial, text + "\n")?;
        std::fs::rename(&partial, file)
    }

    pub(super) fn load_theme() -> Option<Appearance> {
        read_theme(&preferences_file()?)
    }

    pub(super) fn save_theme(appearance: Appearance) {
        if let Some(file) = preferences_file()
            && let Err(error) = write_theme(&file, appearance)
        {
            eprintln!(
                "ZView: cannot save theme preference to {}: {error}",
                file.display()
            );
        }
    }
}

#[cfg(target_family = "wasm")]
mod platform {
    use crate::theme::Appearance;

    const KEY: &str = "zview-gui.theme";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub(super) fn load_theme() -> Option<Appearance> {
        Appearance::parse(&storage()?.get_item(KEY).ok()??)
    }

    pub(super) fn save_theme(appearance: Appearance) {
        if let Some(storage) = storage() {
            // Private browsing or full storage: keep the in-memory choice.
            let _ = storage.set_item(KEY, appearance.as_str());
        }
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::platform::{config_dir, read_theme, write_theme};
    use super::*;
    use std::path::PathBuf;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn storage_is_disabled_until_a_host_enables_it() {
        // Tests never call `enable`, so the user's real preferences stay untouched.
        assert_eq!(load_theme(), None);
        save_theme(Appearance::Light);
        assert_eq!(load_theme(), None);
    }

    #[test]
    fn config_dir_follows_platform_conventions() {
        let dir = config_dir(env(&[
            ("HOME", "/home/user"),
            ("APPDATA", "C:\\Users\\user\\AppData\\Roaming"),
            ("XDG_CONFIG_HOME", "/xdg"),
        ]))
        .unwrap();
        if cfg!(target_os = "macos") {
            assert_eq!(dir, PathBuf::from("/home/user/Library/Application Support"));
        } else if cfg!(target_os = "windows") {
            assert_eq!(dir, PathBuf::from("C:\\Users\\user\\AppData\\Roaming"));
        } else {
            assert_eq!(dir, PathBuf::from("/xdg"));
            let fallback = config_dir(env(&[("HOME", "/home/user"), ("XDG_CONFIG_HOME", "")]));
            assert_eq!(fallback, Some(PathBuf::from("/home/user/.config")));
        }
        assert_eq!(config_dir(env(&[])), None);
    }

    #[test]
    fn theme_round_trips_and_rejects_bad_files() {
        let dir = std::env::temp_dir().join(format!("zview-gui-prefs-{}", uuid::Uuid::new_v4()));
        let file = dir.join("zview-gui").join("preferences.json");
        assert_eq!(read_theme(&file), None, "missing file");
        for appearance in [Appearance::Light, Appearance::Dark] {
            write_theme(&file, appearance).unwrap();
            assert_eq!(read_theme(&file), Some(appearance));
        }
        assert!(!file.with_extension("json.tmp").exists());
        for bad in ["not json", "{\"theme\": 3}", "{\"theme\": \"sepia\"}", "{}"] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(read_theme(&file), None, "{bad}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
