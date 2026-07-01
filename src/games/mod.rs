//! General game interface and module exports.
//!
//! Defines the shared contract (`MiniGame`) that every retro game must implement
//! to be loaded, updated, and drawn by the platform main loop.

/// Shared trait defining the lifecycle and interface that every mini-game in LazyArcade must implement.
///
/// Implementors of this trait represent self-contained game engines capable of executing
/// updates, capturing inputs, and drawing onto the terminal grid.
///
/// # Examples
///
/// ```
/// use lazyarcade::games::MiniGame;
/// use ratatui::{Frame, layout::Rect};
/// use crossterm::event::KeyEvent;
///
/// #[derive(Clone)]
/// struct MyGame;
///
/// impl MiniGame for MyGame {
///     fn update(&mut self) {}
///     fn handle_input(&mut self, _key: KeyEvent) {}
///     fn render(&self, _frame: &mut Frame, _area: Rect) {}
/// }
/// ```
pub trait MiniGame {
    /// Update internal game logic, triggered on every game tick loop (default 100ms interval).
    ///
    /// This method is responsible for moving units, computing physics, detecting collisions,
    /// and checking game-over or victory conditions.
    fn update(&mut self);

    /// Process a keyboard input event received from the crossterm event listener.
    ///
    /// Non-blocking keystrokes are caught and routed here to update cursor positions,
    /// steer game paddles, or fire projectiles.
    fn handle_input(&mut self, key: crossterm::event::KeyEvent);

    /// Render the game components onto the ratatui frame area.
    ///
    /// This method performs drawing operations inside the allocated terminal cell buffer.
    fn render(&self, frame: &mut ratatui::Frame, area: ratatui::layout::Rect);
}

/// Connect 4 mini-game module.
pub mod connect4;
/// Space Invaders mini-game module.
pub mod invaders;
/// Minesweeper mini-game module.
pub mod minesweeper;
/// Pong mini-game module.
pub mod pong;
/// Snake mini-game module.
pub mod snake;
/// Tetris (Tetrix) mini-game module.
pub mod tetrix;
