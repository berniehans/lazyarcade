//! Application entry point, event polling loops, and terminal raw-mode configuration guards.
//!
//! This module acts as the orchestrator of LazyArcade, setting up the standard output stream,
//! initializing the terminal, and driving the game tick clock.

mod app;
mod games;
mod ui;

use app::{App, AppState};
use crossterm::event::{KeyCode, KeyEvent};
use games::MiniGame;
use games::connect4::Connect4Game;
use games::invaders::InvadersGame;

use games::pong::PongGame;
use games::snake::SnakeGame;

use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::stdout;

use anyhow::Result;

/// RAII Terminal Guard to automatically restore terminal properties.
///
/// Implements the `Drop` trait to ensure that even in the case of unexpected
/// panics during execution, the terminal raw mode is disabled, alternate screen
/// buffer is exited, and cursor visibility is restored.
///
/// # Examples
///
/// ```
/// // The guard is instantiated at start and drops when main exits.
/// let _guard = TerminalGuard;
/// ```
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = crossterm::execute!(
            stdout(),
            crossterm::terminal::LeaveAlternateScreen,
            crossterm::cursor::Show
        );
    }
}

/// Program main loop driver. Establishes console properties, polls events,
/// and delegates updates/renders.
///
/// # Errors
///
/// This function returns an error in the following scenarios:
/// - Fails to enable terminal raw mode via `crossterm::terminal::enable_raw_mode()`.
/// - Fails to write alternate buffer sequences or hide cursor on `stdout()`.
/// - Fails to initialize the `ratatui::Terminal` with the crossterm backend.
/// - Encountered an I/O error during polling or reading of crossterm input events.
/// - Failed to draw a frame onto the terminal screen.
fn main() -> Result<()> {
    // Enable raw input mode and switch terminal buffer
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(
        stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    )?;

    // Instantiate safety guard for automatic console recovery
    let _guard = TerminalGuard;

    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let mut last_tick = std::time::Instant::now();
    let tick_rate = std::time::Duration::from_millis(100);

    // Main execution loop
    while !app.should_quit {
        // Redraw interface
        terminal.draw(|f| ui::render(&mut app, f))?;

        // Calculate sleep timeout for event polling
        let elapsed = last_tick.elapsed();
        let timeout = if elapsed >= tick_rate {
            std::time::Duration::from_secs(0)
        } else {
            tick_rate - elapsed
        };

        // Poll non-blocking user inputs
        if crossterm::event::poll(timeout)? {
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                if key.kind == crossterm::event::KeyEventKind::Press {
                    handle_key_event(&mut app, key);
                }
            }
        }

        // Perform logic tick updates when rate interval is reached
        if last_tick.elapsed() >= tick_rate {
            match &mut app.state {
                AppState::PlayingSnake(game) => game.update(),
                AppState::PlayingTetrix(game) => game.update(),
                AppState::PlayingInvaders(game) => game.update(),
                AppState::PlayingPong(game) => game.update(),
                AppState::PlayingConnect4(game) => game.update(),
                AppState::PlayingMinesweeper(game) => game.update(),
                _ => {}
            }
            last_tick = std::time::Instant::now();
        }
    }

    Ok(())
}

/// Routes incoming key press inputs to the active state or mini-game context.
///
/// # Behavior
///
/// - If `KeyCode::Esc` is pressed, the active game session terminates and the
///   application reverts to the main menu screen immediately.
/// - If in `WelcomeScreen`, pressing `Enter` transitions to the `MainMenu`.
/// - If in `MainMenu`, up/down arrow keys shift navigation index, and `Enter` instantiates the selected game.
/// - If a game is active, key events are dispatched to the game's `handle_input` handler.
fn handle_key_event(app: &mut App, key: KeyEvent) {
    // Escape key terminates any active game session and returns to menu
    if key.code == KeyCode::Esc {
        app.state = AppState::MainMenu;
        return;
    }

    match &mut app.state {
        AppState::WelcomeScreen => {
            if key.code == KeyCode::Enter {
                app.state = AppState::MainMenu;
            }
        }
        AppState::MainMenu => match key.code {
            KeyCode::Up => app.menu_up(),
            KeyCode::Down => app.menu_down(),
            KeyCode::Enter => match app.menu_index {
                0 => app.state = AppState::PlayingSnake(SnakeGame::new()),
                1 => app.state = AppState::PlayingTetrix(Box::default()),
                2 => app.state = AppState::PlayingInvaders(InvadersGame::new()),
                3 => app.state = AppState::PlayingPong(PongGame::new()),
                4 => app.state = AppState::PlayingConnect4(Connect4Game::new()),
                5 => app.state = AppState::PlayingMinesweeper(Box::default()),
                6 => app.should_quit = true,
                _ => {}
            },
            _ => {}
        },
        AppState::PlayingSnake(game) => {
            game.handle_input(key);
        }
        AppState::PlayingTetrix(game) => {
            game.handle_input(key);
        }
        AppState::PlayingInvaders(game) => {
            game.handle_input(key);
        }
        AppState::PlayingPong(game) => {
            game.handle_input(key);
        }
        AppState::PlayingConnect4(game) => {
            game.handle_input(key);
        }
        AppState::PlayingMinesweeper(game) => {
            game.handle_input(key);
        }
    }
}
