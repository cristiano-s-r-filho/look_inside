//! Screen for loading data, providing a file browser interface.

use crate::AppScreen;
use crossterm::event::KeyCode;
use ratatui::{
    prelude::Frame, // Add Frame explicitly
    widgets::{Block, Borders, List, ListItem},
    style::{Modifier, Style, Color},
    text::Span,
};
use crate::ui::components::file_browser::FileBrowser;



/// Renders the load data screen, displaying the file browser.
///
/// # Arguments
///
/// * `f` - A mutable reference to the `Frame` to draw on.
/// * `file_browser` - A mutable reference to the `FileBrowser` component.
pub fn render_load_data_screen(f: &mut Frame, file_browser: &mut FileBrowser) {
    let title = format!("Current Directory: {}", file_browser.current_path.display());
    let block = Block::default().borders(Borders::ALL).title(title);

    let items: Vec<ListItem> = file_browser
        .entries
        .iter()
        .map(|path| {
            let file_name = path
                .file_name()
                .map_or("".into(), |name| name.to_string_lossy());
            if path.is_dir() {
                ListItem::new(Span::raw(format!("📁 {}", file_name))).style(Style::default().fg(Color::Blue))
            } else {
                ListItem::new(Span::raw(format!("📄 {}", file_name)))
            }
        })
        .collect();

    let list_widget = List::new(items)
        .block(block)
        .highlight_style(Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow))
        .highlight_symbol(">> ");

    f.render_stateful_widget(list_widget, f.size(), &mut file_browser.state);
}

/// Handles user input for the load data screen.
///
/// This function processes key events to navigate the file browser,
/// select files, or return to the start menu.
///
/// # Arguments
///
/// * `key` - The `KeyCode` of the pressed key.
/// * `file_browser` - A mutable reference to the `FileBrowser` component.
///
/// # Returns
///
/// `Some((AppScreen, Option<String>))` if a screen transition is needed (e.g.,
/// `AppScreen::Loading` with a selected file path, or `AppScreen::StartMenu`),
/// `None` otherwise (if input was handled internally by the file browser).
pub fn handle_input(key: KeyCode, file_browser: &mut FileBrowser) -> Option<(AppScreen, Option<String>)> {
    match key {
        KeyCode::Enter => {
            if let Some(path) = file_browser.select_entry() {
                if path.is_file() {
                    Some((AppScreen::Loading, Some(path.to_string_lossy().into_owned())))
                } else {
                    None
                }
            } else {
                None
            }
        }
        KeyCode::Esc => Some((AppScreen::StartMenu, None)),
        _ => {
            file_browser.handle_key(key);
            None
        }
    }
}
