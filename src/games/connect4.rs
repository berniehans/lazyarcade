//! Connect 4 game implementation.
//!
//! Features a 7x6 board where two players take turns dropping colored chips (Red for Player, Yellow for AI).
//! Supports tactical win/block simulation inside the AI engine.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the Connect 4 grid columns.
const COLS: usize = 7;
/// Height of the Connect 4 grid rows.
const ROWS: usize = 6;

/// State container for the Connect 4 game.
#[derive(Debug, Clone)]
pub struct Connect4Game {
    /// Grid array storing the layout. 0: Empty, 1: Player (Red), 2: AI (Yellow).
    pub board: [[u8; ROWS]; COLS],
    /// Current column index where the drop cursor is hovering.
    pub cursor_col: usize,
    /// Active player index (1 for player, 2 for AI).
    pub current_player: u8,
    /// Identifies the winner (None: ongoing, Some(1): player, Some(2): AI, Some(0): draw).
    pub winner: Option<u8>,
    /// Game over condition flag.
    pub is_over: bool,
    /// LCG seed for AI column choices when no blocking moves are available.
    pub rng_seed: u32,
}

impl Connect4Game {
    /// Creates and configures a new Connect 4 session.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::connect4::Connect4Game;
    /// let game = Connect4Game::new();
    /// assert_eq!(game.cursor_col, 3);
    /// assert_eq!(game.is_over, false);
    /// ```
    pub fn new() -> Self {
        let rng_seed = generate_random_seed();
        Self {
            board: [[0; ROWS]; COLS],
            cursor_col: 3,
            current_player: 1,
            winner: None,
            is_over: false,
            rng_seed,
        }
    }

    /// Verifies if the specified player connects four chips vertically, horizontally, or diagonally.
    ///
    /// # Behavior
    ///
    /// The win verification checks four separate axes:
    /// 1. **Horizontal**: Iterates every row and columns `0..=3`, matching cells at `(c, r)`, `(c+1, r)`, `(c+2, r)`, and `(c+3, r)`.
    /// 2. **Vertical**: Iterates every column and rows `0..=2`, matching cells at `(c, r)`, `(c, r+1)`, `(c, r+2)`, and `(c, r+3)`.
    /// 3. **Diagonal Descending**: Scans from top-left to bottom-right by looking ahead on columns `c+1..c+3` and rows `r+1..r+3`.
    /// 4. **Diagonal Ascending**: Scans from bottom-left to top-right by looking ahead on columns `c+1..c+3` and rows `r-1..r-3`.
    fn check_win(&self, player: u8) -> bool {
        // 1. Horizontal verification
        for r in 0..ROWS {
            for c in 0..COLS - 3 {
                if self.board[c][r] == player
                    && self.board[c + 1][r] == player
                    && self.board[c + 2][r] == player
                    && self.board[c + 3][r] == player
                {
                    return true;
                }
            }
        }

        // 2. Vertical verification
        for c in 0..COLS {
            for r in 0..ROWS - 3 {
                if self.board[c][r] == player
                    && self.board[c][r + 1] == player
                    && self.board[c][r + 2] == player
                    && self.board[c][r + 3] == player
                {
                    return true;
                }
            }
        }

        // 3. Diagonal descending verification
        for c in 0..COLS - 3 {
            for r in 0..ROWS - 3 {
                if self.board[c][r] == player
                    && self.board[c + 1][r + 1] == player
                    && self.board[c + 2][r + 2] == player
                    && self.board[c + 3][r + 3] == player
                {
                    return true;
                }
            }
        }

        // 4. Diagonal ascending verification
        for c in 0..COLS - 3 {
            for r in 3..ROWS {
                if self.board[c][r] == player
                    && self.board[c + 1][r - 1] == player
                    && self.board[c + 2][r - 2] == player
                    && self.board[c + 3][r - 3] == player
                {
                    return true;
                }
            }
        }

        false
    }

