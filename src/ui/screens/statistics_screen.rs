use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, BarChart},
};
use crate::ui::components::data_preview::DataPreviewWidget;
use crate::ui::components::stats_panel::StatsPanel;
use crate::{AppScreen, AppState, InputMode};
use crate::ui::components::input_widget::InputWidget;
use crate::ui::components::help_bar::HelpBar;
use crossterm::event::KeyCode;

pub struct StatisticsScreen {
    pub histogram_column_input: InputWidget,
    pub barchart_column_input: InputWidget,
    pub correlation_columns_input: InputWidget,
    pub anomaly_column_input: InputWidget,
    pub anomaly_threshold_input: InputWidget,
    pub clustering_columns_input: InputWidget,
    pub clustering_k_input: InputWidget,
    pub histogram_data: Option<Vec<(String, u64)>>,
    pub barchart_data: Option<Vec<(String, u64)>>,
    pub current_page: usize,
    pub page_size: usize,
}

impl StatisticsScreen {
    pub fn new(settings: &crate::utils::config::Settings) -> Self {
        Self {
            histogram_column_input: InputWidget::new("Column for Histogram".to_string()),
            barchart_column_input: InputWidget::new("Column for Bar Chart".to_string()),
            correlation_columns_input: InputWidget::new("Columns for Correlation (comma-separated)".to_string()),
            anomaly_column_input: InputWidget::new("Column for Anomaly Detection".to_string()),
            anomaly_threshold_input: InputWidget::new("Anomaly Threshold (e.g., 2.0)".to_string()),
            clustering_columns_input: InputWidget::new("Columns for Clustering (comma-separated)".to_string()),
            clustering_k_input: InputWidget::new("Number of Clusters (k)".to_string()),
            histogram_data: None,
            barchart_data: None,
            current_page: 0,
            page_size: settings.ui.page_size,
        }
    }
}

