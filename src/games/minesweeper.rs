//! Minesweeper game implementation.
//!
//! Features a cursor-based navigation board, safety flag placements,
//! automatic zero-mines adjacent cell expansion, and direct mine distribution on startup.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the Minesweeper game grid board.
pub const BOARD_WIDTH: i16 = 10;
/// Height of the Minesweeper game grid board.
pub const BOARD_HEIGHT: i16 = 10;
/// Quantity of hidden mines placed on initialization.
pub const NUM_MINES: usize = 15;

/// Represents a single cell on the Minesweeper grid board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// True if the cell contains a hidden explosive mine.
    pub is_mine: bool,
    /// True if the player has successfully revealed this cell.
    pub is_revealed: bool,
    /// True if the cell is flagged as a safety danger. Flagged cells cannot be revealed until unflagged.
    pub is_flagged: bool,
    /// Count of adjacent neighbor cells (out of 8 directions) that contain mines.
    pub neighbor_mines: u8,
}

impl Cell {
    /// Generates a default closed cell with zero neighbors and no mine.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::minesweeper::Cell;
    /// let cell = Cell::new();
    /// assert_eq!(cell.is_mine, false);
    /// assert_eq!(cell.is_revealed, false);
    /// ```
    pub fn new() -> Self {
        Self {
            is_mine: false,
            is_revealed: false,
            is_flagged: false,
            neighbor_mines: 0,
        }
    }
}

/// State container for the Minesweeper game.
#[derive(Debug, Clone)]
pub struct MinesweeperGame {
    /// Coordinate map storing all board cells.
    pub board: [[Cell; BOARD_HEIGHT as usize]; BOARD_WIDTH as usize],
    /// Active selector cursor position (x, y).
    pub cursor: (i16, i16),
    /// Game over condition flag (set to true if a mine explodes).
    pub is_over: bool,
    /// Victory condition flag (set to true if all safe cells are revealed).
    pub has_won: bool,
    /// LCG seed for randomized mine distribution.
    #[allow(dead_code)]
    pub rng_seed: u32,
}

impl MinesweeperGame {
    /// Creates and configures a new Minesweeper session, placing mines immediately.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::minesweeper::MinesweeperGame;
    /// let game = MinesweeperGame::new();
    /// assert_eq!(game.is_over, false);
    /// assert_eq!(game.has_won, false);
    /// ```
    pub fn new() -> Self {
        let mut rng_seed = generate_random_seed();
        let mut board = [[Cell::new(); BOARD_HEIGHT as usize]; BOARD_WIDTH as usize];

        // Place exactly NUM_MINES random mines in the grid
        let mut mines_placed = 0;
        while mines_placed < NUM_MINES {
            let rx = next_random(&mut rng_seed, BOARD_WIDTH) as usize;
            let ry = next_random(&mut rng_seed, BOARD_HEIGHT) as usize;

            if !board[rx][ry].is_mine {
                board[rx][ry].is_mine = true;
                mines_placed += 1;
            }
        }

        // Calculate adjacent neighbor mine counts for each cell
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                if board[x][y].is_mine {
                    continue;
                }

                let mut count = 0;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        let nx = x as i16 + dx;
                        let ny = y as i16 + dy;
                        if (0..BOARD_WIDTH).contains(&nx) && (0..BOARD_HEIGHT).contains(&ny)
                            && board[nx as usize][ny as usize].is_mine {
                                count += 1;
                        }
                    }
                }
                board[x][y].neighbor_mines = count;
            }
        }

        Self {
            board,
            cursor: (BOARD_WIDTH / 2, BOARD_HEIGHT / 2),
            is_over: false,
            has_won: false,
            rng_seed,
        }
    }

    /// Recursively opens cells starting from target position (Flood Fill).
    ///
    /// # Algorithm
    ///
    /// The cell opening logic operates as follows:
    /// 1. Out-of-bounds coords (less than 0 or exceeding board width/height) are immediately discarded.
    /// 2. If the cell is already revealed or has been flagged by the player, return early.
    /// 3. Mark the current cell as revealed (`is_revealed = true`).
    /// 4. If the cell contains a mine, set `is_over = true` (game over), reveal all other mines, and exit.
    /// 5. If the cell has zero adjacent mines (`neighbor_mines == 0`), perform recursive steps to automatically
    ///    trigger `reveal_cell` on all 8 neighboring coordinates.
    fn reveal_cell(&mut self, x: i16, y: i16) {
        if !(0..BOARD_WIDTH).contains(&x) || !(0..BOARD_HEIGHT).contains(&y) {
            return;
        }

        let cell = &mut self.board[x as usize][y as usize];
        if cell.is_revealed || cell.is_flagged {
            return;
        }

        cell.is_revealed = true;

        if cell.is_mine {
            self.is_over = true;
            self.has_won = false;
            self.reveal_all_mines();
            return;
        }

        if cell.neighbor_mines == 0 {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if dx != 0 || dy != 0 {
                        self.reveal_cell(x + dx, y + dy);
                    }
                }
            }
        }
    }

    /// Unveils all mines on the board (called upon game over).
    fn reveal_all_mines(&mut self) {
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                if self.board[x][y].is_mine {
                    self.board[x][y].is_revealed = true;
                }
            }
        }
    }

    /// Verifies if all non-mine cells have been revealed.
    fn check_victory(&self) -> bool {
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                let cell = &self.board[x][y];
                if !cell.is_mine && !cell.is_revealed {
                    return false;
                }
            }
        }
        true
    }
}

