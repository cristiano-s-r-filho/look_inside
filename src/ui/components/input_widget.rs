//! A reusable UI component for handling text input in the TUI.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Borders, Paragraph, Widget},
};
use crossterm::event::KeyCode;

/// A customizable input field widget for text entry in the TUI.
///
/// This widget handles typing, backspace, delete, and cursor movement.
#[derive(Clone)]
pub struct InputWidget {
    /// The current string content of the input field.
    input_str: String,
    /// The current position of the cursor within the `input_str`.
    cursor_position: usize,
}

impl InputWidget {
    /// Creates a new `InputWidget` instance.
    pub fn new(_title: String) -> Self { // Removed title from new signature, kept for compatibility if needed.
        InputWidget {
            input_str: String::new(),
            cursor_position: 0,
        }
    }

        /// Returns a clone of the current input string.
    pub fn get_input(&self) -> String {
        self.input_str.clone()
    }

        /// Sets the input string to a new value and places the cursor at the end.
    ///
    /// # Arguments
    ///
    /// * `s` - The new string to set as the input.
    pub fn set_input(&mut self, s: String) {
        self.input_str = s;
        self.cursor_position = self.input_str.len();
    }

        /// Clears the input string and resets the cursor position to the beginning.
    pub fn reset(&mut self) {
        self.input_str.clear();
        self.cursor_position = 0;
    }

        /// Handles a key press event, updating the input string and cursor position accordingly.
    ///
    /// # Arguments
    ///
    /// * `key` - The `KeyCode` of the pressed key.
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => {
                self.input_str.insert(self.cursor_position, c);
                self.cursor_position += 1;
            }
            KeyCode::Backspace => {
                if self.cursor_position > 0 {
                    self.cursor_position -= 1;
                    self.input_str.remove(self.cursor_position);
                }
            }
            KeyCode::Delete => {
                if self.cursor_position < self.input_str.len() {
                    self.input_str.remove(self.cursor_position);
                }
            }
            KeyCode::Left => {
                self.cursor_position = self.cursor_position.saturating_sub(1);
            }
            KeyCode::Right => {
                self.cursor_position = (self.cursor_position + 1).min(self.input_str.len());
            }
            KeyCode::Home => {
                self.cursor_position = 0;
            }
            KeyCode::End => {
                self.cursor_position = self.input_str.len();
            }
            _ => {}
        }
    }
}

impl Widget for InputWidget {
    /// Renders the input widget onto the terminal frame.
    ///
    /// This method draws the input field's border, title, and current text content.
    ///
    /// # Arguments
    ///
    /// * `self` - The `InputWidget` instance to render.
    /// * `area` - The `Rect` representing the area to draw the widget in.
    /// * `buf` - A mutable reference to the `Buffer` to draw into.
    fn render(self, area: Rect, buf: &mut Buffer) {
        let input_block = Block::default()
            .borders(Borders::ALL);
        Paragraph::new(self.input_str.as_str())
            .block(input_block)
            .render(area, buf);
    }
}
