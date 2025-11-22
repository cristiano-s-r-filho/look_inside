use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

pub struct HelpScreen;

impl HelpScreen {
    pub fn new() -> Self {
        HelpScreen
    }
}

pub fn render_help_screen(f: &mut Frame, _screen: &HelpScreen) {
    let block = Block::default()
        .title("Help")
        .borders(Borders::ALL);

    let help_text = r#"
        Welcome to Look Inside!

        Global Keybindings:
        - Alt+Q: Return to the Start Menu.
        - Ctrl+S: Save Current Workspace.
        - Ctrl+O: Load Workspace.
        - ?: Toggle this Help screen.
        - Esc: Exit the application.

        Start Menu:
        - ↑↓: Navigate menu items.
        - Enter: Select a menu item (Load Data, Statistics, Exit).

        Load Data Screen:
        - ↑↓←→: Navigate through files and directories.
        - Enter: Select a file to load or enter a directory.
        - Esc: Go back to Start Menu.

        Statistics View Screen:
        - s: Generate Descriptive Statistics and Null Analysis (default histogram/bar chart).
        - u: Generate Null Analysis.
        - h: Enter column name for Histogram.
        - b: Enter column name for Bar Chart.
        - m: Enter columns for Correlation Matrix.
        - a: Enter column for Anomaly Detection.
        - c: Enter columns for Clustering.

        Filter View Screen:
        - f: Enter filter expression (e.g., 'column_name > 10').

        Input Modes (e.g., for filter, column selection, save/load paths):
        - Any character: Type input.
        - Backspace: Delete character.
        - Enter: Confirm input and apply.
        - Esc: Cancel input and return to Normal mode.

        More help will be added here as features are developed.
    "#;

    let paragraph = Paragraph::new(help_text)
        .block(block)
        .wrap(ratatui::widgets::Wrap { trim: false }); // Enable text wrapping

    f.render_widget(paragraph, f.size());
}