impl Default for MinesweeperGame {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for MinesweeperGame {
    fn update(&mut self) {
        if !self.is_over && !self.has_won
            && self.check_victory() {
                self.has_won = true;
                self.is_over = true;
        }
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over || self.has_won {
            return;
        }

        match key.code {
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                self.cursor.0 = (self.cursor.0 - 1).max(0);
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                self.cursor.0 = (self.cursor.0 + 1).min(BOARD_WIDTH - 1);
            }
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                self.cursor.1 = (self.cursor.1 - 1).max(0);
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                self.cursor.1 = (self.cursor.1 + 1).min(BOARD_HEIGHT - 1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.reveal_cell(self.cursor.0, self.cursor.1);
                if !self.is_over
                    && self.check_victory() {
                        self.has_won = true;
                        self.is_over = true;
                }
            }
            KeyCode::Char('f') | KeyCode::Char('F') | KeyCode::Char('b') | KeyCode::Char('B') => {
                let cell = &mut self.board[self.cursor.0 as usize][self.cursor.1 as usize];
                if !cell.is_revealed {
                    cell.is_flagged = !cell.is_flagged;
                }
            }
            _ => {}
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let game_area = get_game_rect(area);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Minesweeper ")
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Yellow));

        frame.render_widget(block, game_area);

        if game_area.width < (BOARD_WIDTH * 2 + 2) as u16
            || game_area.height < (BOARD_HEIGHT + 2) as u16
        {
            return;
        }

        let buffer = frame.buffer_mut();

        // Draw cells and cursor highlight
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                let cell = self.board[x][y];
                let sx = game_area.x + 1 + (x * 2) as u16;
                let sy = game_area.y + 1 + y as u16;

                let is_cursor = (x as i16) == self.cursor.0 && (y as i16) == self.cursor.1;

                let (sym_left, sym_right, style) = if cell.is_revealed {
                    if cell.is_mine {
                        ("💣", " ", Style::default().fg(Color::Red))
                    } else if cell.neighbor_mines == 0 {
                        (".", " ", Style::default().fg(Color::DarkGray))
                    } else {
                        let color = match cell.neighbor_mines {
                            1 => Color::Blue,
                            2 => Color::Green,
                            3 => Color::Red,
                            4 => Color::Magenta,
                            5 => Color::Yellow,
                            6 => Color::Cyan,
                            _ => Color::DarkGray,
                        };
                        let sym = match cell.neighbor_mines {
                            1 => "1",
                            2 => "2",
                            3 => "3",
                            4 => "4",
                            5 => "5",
                            6 => "6",
                            7 => "7",
                            _ => "8",
                        };
                        (
                            sym,
                            " ",
                            Style::default().fg(color).add_modifier(Modifier::BOLD),
                        )
                    }
                } else if cell.is_flagged {
                    (
                        "⚑",
                        " ",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    )
                } else {
                    ("■", " ", Style::default().fg(Color::Gray))
                };

