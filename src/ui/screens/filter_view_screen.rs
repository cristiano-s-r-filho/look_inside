use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};
use crate::AppState;
use crate::ui::components::data_preview::DataPreviewWidget;
use crossterm::event::KeyCode;
use crate::AppScreen;
use crate::InputMode;
use crate::analysis::filtering;
use crate::ui::components::input_widget::InputWidget; // Added

pub struct FilterScreen {
    pub filter_column_input: InputWidget,
    pub filter_condition_input: InputWidget,
    pub filtered_column: Option<String>,
    pub current_page: usize,
    pub page_size: usize,
    pub input_mode: InputMode,
}

impl FilterScreen {
    pub fn new(settings: &crate::utils::config::Settings) -> Self {
        Self {
            filter_column_input: InputWidget::new("Column Name".to_string()),
            filter_condition_input: InputWidget::new("Condition (e.g., >10 or ==\"text\")".to_string()),
            filtered_column: None,
            current_page: 0,
            page_size: settings.ui.page_size,
            input_mode: InputMode::Normal,
        }
    }
}

pub fn render_filter_screen(f: &mut Frame, screen: &FilterScreen, app_state: &AppState) -> Result<(), anyhow::Error> {
    let screen_vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // For the prompt message
            Constraint::Length(3), // For the input box
            Constraint::Min(0),    // For data preview
        ])
        .split(f.size());

    let prompt_area = screen_vertical_chunks[0];
    let input_area = screen_vertical_chunks[1];
    let data_preview_area = screen_vertical_chunks[2];

    // Render the prompt message
    let prompt_paragraph = Paragraph::new(app_state.status_message.as_str())
        .alignment(Alignment::Left);
    f.render_widget(prompt_paragraph, prompt_area);

    // Render the appropriate InputWidget based on the current input mode
    match app_state.input_mode {
        InputMode::EditingFilterColumn => {
            f.render_widget(screen.filter_column_input.clone(), input_area);
        }
        InputMode::EditingFilterCondition => {
            f.render_widget(screen.filter_condition_input.clone(), input_area);
        }
        _ => {
            // In Normal mode for this screen, show a default prompt
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Filter (Press 'f')");
            f.render_widget(block, input_area);
        }
    }

    let df_to_display = if let Some(filtered_df) = &app_state.workspace.filter_results {
        Some(filtered_df)
    } else {
        app_state.workspace.analyzer.as_ref().map(|a| a.get_dataframe())
    };

    if let Some(df) = df_to_display {
        let filter_widget = DataPreviewWidget::new(
            df,
            screen.page_size,
        );
        filter_widget.render(f, data_preview_area, screen.current_page)?;
    } else {
        let block = Block::default()
            .title("Filter View (No Data Loaded)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("No data loaded yet. Load data from the Start Menu.")
            .block(block);
        f.render_widget(paragraph, data_preview_area);
    }
    Ok(())
}

pub fn handle_input(key: KeyCode, app_state: &mut AppState) -> Option<AppScreen> {
    let screen = &mut app_state.filter_screen;
    let analyzer = app_state.workspace.analyzer.as_ref();

    match app_state.input_mode {
        InputMode::Normal => match key {
            KeyCode::Char('f') => {
                if app_state.workspace.analyzer.is_some() {
                    app_state.input_mode = InputMode::EditingFilterColumn;
                    screen.filter_column_input.reset();
                    app_state.status_message = "Enter column name to filter:".to_string();
                } else {
                    app_state.status_message = "No data loaded to filter.".to_string();
                }
                None
            }
            _ => None,
        },
        InputMode::EditingFilterColumn => match key {
            KeyCode::Enter => {
                let column_name = screen.filter_column_input.get_input();
                if column_name.is_empty() {
                    app_state.status_message = "Column name cannot be empty.".to_string();
                } else {
                    screen.filtered_column = Some(column_name.clone());
                    app_state.input_mode = InputMode::EditingFilterCondition;
                    screen.filter_condition_input.reset();
                    app_state.status_message = format!("Enter condition for '{}' (e.g., '>10' or '==\"text\"'):", column_name);
                }
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                screen.filter_column_input.reset();
                screen.filtered_column = None;
                app_state.status_message = "Filter column input cancelled.".to_string();
                None
            }
            _ => {
                screen.filter_column_input.handle_key(key);
                None
            }
        },
        InputMode::EditingFilterCondition => match key {
            KeyCode::Enter => {
                let condition_str = screen.filter_condition_input.get_input();
                if condition_str.is_empty() {
                    app_state.status_message = "Condition cannot be empty.".to_string();
                    return None;
                }

                if let Some(column_name) = &screen.filtered_column {
                    let filter_expr = format!("{} {}", column_name, condition_str);
                    if let Some(analyzer_instance) = analyzer {
                        screen.current_page = 0;
                        match filtering::apply_filter(analyzer_instance.get_dataframe(), &filter_expr) {
                            Ok(filtered_df) => {
                                app_state.workspace.filter_results = Some(filtered_df);
                                app_state.status_message = format!("Filter '{}' applied successfully.", filter_expr);
                            }
                            Err(e) => {
                                app_state.status_message = format!("Error applying filter: {}", e);
                            }
                        }
                    } else {
                        app_state.status_message = "No data loaded to filter.".to_string();
                    }
                } else {
                    app_state.status_message = "No column selected for filtering.".to_string();
                }
                app_state.input_mode = InputMode::Normal;
                screen.filter_condition_input.reset();
                screen.filtered_column = None;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                screen.filter_condition_input.reset();
                screen.filtered_column = None;
                app_state.status_message = "Filter condition input cancelled.".to_string();
                None
            }
            _ => {
                screen.filter_condition_input.handle_key(key);
                None
            }
        },
        _ => None,
    }
}