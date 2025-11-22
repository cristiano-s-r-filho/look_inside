use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};
use crate::{AppState, AppScreen, InputMode};
use crate::ui::components::input_widget::InputWidget;
use crossterm::event::KeyCode;
use anyhow::Result;
use crate::ui::components::data_preview::DataPreviewWidget; // For displaying the matrix

pub struct CorrelationMatrixScreen {
    pub correlation_columns_input: InputWidget,
    pub current_page: usize,
    pub page_size: usize,
    pub input_mode: InputMode,
}

impl CorrelationMatrixScreen {
    pub fn new(settings: &crate::utils::config::Settings) -> Self {
        Self {
            correlation_columns_input: InputWidget::new("Columns for Correlation (comma-separated)".to_string()),
            current_page: 0,
            page_size: settings.ui.page_size,
            input_mode: InputMode::Normal,
        }
    }
}

pub fn render_correlation_matrix_screen(f: &mut Frame, screen: &CorrelationMatrixScreen, app_state: &AppState) -> Result<(), anyhow::Error> {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // For input box
            Constraint::Min(0),    // For data preview of correlation matrix
        ])
        .split(f.size());

    // Render the InputWidget
    f.render_widget(screen.correlation_columns_input.clone(), chunks[0]);

    if let Some(corr_df) = &app_state.workspace.correlation_matrix_results {
        let corr_widget = DataPreviewWidget::new(
            corr_df,
            screen.page_size,
        );
        corr_widget.render(f, chunks[1], screen.current_page)?;
    } else {
        let block = Block::default()
            .title("Correlation Matrix (No Data)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("Enter column names (comma-separated) and press Enter to generate correlation matrix.")
            .block(block);
        f.render_widget(paragraph, chunks[1]);
    }
    Ok(())
}

pub fn handle_input(key: KeyCode, app_state: &mut AppState) -> Option<AppScreen> {
    let screen = &mut app_state.correlation_matrix_screen; // Needs to be added to AppState
    let analyzer = app_state.workspace.analyzer.as_ref();

    match app_state.input_mode {
        InputMode::Normal => match key {
            KeyCode::Char('g') => { // 'g' for generate
                if app_state.workspace.analyzer.is_some() {
                    app_state.input_mode = InputMode::EditingColumnsForCorrelation;
                    screen.correlation_columns_input.reset();
                } else {
                    app_state.status_message = "No data loaded to perform correlation.".to_string();
                }
                None
            }
            _ => None,
        },
        InputMode::EditingColumnsForCorrelation => match key {
            KeyCode::Enter => {
                let column_names_str = screen.correlation_columns_input.get_input();
                let column_names: Vec<&str> = column_names_str.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
                
                if let Some(analyzer_instance) = analyzer {
                    match analyzer_instance.get_correlation_matrix(&column_names) {
                        Ok(corr_df) => {
                            app_state.workspace.correlation_matrix_results = Some(corr_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting correlation matrix: {}", e);
                        }
                    }
                } else {
                    app_state.status_message = "No data loaded to perform correlation.".to_string();
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                screen.correlation_columns_input.reset();
                None
            }
            _ => {
                screen.correlation_columns_input.handle_key(key);
                None
            }
        },
        _ => None,
    }
}