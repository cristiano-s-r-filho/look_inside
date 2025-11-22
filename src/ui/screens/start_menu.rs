use crate::AppScreen;
use crossterm::event::KeyCode;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap, Padding},
};



const TITLE_ART: &str = r###"	
		
 ██▓     ▒█████   ▒█████   ██ ▄█▀    ██▓ ███▄    █   ██████  ██▓▓█████▄ ▓█████ 
▓██▒    ▒██▒  ██▒▒██▒  ██▒ ██▄█▒    ▓██▒ ██ ▀█   █ ▒██    ▒ ▓██▒▒██▀ ██▌▓█   ▀ 
▒██░    ▒██░  ██▒▒██░  ██▒▓███▄░    ▒██▒▓██  ▀█ ██▒░ ▓██▄   ▒██▒░██   █▌▒███   
▒██░    ▒██   ██░▒██   ██░▓██ █▄    ░██░▓██▒  ▐▌██▒  ▒   ██▒░██░░▓█▄   ▌▒▓█  ▄ 
░██████▒░ ████▓▒░░ ████▓▒░▒██▒ █▄   ░██░▒██░   ▓██░▒██████▒▒░██░░▒████▓ ░▒████▒
░ ▒░▓  ░░ ▒░▒░▒░ ░ ▒░▒░▒░ ▒ ▒▒ ▓▒   ░▓  ░ ▒░   ▒ ▒ ▒ ▒▓▒ ▒ ░░▓   ▒▒▓  ▒ ░░ ▒░ ░
░ ░ ▒  ░  ░ ▒ ▒░   ░ ▒ ▒░ ░ ░▒ ▒░    ▒ ░░ ░░   ░ ▒░░ ░▒  ░ ░ ▒ ░ ░ ▒  ▒  ░ ░  ░
  ░ ░   ░ ░ ░ ▒  ░ ░ ░ ▒  ░ ░░ ░     ▒ ░   ░   ░ ░ ░  ░  ░   ▒ ░ ░ ░  ░    ░   
    ░  ░    ░ ░      ░ ░  ░  ░       ░           ░       ░   ░     ░       ░  ░
                                                                 ░             
"###;

pub struct StartMenu {
    pub options: Vec<String>,
    pub selected_index: usize,
}

impl StartMenu {
    pub fn new() -> Self {
        Self {
            options: vec![
                "🖿  Load Data".to_string(),
                "📊 Statistics".to_string(),
                "⌕  Filter".to_string(),
                "⫸  Correlation Matrix".to_string(), // Added back
                "⏏  Exit".to_string(),
            ],
            selected_index: 0,
        }
    }

    pub fn next(&mut self) {
        self.selected_index = (self.selected_index + 1) % self.options.len();
    }

    pub fn previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        } else {
            self.selected_index = self.options.len() - 1;
        }
    }
}

use crate::ui::components::help_bar::HelpBar;
use crate::AppState;

pub fn render_start_menu(f: &mut Frame, menu: &StartMenu, app_state: &AppState) {
    let screen_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30), // Top section for Title Art
            Constraint::Percentage(10), // Second section for Description
            Constraint::Min(0),         // Middle section for Options Menu (takes remaining space)
            Constraint::Length(1),      // HelpBar Section
        ])
        .split(f.size());

    let title_area = screen_chunks[0];
    let description_area = screen_chunks[1];
    let options_area_with_h_padding = screen_chunks[2];
    let help_bar_area_with_h_padding = screen_chunks[3];

    // Render Title (Word Art) - Centered
    let title = Paragraph::new(TITLE_ART)
        .alignment(Alignment::Center)
        .block(Block::default());
    f.render_widget(title, title_area);

    // Render Description - Centered
    let description_text = "This is a tool for analyzing data. Please select an option to continue.";
    let description = Paragraph::new(description_text)
        .wrap(Wrap { trim: true })
        .alignment(Alignment::Center)
        .block(Block::default());
    f.render_widget(description, description_area);

    // Apply horizontal padding to the options area
    let options_padded_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10), // Left padding
            Constraint::Min(0),         // Actual options content
            Constraint::Percentage(10), // Right padding
        ])
        .split(options_area_with_h_padding);
    let options_content_area = options_padded_chunks[1];

    // Render Menu Options - Centered
    let items: Vec<ListItem> = menu
        .options
        .iter()
        .enumerate()
        .map(|(i, option)| {
            let style = if i == menu.selected_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(option.clone()).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).padding(Padding::horizontal(10)))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .highlight_symbol("> ");

    f.render_widget(list, options_content_area); // Render menu list in its dedicated padded area

    // Apply horizontal padding to the help bar area
    let help_bar_padded_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(5), // Left padding
            Constraint::Min(0),        // Actual HelpBar content
            Constraint::Percentage(5), // Right padding
        ])
        .split(help_bar_area_with_h_padding);
    let help_bar_content_area = help_bar_padded_chunks[1];

    // Render HelpBar in its dedicated padded area
    HelpBar::new().render_widget(help_bar_content_area, f.buffer_mut(), &app_state.current_screen, &app_state.input_mode);
}

pub fn handle_input(key: KeyCode, menu: &mut StartMenu) -> Option<AppScreen> {
    match key {
        KeyCode::Up => {
            menu.previous();
            None
        }
        KeyCode::Down => {
            menu.next();
            None
        }
        KeyCode::Enter => {
            let selected_option = menu.options[menu.selected_index].as_str();
            match selected_option {
                "🖿  Load Data" => Some(AppScreen::LoadData),
                "📊 Statistics" => Some(AppScreen::StatisticsView),
                "⌕  Filter" => Some(AppScreen::FilterView),
                "⫸  Correlation Matrix" => Some(AppScreen::CorrelationMatrixView), // Added back
                "⏏  Exit" => Some(AppScreen::Exit),
                _ => None,
            }
        }
        _ => None,
    }
}