    /// Checks if all slots on the grid are occupied.
    fn is_full(&self) -> bool {
        for c in 0..COLS {
            if self.board[c][0] == 0 {
                return false;
            }
        }
        true
    }

    /// Attempts to drop a chip into the lowest empty row of the specified column.
    fn drop_chip(&mut self, col: usize, player: u8) -> Option<usize> {
        for r in (0..ROWS).rev() {
            if self.board[col][r] == 0 {
                self.board[col][r] = player;
                return Some(r);
            }
        }
        None
    }

    /// Executes the AI turn logic.
    ///
    /// # Behavior
    ///
    /// The AI decision-making operates as follows:
    /// 1. **Immediate Win Analysis**: Simulates a drop in every column. If any drop results in a win (`check_win(2) == true`),
    ///    that column is chosen and the turn is executed.
    /// 2. **Block Analysis**: Simulates a player drop in every column. If any drop results in a player win (`check_win(1) == true`),
    ///    the AI blocks that column.
    /// 3. **Random Fallback**: If no immediate win or block occurs, it chooses a valid non-full column at random
    ///    using the custom LCG RNG helper.
    fn make_ia_move(&mut self) {
        if self.is_over {
            return;
        }

        // 1. Check if AI can win this turn (in-place simulation with backtracking)
        for c in 0..COLS {
            if let Some(r) = self.drop_chip(c, 2) {
                if self.check_win(2) {
                    // Winning move found — keep the chip placed and return immediately
                    return;
                }
                // Undo the probe
                self.board[c][r] = 0;
            }
        }

        // 2. Check if player is about to win and block them (in-place simulation with backtracking)
        for c in 0..COLS {
            if let Some(r) = self.drop_chip(c, 1) {
                let would_win = self.check_win(1);
                // Undo the player probe
                self.board[c][r] = 0;
                if would_win {
                    // Block: place AI chip in the threatening column
                    self.drop_chip(c, 2);
                    return;
                }
            }
        }

        // 3. Fallback to random column placement
        let valid_cols: Vec<usize> = (0..COLS).filter(|&c| self.board[c][0] == 0).collect();

        if !valid_cols.is_empty() {
            let idx = next_random(&mut self.rng_seed, valid_cols.len() as i16) as usize;
            let chosen_col = valid_cols[idx];
            self.drop_chip(chosen_col, 2);
        }
    }
}

impl Default for Connect4Game {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for Connect4Game {
    fn update(&mut self) {
        if self.is_over {
            return;
        }

        if self.current_player == 2 {
            self.make_ia_move();

            if self.check_win(2) {
                self.winner = Some(2);
                self.is_over = true;
            } else if self.is_full() {
                self.winner = Some(0);
                self.is_over = true;
            } else {
                self.current_player = 1;
            }
        }
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over || self.current_player != 1 {
            return;
        }

        match key.code {
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                if self.cursor_col < COLS - 1 {
                    self.cursor_col += 1;
                }
            }
            KeyCode::Enter
            | KeyCode::Char(' ')
            | KeyCode::Down
            | KeyCode::Char('s')
            | KeyCode::Char('S')
                if self.drop_chip(self.cursor_col, 1).is_some() => {
                    if self.check_win(1) {
                        self.winner = Some(1);
                        self.is_over = true;
                    } else if self.is_full() {
                        self.winner = Some(0);
                        self.is_over = true;
                    } else {
                        self.current_player = 2;
                    }
                }
            _ => {}
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let required_width = 29;
        let required_height = 9;

        let game_area = Rect {
            x: area.x + (area.width.saturating_sub(required_width)) / 2,
            y: area.y + (area.height.saturating_sub(required_height)) / 2,
            width: required_width.min(area.width),
            height: required_height.min(area.height),
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Connect 4 ")
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Blue));

        frame.render_widget(block, game_area);

        if game_area.width < required_width || game_area.height < required_height {
            return;
        }

