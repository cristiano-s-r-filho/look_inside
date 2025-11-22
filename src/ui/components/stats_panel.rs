//! A reusable UI component for displaying statistical summaries of dataframes.

use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Row, Table, Cell},
};
use polars::prelude::DataFrame;

/// A widget for displaying a statistical summary (`DataFrame`) in a table format.
pub struct StatsPanel<'a> {
    /// The DataFrame containing the statistics to display.
    stats_df: &'a DataFrame,
}

impl<'a> StatsPanel<'a> {
        /// Creates a new `StatsPanel` instance.
    ///
    /// # Arguments
    ///
    /// * `stats_df` - A reference to the DataFrame containing the statistics.
    pub fn new(stats_df: &'a DataFrame) -> Self {
        Self { stats_df }
    }

        /// Renders the statistics table to the specified area of the terminal frame.
    ///
    /// The table displays the header and all rows of the `stats_df`.
    ///
    /// # Arguments
    ///
    /// * `self` - The `StatsPanel` instance.
    /// * `f` - A mutable reference to the `Frame` to draw on.
    /// * `area` - The `Rect` representing the area to draw the widget in.
    pub fn render(&self, f: &mut Frame, area: Rect) {
        let header = self.stats_df.get_column_names();
        let header_cells = header.iter().map(|s| Cell::from(s.as_str()));
        let rows: Vec<Vec<String>> = self.stats_df.iter().map(|row| {
            row.iter().map(|value| value.to_string()).collect()
        }).collect();

        let table = Table::new(
            rows.into_iter().map(Row::new),
            header.clone().into_iter().map(|h| Constraint::Length(h.len() as u16 + 2)),
        )
        .header(Row::new(header_cells).style(Style::new().bold()))
        .block(Block::default().borders(Borders::ALL).title("Statistics"))
        .widths(&[
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ]);

        f.render_widget(table, area);
    }
}
