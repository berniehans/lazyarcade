//! Main application state manager, transitions, and menu navigation models.
//!
//! Provides the primary state machine wrapper for navigating menu lists and routing input focus.

use crate::games::connect4::Connect4Game;
use crate::games::invaders::InvadersGame;
use crate::games::minesweeper::MinesweeperGame;
use crate::games::pong::PongGame;
use crate::games::snake::SnakeGame;
use crate::games::tetrix::TetrixGame;

/// Represents all possible states of the LazyArcade application.
#[derive(Debug, Clone)]
pub enum AppState {
    /// Initial startup screen displaying application title and entry key bind.
    WelcomeScreen,
    /// Central list selection screen supporting navigation through available mini-games.
    MainMenu,
    /// Active gameplay state for the Snake mini-game. Holds game state properties.
    PlayingSnake(SnakeGame),
    /// Active gameplay state for the Tetrix (Tetris) mini-game. Holds game state properties.
    PlayingTetrix(Box<TetrixGame>),
    /// Active gameplay state for the Space Invaders mini-game. Holds game state properties.
    PlayingInvaders(InvadersGame),
    /// Active gameplay state for the Pong mini-game. Holds game state properties.
    PlayingPong(PongGame),
    /// Active gameplay state for the Connect 4 mini-game. Holds game state properties.
    PlayingConnect4(Connect4Game),
    /// Active gameplay state for the Minesweeper mini-game. Holds game state properties.
    PlayingMinesweeper(Box<MinesweeperGame>),
}

/// The main application context controller containing global properties.
pub struct App {
    /// The current active screen or gameplay state of the program.
    pub state: AppState,
    /// Selected index inside the main menu list container (from 0 to 6).
    pub menu_index: usize,
    /// Flag signaling to the main event loop that execution must terminate.
    pub should_quit: bool,
}

impl App {
    /// Creates a new `App` instance pointing to the `WelcomeScreen` by default.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::app::App;
    /// let app = App::new();
    /// assert!(matches!(app.state, lazyarcade::app::AppState::WelcomeScreen));
    /// ```
    pub fn new() -> Self {
        Self {
            state: AppState::WelcomeScreen,
            menu_index: 0,
            should_quit: false,
        }
    }

    /// Moves the menu selection index upwards cyclically.
    ///
    /// If the index is already at `0`, wrapping sets it to `6` (the last menu item).
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::app::App;
    /// let mut app = App::new();
    /// app.menu_index = 0;
    /// app.menu_up();
    /// assert_eq!(app.menu_index, 6);
    /// ```
    pub fn menu_up(&mut self) {
        if self.menu_index == 0 {
            self.menu_index = 6; // Wrap to last option (0 to 6 index ranges)
        } else {
            self.menu_index -= 1;
        }
    }

    /// Moves the menu selection index downwards cyclically.
    ///
    /// If the index is already at `6`, wrapping resets it to `0` (the first menu item).
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::app::App;
    /// let mut app = App::new();
    /// app.menu_index = 6;
    /// app.menu_down();
    /// assert_eq!(app.menu_index, 0);
    /// ```
    pub fn menu_down(&mut self) {
        if self.menu_index == 6 {
            self.menu_index = 0; // Wrap to first option
        } else {
            self.menu_index += 1;
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_initialization() {
        let app = App::new();
        assert!(matches!(app.state, AppState::WelcomeScreen));
        assert_eq!(app.menu_index, 0);
        assert!(!app.should_quit);
    }

    #[test]
    fn test_menu_up_cyclical() {
        let mut app = App::new();
        app.menu_index = 0;
        app.menu_up();
        assert_eq!(app.menu_index, 6);

        app.menu_index = 3;
        app.menu_up();
        assert_eq!(app.menu_index, 2);
    }

    #[test]
    fn test_menu_down_cyclical() {
        let mut app = App::new();
        app.menu_index = 6;
        app.menu_down();
        assert_eq!(app.menu_index, 0);

        app.menu_index = 3;
        app.menu_down();
        assert_eq!(app.menu_index, 4);
    }
}
