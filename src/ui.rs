//! Rendering and user interface layout module.

use crate::app::{App, AppState};
use crate::games::MiniGame;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
};

/// Main entry point for rendering the user interface based on current AppState.
pub fn render(app: &mut App, frame: &mut Frame) {
    match &app.state {
        AppState::WelcomeScreen => {
            render_welcome_screen(frame);
        }
        AppState::MainMenu => {
            render_main_menu(app, frame);
        }
        AppState::PlayingSnake(game) => {
            game.render(frame, frame.area());
        }
        AppState::PlayingTetrix(game) => {
            game.render(frame, frame.area());
        }
        AppState::PlayingInvaders(game) => {
            game.render(frame, frame.area());
        }
        AppState::PlayingPong(game) => {
            game.render(frame, frame.area());
        }
        AppState::PlayingConnect4(game) => {
            game.render(frame, frame.area());
        }
        AppState::PlayingMinesweeper(game) => {
            game.render(frame, frame.area());
        }
    }
}

/// Helper function to generate a centered rectangular sub-area of defined percentage dimensions.
fn get_centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// Draws the introductory welcome screen block with systems controls.
fn render_welcome_screen(frame: &mut Frame) {
    let area = frame.area();
    let centered_area = get_centered_rect(60, 45, area);

    let text = vec![
        Line::from(Span::styled(
            "🎮 LAZYARCADE 🎮",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Welcome to LazyArcade!",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("A collection of classic mini-games for your terminal."),
        Line::from(""),
        Line::from(Span::styled(
            "Press [ENTER] to continue",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" Welcome ");

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, centered_area);
}

/// Draws the selection menu list containing all playable arcade mini-games.
fn render_main_menu(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let centered_area = get_centered_rect(50, 60, area);

    let options = [
        "1. Snake Game",
        "2. Tetrix Game",
        "3. Space Invaders",
        "4. Classic Pong",
        "5. Connect 4",
        "6. Minesweeper",
        "7. Exit",
    ];

    let items: Vec<ListItem> = options
        .iter()
        .enumerate()
        .map(|(i, option)| {
            if i == app.menu_index {
                ListItem::new(Span::styled(
                    format!("> {}", option),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ))
            } else {
                ListItem::new(Span::styled(
                    format!("  {}", option),
                    Style::default().fg(Color::White),
                ))
            }
        })
        .collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" LazyArcade - Main Menu ");

    let list = List::new(items).block(block).style(Style::default());

    frame.render_widget(list, centered_area);
}
