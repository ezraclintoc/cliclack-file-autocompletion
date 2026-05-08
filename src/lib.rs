#![doc = include_str!("../README.md")]

use cliclack::{Input, Suggest};
use path_clean::PathClean;
use std::fs;
use std::path::PathBuf;

/// Controls which filesystem entries are shown and accepted.
pub struct FileSettings {
    /// Show entries whose names begin with `.`. Defaults to `false`.
    pub show_hidden: bool,
    /// Allow the user to submit a directory as the final value. Defaults to `true`.
    pub allow_folders: bool,
    /// Allow the user to submit a file as the final value. Defaults to `true`.
    pub allow_files: bool,
    /// Restrict suggestions to files with these extensions. `None` means all extensions.
    pub extensions: Option<Vec<String>>,
}

impl Default for FileSettings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            allow_folders: true,
            allow_files: true,
            extensions: None,
        }
    }
}

/// A [`cliclack::Suggest`] implementation that reads the filesystem.
///
/// Pass to [`cliclack::Input::autocomplete`] directly, or use the
/// [`FileAutocompleteExt`] convenience methods.
pub struct FileSuggest {
    root: PathBuf,
    settings: FileSettings,
}

impl FileSuggest {
    /// Create a new `FileSuggest` rooted at `root`.
    ///
    /// Relative paths typed by the user are resolved against `root`.
    /// Absolute paths bypass `root` entirely.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            settings: FileSettings::default(),
        }
    }

    /// Replace the default [`FileSettings`].
    pub fn with_settings(mut self, settings: FileSettings) -> Self {
        self.settings = settings;
        self
    }
}

impl Suggest for FileSuggest {
    type Result = String;

    fn suggest(&self, input: &str) -> Vec<String> {
        let path = if input.is_empty() {
            self.root.clone()
        } else {
            let expanded = shellexpand::tilde(input).to_string();
            let raw = PathBuf::from(&expanded);
            if raw.is_absolute() {
                raw.clean()
            } else {
                self.root.join(raw).clean()
            }
        };

        let (search_dir, fragment) = if path.is_dir() {
            (path, String::new())
        } else {
            let parent = path
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| self.root.clone());
            let fragment = path
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("")
                .to_lowercase();
            (parent, fragment)
        };

        let entries = match fs::read_dir(&search_dir) {
            Ok(e) => e,
            Err(_) => return vec![],
        };

        entries
            .filter_map(|e| e.ok())
            .filter(|entry| {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();

                if !self.settings.show_hidden && name_str.starts_with('.') {
                    return false;
                }

                let Ok(file_type) = entry.file_type() else {
                    return false;
                };

                if file_type.is_file() && !self.settings.allow_files {
                    return false;
                }

                if file_type.is_dir() && fragment.is_empty() {
                    return false;
                }

                if file_type.is_file() {
                    if let Some(exts) = &self.settings.extensions {
                        let entry_path = entry.path();
                        let ext = entry_path
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("");
                        if !exts.iter().any(|e| e == ext) {
                            return false;
                        }
                    }
                }

                if !fragment.is_empty() {
                    return name_str.to_lowercase().starts_with(&fragment);
                }

                true
            })
            .filter_map(|entry| entry.path().to_str().map(|s| s.to_string()))
            .collect()
    }
}

fn make_validator(
    allow_folders: bool,
    allow_files: bool,
) -> impl Fn(&String) -> Result<(), &'static str> {
    move |input: &String| {
        let path = PathBuf::from(shellexpand::tilde(input).as_ref()).clean();
        if !allow_folders && path.is_dir() {
            return Err("Cannot select a folder");
        }
        if !allow_files && path.is_file() {
            return Err("Cannot select a file");
        }
        Ok(())
    }
}

/// Extension methods on [`cliclack::Input`] for file path autocompletion.
pub trait FileAutocompleteExt {
    /// Attach file autocompletion with default [`FileSettings`].
    fn file_autocomplete(self) -> Self;
    /// Attach file autocompletion with custom [`FileSettings`].
    ///
    /// `allow_folders` and `allow_files` are enforced at submission via validation.
    fn file_autocomplete_with(self, settings: FileSettings) -> Self;
}

impl FileAutocompleteExt for Input {
    fn file_autocomplete(self) -> Self {
        let defaults = FileSettings::default();
        self.autocomplete(FileSuggest::new("."))
            .validate(make_validator(defaults.allow_folders, defaults.allow_files))
    }

    fn file_autocomplete_with(self, settings: FileSettings) -> Self {
        let allow_folders = settings.allow_folders;
        let allow_files = settings.allow_files;
        self.autocomplete(FileSuggest::new(".").with_settings(settings))
            .validate(make_validator(allow_folders, allow_files))
    }
}