                if let Some(c1) = buffer.cell_mut((sx, sy)) {
                    c1.set_symbol(sym_left);
                    c1.set_style(style);
                    if is_cursor {
                        c1.set_bg(Color::White).set_fg(Color::Black);
                    }
                }
                if let Some(c2) = buffer.cell_mut((sx + 1, sy)) {
                    c2.set_symbol(sym_right);
                    c2.set_style(style);
                    if is_cursor {
                        c2.set_bg(Color::White).set_fg(Color::Black);
                    }
                }
            }
        }

        // Float notification screen on game win/loss
        if self.is_over || self.has_won {
            let banner_width = 18;
            let banner_height = 5;
            let bx = game_area.x + (game_area.width.saturating_sub(banner_width)) / 2;
            let by = game_area.y + (game_area.height.saturating_sub(banner_height)) / 2;
            let banner_area = Rect {
                x: bx,
                y: by,
                width: banner_width,
                height: banner_height,
            };

            let win_text = if self.has_won {
                "YOU WIN!"
            } else {
                "GAME OVER"
            };
            let border_color = if self.has_won {
                Color::Green
            } else {
                Color::Red
            };

            let text = vec![
                Line::from(Span::styled(
                    win_text,
                    Style::default()
                        .fg(border_color)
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
                .border_style(Style::default().fg(border_color))
                .style(Style::default().bg(Color::Black));

            let paragraph = Paragraph::new(text)
                .block(banner_block)
                .alignment(Alignment::Center);

            frame.render_widget(Clear, banner_area);
            frame.render_widget(paragraph, banner_area);
        }
    }
}

/// Helper to center and square the playable area.
fn get_game_rect(area: Rect) -> Rect {
    let required_width = (BOARD_WIDTH * 2 + 2) as u16;
    let required_height = (BOARD_HEIGHT + 2) as u16;

    if area.width < required_width || area.height < required_height {
        return area;
    }

    let x = area.x + (area.width - required_width) / 2;
    let y = area.y + (area.height - required_height) / 2;

    Rect {
        x,
        y,
        width: required_width,
        height: required_height,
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
///
/// ```
/// use lazyarcade::games::minesweeper::BOARD_WIDTH;
/// // Generate a number from 0 to 9
/// let mut seed = 123456789u32;
/// let val = next_random(&mut seed, BOARD_WIDTH);
/// assert!(val >= 0 && val < BOARD_WIDTH);
/// ```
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
    fn test_reveal_mine_game_over() {
        let mut game = MinesweeperGame::new();
        // Force a mine at (3, 3)
        game.board[3][3] = Cell {
            is_mine: true,
            is_revealed: false,
            is_flagged: false,
            neighbor_mines: 0,
        };
        game.reveal_cell(3, 3);
        assert!(game.is_over);
        assert!(!game.has_won);
    }

    #[test]
    fn test_victory_condition() {
        let mut game = MinesweeperGame::new();
        // Reset all cells to non-mines
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                game.board[x][y] = Cell::new();
            }
        }
        // Force a single mine at (0, 0)
        game.board[0][0].is_mine = true;

        // Reveal all other cells (safe cells)
        for x in 0..BOARD_WIDTH as usize {
            for y in 0..BOARD_HEIGHT as usize {
                if !(x == 0 && y == 0) {
                    game.board[x][y].is_revealed = true;
                }
            }
        }

        assert!(game.check_victory());
    }
}