        let buffer = frame.buffer_mut();

        // 1. Draw indicator cursor on the top row
        let cx = game_area.x + 1 + (self.cursor_col * 4) as u16 + 1;
        let cy = game_area.y + 1;
        if self.current_player == 1 {
            if let Some(cell) = buffer.cell_mut((cx, cy)) {
                cell.set_symbol("▼").set_fg(Color::Red);
            }
        }

        // 2. Draw grid board and chips
        for r in 0..ROWS {
            let sy = game_area.y + 2 + r as u16;
            for c in 0..COLS {
                let sx = game_area.x + (c * 4) as u16;

                if let Some(cell) = buffer.cell_mut((sx, sy)) {
                    cell.set_symbol("│").set_fg(Color::Blue);
                }
                if let Some(cell) = buffer.cell_mut((sx + 4, sy)) {
                    cell.set_symbol("│").set_fg(Color::Blue);
                }

                let chip = self.board[c][r];
                if chip > 0 {
                    let chip_x = sx + 2;
                    let symbol = "●";
                    let color = if chip == 1 { Color::Red } else { Color::Yellow };
                    if let Some(cell) = buffer.cell_mut((chip_x, sy)) {
                        cell.set_symbol(symbol).set_fg(color);
                    }
                }
            }
        }

        // 3. Game Over floating banner overlay
        if self.is_over {
            let banner_width = 24;
            let banner_height = 5;
            let bx = game_area.x + (game_area.width.saturating_sub(banner_width)) / 2;
            let by = game_area.y + (game_area.height.saturating_sub(banner_height)) / 2;
            let banner_area = Rect {
                x: bx,
                y: by,
                width: banner_width,
                height: banner_height,
            };

            let win_text = match self.winner {
                Some(1) => "You Win!",
                Some(2) => "AI Wins!",
                Some(0) => "Draw!",
                _ => "",
            };

            let text = vec![
                Line::from(Span::styled(
                    win_text,
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "[Esc] return to menu",
                    Style::default().fg(Color::DarkGray),
                )),
            ];

            let banner_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green))
                .style(Style::default().bg(Color::Black));

            let paragraph = Paragraph::new(text)
                .block(banner_block)
                .alignment(Alignment::Center);

            frame.render_widget(Clear, banner_area);
            frame.render_widget(paragraph, banner_area);
        }
    }
}

/// Generates an initial seed from the current system time for the LCG.
///
/// Deterministic, dependency-free Linear Congruential Generator (LCG) implemented
/// to ensure zero external crate dependencies, optimizing binary size and compilation speed.
fn generate_random_seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(42)
}

/// Outputs a pseudo-random value in `[0, limit)` using LCG arithmetic.
///
/// Deterministic, dependency-free Linear Congruential Generator (LCG) implemented
/// to ensure zero external crate dependencies, optimizing binary size and compilation speed.
fn next_random(seed: &mut u32, limit: i16) -> i16 {
    if limit <= 0 {
        return 0;
    }
    *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    ((*seed / 65536) % limit as u32) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drop_chip() {
        let mut game = Connect4Game::new();
        // Drop first chip in column 2 (Player 1)
        let r1 = game.drop_chip(2, 1);
        assert_eq!(r1, Some(5)); // Lowest row is 5
        assert_eq!(game.board[2][5], 1);

        // Drop second chip in column 2 (Player 2)
        let r2 = game.drop_chip(2, 2);
        assert_eq!(r2, Some(4)); // Next row up is 4
        assert_eq!(game.board[2][4], 2);
    }

    #[test]
    fn test_horizontal_win() {
        let mut game = Connect4Game::new();
        // Place 4 chips horizontally in row 5
        game.board[0][5] = 1;
        game.board[1][5] = 1;
        game.board[2][5] = 1;
        game.board[3][5] = 1;

        assert!(game.check_win(1));
        assert!(!game.check_win(2));
    }
}