pub fn render_statistics_screen(f: &mut Frame, app_state: &mut AppState) {
    let screen = &mut app_state.statistics_screen;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)].as_ref())
        .split(f.size());

    let main_area = chunks[0];

    // Create a 2x2 grid for the main analysis results
    let analysis_grid = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(main_area);

    let top_row = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(analysis_grid[0]);

    let bottom_row = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(analysis_grid[1]);

    // Top-Left: Descriptive Statistics
    let descriptive_stats_area = top_row[0];
    if let Some(stats_df) = &app_state.workspace.descriptive_statistics_results {
        let stats_panel = StatsPanel::new(stats_df);
        stats_panel.render(f, descriptive_stats_area);
    } else {
        let block = Block::default()
            .title("Descriptive Statistics (No Data)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("Press 's' to generate descriptive statistics.")
            .block(block);
        f.render_widget(paragraph, descriptive_stats_area);
    }

    // Top-Right: Null Analysis
    let null_analysis_area = top_row[1];
    if let Some(null_df) = &app_state.workspace.null_analysis_results {
        let null_widget = DataPreviewWidget::new(
            null_df,
            screen.page_size,
        );
        if let Err(e) = null_widget.render(f, null_analysis_area, screen.current_page) {
            let block = Block::default().title("Error").borders(Borders::ALL);
            let paragraph = Paragraph::new(format!("Rendering Error: {}", e)).block(block);
            f.render_widget(paragraph, null_analysis_area);
        }
    } else {
        let block = Block::default()
            .title("Null Analysis View (No Data)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("Press 'u' to generate null analysis.")
            .block(block);
        f.render_widget(paragraph, null_analysis_area);
    }

    // Bottom-Left: Histogram
    let histogram_area = bottom_row[0];
    if let Some(data) = &screen.histogram_data {
        let borrowed_data: Vec<(&str, u64)> = data.iter().map(|(s, v)| (s.as_str(), *v)).collect();
        let barchart = BarChart::default()
            .block(Block::default().title("Histogram").borders(Borders::ALL))
            .data(&borrowed_data)
            .bar_width(5)
            .bar_style(Style::default().fg(Color::Green))
            .value_style(Style::default().fg(Color::Black).bg(Color::Green));
        f.render_widget(barchart, histogram_area);
    } else {
        let block = Block::default()
            .title("Histogram (No Data)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("Press 'h' to generate a histogram for a numeric column.")
            .block(block);
        f.render_widget(paragraph, histogram_area);
    }
    if app_state.input_mode == InputMode::EditingColumnForHistogram {
        let input_block_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(histogram_area)[1];
        let input_block = Block::default()
            .borders(Borders::ALL)
            .title(format!("Enter column name for histogram: {}", screen.histogram_column_input.get_input()));
        f.render_widget(input_block, input_block_area);
        f.render_widget(screen.histogram_column_input.clone(), input_block_area);
    }

    // Bottom-Right: Bar Chart
    let bar_chart_area = bottom_row[1];
    if let Some(data) = &screen.barchart_data {
        let borrowed_data: Vec<(&str, u64)> = data.iter().map(|(s, v)| (s.as_str(), *v)).collect();
        let barchart = BarChart::default()
            .block(Block::default().title("Value Counts Bar Chart").borders(Borders::ALL))
            .data(&borrowed_data)
            .bar_width(9)
            .bar_style(Style::default().fg(Color::Yellow))
            .value_style(Style::default().fg(Color::Black).bg(Color::Yellow));

        f.render_widget(barchart, bar_chart_area);
    } else {
        let block = Block::default()
            .title("Bar Chart (No Data)")
            .borders(Borders::ALL);
        let paragraph = Paragraph::new("Press 'b' to generate a bar chart for a categorical column.")
            .block(block);
        f.render_widget(paragraph, bar_chart_area);
    }
    if app_state.input_mode == InputMode::EditingColumnForBarChart {
        let input_block_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(bar_chart_area)[1];
        let input_block = Block::default()
            .borders(Borders::ALL)
            .title(format!("Enter column name for bar chart: {}", screen.barchart_column_input.get_input()));
        f.render_widget(input_block, input_block_area);
        f.render_widget(screen.barchart_column_input.clone(), input_block_area);
    }

    HelpBar::new().render_widget(chunks[1], f.buffer_mut(), &app_state.current_screen, &app_state.input_mode);
}

pub fn handle_input(key: KeyCode, app_state: &mut AppState) -> Option<AppScreen> {
    let analyzer = app_state.workspace.analyzer.as_ref();

    match app_state.input_mode {
        InputMode::Normal => match key {
            KeyCode::Char('s') => {
                if let Some(analyzer) = analyzer {
                    match analyzer.get_descriptive_statistics() {
                        Ok(stats_df) => {
                            app_state.workspace.descriptive_statistics_results = Some(stats_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting descriptive statistics: {}", e);
                        }
                    }

                    match analyzer.get_null_counts() {
                        Ok(null_df) => {
                            app_state.workspace.null_analysis_results = Some(null_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting null counts: {}", e);
                        }
                    }

                    // Attempt to generate histogram for a default numeric column if available
                    if let Some((col_name, _)) = app_state.workspace.column_datatypes.iter().find(|(_, dtype)| dtype.contains("Int") || dtype.contains("Float")) {
                        match analyzer.get_histogram(col_name, 10) {
                            Ok(hist_df) => {
                                let bins: Vec<String> = hist_df.column("bin").unwrap().str().unwrap().into_iter().map(|o| o.unwrap_or_default().to_string()).collect();
                                let counts: Vec<u64> = hist_df.column("count").unwrap().u32().unwrap().into_iter().map(|o| o.unwrap_or_default() as u64).collect();
                                app_state.statistics_screen.histogram_data = Some(bins.into_iter().zip(counts).collect());
                                app_state.workspace.histogram_results = Some(hist_df);
                            }
                            Err(e) => {
                                app_state.status_message = format!("Error getting histogram for default column '{}': {}", col_name, e);
                            }
                        }
                    } else {
                        app_state.status_message = "No numeric column found for default histogram. Specify with 'h'.".to_string();
                    }

                    // Attempt to generate bar chart for a default categorical column if available
                    if let Some((col_name, _)) = app_state.workspace.column_datatypes.iter().find(|(_, dtype)| dtype.contains("Utf8") || dtype.contains("Categorical")) {
                        match analyzer.get_value_counts(col_name) {
                            Ok(bar_chart_df) => {
                                let categories: Vec<String> = bar_chart_df.column(bar_chart_df.get_column_names()[0]).unwrap()
                                    .str().unwrap()
                                    .into_iter()
                                    .map(|opt_s| opt_s.unwrap_or("N/A").to_string())
                                    .collect();
                                let counts: Vec<u64> = bar_chart_df.column("count").unwrap()
                                    .u32().unwrap()
                                    .into_iter()
                                    .map(|opt_i| opt_i.unwrap_or(0) as u64)
                                    .collect();
                                app_state.statistics_screen.barchart_data = Some(categories.into_iter().zip(counts).collect());
                                app_state.workspace.bar_chart_results = Some(bar_chart_df);
                            }
                            Err(e) => {
                                app_state.status_message = format!("Error getting bar chart for default column '{}': {}", col_name, e);
                            }
                        }
                    } else {
                        app_state.status_message = "No categorical column found for default bar chart. Specify with 'b'.".to_string();
                    }
                }
                None
            }
            KeyCode::Char('u') => {
                if let Some(analyzer) = analyzer {
                    match analyzer.get_null_counts() {
                        Ok(null_df) => {
                            app_state.workspace.null_analysis_results = Some(null_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting null counts: {}", e);
                        }
                    }
                }
                None
            }
            KeyCode::Char('h') => {
                app_state.input_mode = InputMode::EditingColumnForHistogram;
                app_state.statistics_screen.histogram_column_input.reset();
                None
            }
            KeyCode::Char('b') => {
                app_state.input_mode = InputMode::EditingColumnForBarChart;
                app_state.statistics_screen.barchart_column_input.reset();
                None
            }
            KeyCode::Char('m') => {
                app_state.input_mode = InputMode::EditingColumnsForCorrelation;
                app_state.statistics_screen.correlation_columns_input.reset();
                None
            }
            KeyCode::Char('a') => {
                app_state.input_mode = InputMode::EditingColumnForAnomaly;
                app_state.statistics_screen.anomaly_column_input.reset();
                None
            }
            KeyCode::Char('c') => {
                app_state.input_mode = InputMode::EditingColumnsForClustering;
                app_state.statistics_screen.clustering_columns_input.reset();
                None
            }
            _ => None,
        },
        InputMode::EditingColumnForHistogram => match key {
            KeyCode::Enter => {
                let column_name = app_state.statistics_screen.histogram_column_input.get_input();
                if let Some(analyzer) = analyzer {
                    match analyzer.get_histogram(&column_name, 10) {
                        Ok(hist_df) => {
                            let bins: Vec<String> = hist_df.column("bin").unwrap().str().unwrap().into_iter().map(|o| o.unwrap_or_default().to_string()).collect();
                            let counts: Vec<u64> = hist_df.column("count").unwrap().u32().unwrap().into_iter().map(|o| o.unwrap_or_default() as u64).collect();
                            app_state.statistics_screen.histogram_data = Some(bins.into_iter().zip(counts).collect());
                            app_state.workspace.histogram_results = Some(hist_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting histogram: {}", e);
                        }
                    }
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.histogram_column_input.handle_key(key);
                None
            }
        },
        InputMode::EditingColumnForBarChart => match key {
            KeyCode::Enter => {
                let column_name = app_state.statistics_screen.barchart_column_input.get_input();
                if let Some(analyzer) = analyzer {
                    match analyzer.get_value_counts(&column_name) {
                        Ok(bar_chart_df) => {
                            let categories: Vec<String> = bar_chart_df.column(bar_chart_df.get_column_names()[0]).unwrap()
                                .str().unwrap()
                                .into_iter()
                                .map(|opt_s| opt_s.unwrap_or("N/A").to_string())
                                .collect();
                            let counts: Vec<u64> = bar_chart_df.column("count").unwrap()
                                .u32().unwrap()
                                .into_iter()
                                .map(|opt_i| opt_i.unwrap_or(0) as u64)
                                .collect();
                            app_state.statistics_screen.barchart_data = Some(categories.into_iter().zip(counts).collect());
                            app_state.workspace.bar_chart_results = Some(bar_chart_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting value counts: {}", e);
                        }
                    }
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.barchart_column_input.handle_key(key);
                None
            }
        },
        InputMode::EditingColumnsForCorrelation => match key {
            KeyCode::Enter => {
                let column_names_str = app_state.statistics_screen.correlation_columns_input.get_input();
                let column_names: Vec<&str> = column_names_str.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
                if let Some(analyzer) = analyzer {
                    match analyzer.get_correlation_matrix(&column_names) {
                        Ok(corr_df) => {
                            app_state.workspace.correlation_matrix_results = Some(corr_df);
                        }
                        Err(e) => {
                            app_state.status_message = format!("Error getting correlation matrix: {}", e);
                        }
                    }
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.correlation_columns_input.handle_key(key);
                None
            }
        },
        InputMode::EditingColumnForAnomaly => match key {
            KeyCode::Enter => {
                let _column_name = app_state.statistics_screen.anomaly_column_input.get_input();
                app_state.input_mode = InputMode::EditingThresholdForAnomaly;
                app_state.statistics_screen.anomaly_threshold_input.reset();
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.anomaly_column_input.handle_key(key);
                None
            }
        },
        InputMode::EditingThresholdForAnomaly => match key {
            KeyCode::Enter => {
                let column_name = app_state.statistics_screen.anomaly_column_input.get_input();
                let threshold_str = app_state.statistics_screen.anomaly_threshold_input.get_input();
                if let Ok(threshold) = threshold_str.parse::<f64>() {
                    if let Some(analyzer) = analyzer {
                        match analyzer.detect_anomalies(&column_name, threshold) {
                            Ok(anomaly_df) => {
                                app_state.workspace.anomaly_results = Some(anomaly_df);
                            }
                            Err(e) => {
                                app_state.status_message = format!("Error detecting anomalies: {}", e);
                            }
                        }
                    }
                } else {
                    app_state.status_message = format!("Invalid threshold: {}", threshold_str);
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.anomaly_threshold_input.handle_key(key);
                None
            }
        },
        InputMode::EditingColumnsForClustering => match key {
            KeyCode::Enter => {
                let column_names_str = app_state.statistics_screen.clustering_columns_input.get_input();
                let _column_names: Vec<&str> = column_names_str.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
                app_state.input_mode = InputMode::EditingKForClustering;
                app_state.statistics_screen.clustering_k_input.reset();
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.clustering_columns_input.handle_key(key);
                None
            }
        },
        InputMode::EditingKForClustering => match key {
            KeyCode::Enter => {
                let column_names_str = app_state.statistics_screen.clustering_columns_input.get_input();
                let column_names: Vec<&str> = column_names_str.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
                let k_str = app_state.statistics_screen.clustering_k_input.get_input();
                if let Ok(k) = k_str.parse::<usize>() { // Changed u32 to usize
                    if let Some(analyzer) = analyzer {
                        // Added max_iterations with a default value of 100
                        match analyzer.perform_kmeans_clustering(&column_names, k, 100) { 
                            Ok(clustering_df) => {
                                app_state.workspace.clustering_results = Some(clustering_df);
                            }
                            Err(e) => {
                                app_state.status_message = format!("Error performing clustering: {}", e);
                            }
                        }
                    }
                } else {
                    app_state.status_message = format!("Invalid k value: {}", k_str);
                }
                app_state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Esc => {
                app_state.input_mode = InputMode::Normal;
                None
            }
            _ => {
                app_state.statistics_screen.clustering_k_input.handle_key(key);
                None
            }
        },
        _ => None,
    }
}
