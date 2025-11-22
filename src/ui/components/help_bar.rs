use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Alignment,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

/// A UI component that displays context-sensitive keybinding hints at the bottom of the screen.
pub struct HelpBar;

impl HelpBar {
        /// Creates a new `HelpBar` instance.
    pub fn new() -> Self {
        HelpBar
    }

        /// Renders the help bar widget to the specified area of the buffer.
    ///
    /// The content of the help bar is context-sensitive, changing based on the
    /// currently active application screen and input mode.
    ///
    /// # Arguments
    ///
    /// * `self` - The `HelpBar` instance.
    /// * `area` - The `Rect` representing the area to draw the widget in.
    /// * `buf` - A mutable reference to the `Buffer` to draw into.
    /// * `app_screen` - The currently active `AppScreen`.
    /// * `input_mode` - The currently active `InputMode`.
    pub fn render_widget(self, area: Rect, buf: &mut Buffer, app_screen: &crate::AppScreen, input_mode: &crate::InputMode) {
        let help_text_spans = match app_screen {
            crate::AppScreen::StartMenu => {
                vec![
                    Span::raw("Nav: ").yellow(),
                    Span::raw("↑↓"),
                    Span::raw(" | Select: ").yellow(),
                    Span::raw("Enter"),
                ]
            }
            crate::AppScreen::LoadData => {
                vec![
                    Span::raw("Nav: ").yellow(),
                    Span::raw("↑↓←→"),
                    Span::raw(" | Select: ").yellow(),
                    Span::raw("Enter"),
                    Span::raw(" | Back: ").yellow(),
                    Span::raw("Esc"),
                ]
            }
            crate::AppScreen::StatisticsView => {
                let mut spans = vec![
                    Span::raw("Back: ").yellow(),
                    Span::raw("Esc"),
                    Span::raw(" | Descriptive: ").yellow(),
                    Span::raw("s"),
                    Span::raw(" | Nulls: ").yellow(),
                    Span::raw("u"),
                    Span::raw(" | Histogram: ").yellow(),
                    Span::raw("h"),
                    Span::raw(" | Bar Chart: ").yellow(),
                    Span::raw("b"),
                    Span::raw(" | Correlation: ").yellow(),
                    Span::raw("m"),
                    Span::raw(" | Anomaly: ").yellow(),
                    Span::raw("a"),
                    Span::raw(" | Clustering: ").yellow(),
                    Span::raw("c"),
                ];
                if input_mode != &crate::InputMode::Normal {
                    spans.extend(vec![
                        Span::raw(" | Type: ").yellow(),
                        Span::raw("..."),
                        Span::raw(" | Enter: ").yellow(),
                        Span::raw("Enter"),
                        Span::raw(" | Cancel: ").yellow(),
                        Span::raw("Esc"),
                    ]);
                }
                spans
            }
            crate::AppScreen::FilterView => {
                let mut spans = vec![
                    Span::raw("Nav: ").yellow(),
                    Span::raw("↑↓←→"),
                    Span::raw(" | Back: ").yellow(),
                    Span::raw("Esc"),
                ];
                if input_mode != &crate::InputMode::Normal {
                    spans.extend(vec![
                        Span::raw(" | Type: ").yellow(),
                        Span::raw("..."),
                        Span::raw(" | Enter: ").yellow(),
                        Span::raw("Enter"),
                        Span::raw(" | Cancel: ").yellow(),
                        Span::raw("Esc"),
                    ]);
                }
                spans
            }
            crate::AppScreen::CorrelationMatrixView => { // Added back
                let mut spans = vec![
                    Span::raw("Back: ").yellow(),
                    Span::raw("Esc"),
                    Span::raw(" | Generate: ").yellow(),
                    Span::raw("g"),
                ];
                if input_mode != &crate::InputMode::Normal {
                    spans.extend(vec![
                        Span::raw(" | Type: ").yellow(),
                        Span::raw("..."),
                        Span::raw(" | Enter: ").yellow(),
                        Span::raw("Enter"),
                        Span::raw(" | Cancel: ").yellow(),
                        Span::raw("Esc"),
                    ]);
                }
                spans
            }
            _ => {
                vec![
                    Span::raw("Back: ").yellow(),
                    Span::raw("Esc"),
                ]
            }
        };

        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(20), // Left: Page Name (20% of width)
                Constraint::Min(0),         // Center: Commands (takes remaining space)
                Constraint::Percentage(10), // Right: Icon (10% of width)
            ])
            .split(area);

        // Left section: Page Name
        let page_name_paragraph = Paragraph::new(app_screen.get_screen_name())
            .style(Style::default().fg(Color::Cyan))
            .alignment(Alignment::Left);
        page_name_paragraph.render(chunks[0], buf);

        // Center section: Commands
        let help_paragraph = Paragraph::new(Line::from(help_text_spans))
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        help_paragraph.render(chunks[1], buf);

        // Right section: Icon
        let icon_paragraph = Paragraph::new("⚙")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Right);
        icon_paragraph.render(chunks[2], buf);
    }
}