//! Provides a file browsing component for navigating the file system within the TUI.

use std::{
    fs,
    path::PathBuf,
};

use ratatui::{
    widgets::ListState,
};

use crossterm::event::KeyCode;

/// A TUI component for browsing the file system.
///
/// Allows navigation through directories, selection of files, and displaying directory contents.
pub struct FileBrowser {
    /// The current directory being displayed.
    pub current_path: PathBuf,
    /// A list of files and directories in the `current_path`.
    pub entries: Vec<PathBuf>,
    /// The state of the `List` widget used to render the entries.
    pub state: ListState,
    /// A message to display the status of the file browser (e.g., "Empty directory").
    status_message: String,
}

impl FileBrowser {
    /// Creates a new `FileBrowser` instance, initialized to the current working directory.
    ///
    /// It automatically lists the entries in the initial directory.
    pub fn new() -> Self {
        let mut browser = FileBrowser {
            current_path: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            entries: Vec::new(),
            state: ListState::default(),
            status_message: String::new(),
        };
        browser.list_entries();
        browser
    }

        /// Lists the contents of the `current_path`, populating `self.entries`.
    ///
    /// Directories are listed before files, and both are sorted alphabetically.
    /// A ".." entry is added if navigation upwards is possible.
    pub fn list_entries(&mut self) {
        self.entries.clear();
        self.status_message.clear();

        if let Ok(read_dir) = fs::read_dir(&self.current_path) {
            let mut dirs = Vec::new();
            let mut files = Vec::new();

            for entry in read_dir {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_dir() {
                        dirs.push(path);
                    } else {
                        files.push(path);
                    }
                }
            }

            dirs.sort();
            files.sort();

            if self.current_path.parent().is_some() {
                self.entries.push(PathBuf::from(".."));
            }

            self.entries.extend(dirs);
            self.entries.extend(files);

            if !self.entries.is_empty() {
                self.state.select(Some(0));
            } else {
                self.status_message = "Current directory is empty.".to_string();
                self.state.select(None);
            }
        } else {
            self.status_message = format!("Could not read directory: {}", self.current_path.display());
            self.state.select(None);
        }
    }

        /// Navigates the browser one level up in the directory hierarchy.
    ///
    /// # Returns
    ///
    /// `true` if navigation was successful, `false` if already at the root.
    pub fn navigate_up(&mut self) -> bool {
        if let Some(parent) = self.current_path.parent() {
            self.current_path = parent.to_path_buf();
            self.list_entries();
            true
        } else {
            false
        }
    }

        /// Handles the selection of the currently highlighted entry.
    ///
    /// If a directory is selected (including ".."), it navigates into it.
    /// If a file is selected, it returns the `PathBuf` of that file.
    ///
    /// # Returns
    ///
    /// `Some(PathBuf)` if a file was selected, `None` otherwise (for directory navigation or no selection).
    pub fn select_entry(&mut self) -> Option<PathBuf> {
        if let Some(selected) = self.state.selected() {
            if selected < self.entries.len() {
                let path = self.entries[selected].clone();
                if path.file_name().map_or(false, |name| name == "..") {
                    self.navigate_up();
                    None
                } else if path.is_dir() {
                    self.current_path = path;
                    self.list_entries();
                    None
                } else {
                    Some(path)
                }
            } else {
                None
            }
        } else {
            None
        }
    }

        /// Returns the `PathBuf` of the currently selected entry without performing any action.
    ///
    /// # Returns
    ///
    /// `Some(PathBuf)` of the selected entry, or `None` if no entry is selected.
    pub fn selected_path(&self) -> Option<PathBuf> {
        self.state.selected().and_then(|i| self.entries.get(i).cloned())
    }

        /// Handles key events for navigating and interacting with the file browser.
    ///
    /// # Arguments
    ///
    /// * `key` - The `KeyCode` representing the pressed key.
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up => {
                if let Some(selected) = self.state.selected() {
                    if selected > 0 {
                        self.state.select(Some(selected - 1));
                    } else {
                        self.state.select(Some(self.entries.len() - 1));
                    }
                }
            }
            KeyCode::Down => {
                if let Some(selected) = self.state.selected() {
                    if selected < self.entries.len() - 1 {
                        self.state.select(Some(selected + 1));
                    } else {
                        self.state.select(Some(0));
                    }
                } else if !self.entries.is_empty() {
                    self.state.select(Some(0));
                }
            }
            KeyCode::Left => {
                self.navigate_up();
            }
            KeyCode::Right => {
                self.select_entry();
            }
            _ => {}
        }
    }
}
