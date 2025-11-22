//! This module is currently under revision.

// use ratatui::{
//     prelude::*,
//     widgets::{Block, Borders, Paragraph},
// };
// use crate::AppScreen;

// pub fn render_controls(f: &mut Frame, area: Rect, screen: &AppScreen) {
//     let controls_text = match screen {
//         AppScreen::StartMenu => "Use ↑ and ↓ to navigate, Enter to select.",
//         AppScreen::DataView => "Use 'n' for next page, 'p' for previous page, 's' for stats, 'v' for value counts, 'u' for null analysis, 'f' for filter, 'q' to quit.",
//         AppScreen::StatisticsView => "Use 'd' to go back to data view.",
//         AppScreen::ValueCountsView => "Use 'd' to go back to data view.",
//         AppScreen::NullAnalysisView => "Use 'd' to go back to data view.",
//         AppScreen::FilterView => "Use 'd' to go back to data view.",
//         AppScreen::LoadData => "Enter file path and press Enter. Press Esc to cancel.",
//         _ => "",
//     };

//     let block = Block::default().borders(Borders::ALL).title("Controls");
//     let paragraph = Paragraph::new(controls_text).block(block);
//     f.render_widget(paragraph, area);
// }
