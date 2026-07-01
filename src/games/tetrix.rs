//! Classic Tetris (Tetrix) game implementation.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the playable Tetris board.
const GRID_WIDTH: i16 = 10;
/// Height of the playable Tetris board.
const GRID_HEIGHT: i16 = 20;

/// Standard Tetromino shape identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    /// Long straight piece (Cyan).
    I,
    /// Square block piece (Yellow).
    O,
    /// T-shape piece (Magenta).
    T,
    /// S-shape zig-zag piece (Green).
    S,
    /// Z-shape zig-zag piece (Red).
    Z,
    /// J-shape corner piece (Blue).
    J,
    /// L-shape corner piece (Orange).
    L,
}

/// A Tetromino representation containing local coordinate offsets and block color.
#[derive(Debug, Clone)]
pub struct Piece {
    /// Active shape identifier.
    pub shape_type: PieceType,
    /// List of offset tuples representing the blocks of this piece.
    pub coords: Vec<(i16, i16)>,
    /// Color used to render this piece.
    pub color: Color,
}

impl Piece {
    /// Generates a new Piece using default offsets and color based on type.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::tetrix::{Piece, PieceType};
    /// let piece = Piece::new(PieceType::O);
    /// assert_eq!(piece.coords.len(), 4);
    /// ```
    pub fn new(shape_type: PieceType) -> Self {
        let (coords, color) = match shape_type {
            PieceType::I => (vec![(-1, 0), (0, 0), (1, 0), (2, 0)], Color::Cyan),
            PieceType::O => (vec![(0, 0), (1, 0), (0, 1), (1, 1)], Color::Yellow),
            PieceType::T => (vec![(-1, 0), (0, 0), (1, 0), (0, 1)], Color::Magenta),
            PieceType::S => (vec![(0, 0), (1, 0), (-1, 1), (0, 1)], Color::Green),
            PieceType::Z => (vec![(-1, 0), (0, 0), (0, 1), (1, 1)], Color::Red),
            PieceType::J => (vec![(-1, 0), (0, 0), (1, 0), (-1, 1)], Color::Blue),
            PieceType::L => (
                vec![(-1, 0), (0, 0), (1, 0), (1, 1)],
                Color::Rgb(255, 165, 0),
            ),
        };
        Self {
            shape_type,
            coords,
            color,
        }
    }

    /// Rotates the piece coordinates 90 degrees clockwise.
    ///
    /// # Behavior
    ///
    /// The rotation algorithm functions as follows:
    /// - If the piece is of type `PieceType::O`, it immediately returns a copy of itself because squares
    ///   remain symmetrical and do not change coordinates during rotations.
    /// - For all other pieces, each coordinate `(x, y)` in `coords` is mapped to its rotated equivalent
    ///   `(-y, x)`. This represents a standard 90-degree 2D rotation matrix multiplication.
    pub fn rotate(&self) -> Self {
        if self.shape_type == PieceType::O {
            return self.clone(); // O piece remains identical on rotation
        }
        let new_coords = self.coords.iter().map(|&(rx, ry)| (-ry, rx)).collect();

        Self {
            shape_type: self.shape_type,
            coords: new_coords,
            color: self.color,
        }
    }
}

/// The state container for the Tetrix game.
#[derive(Debug, Clone)]
pub struct TetrixGame {
    /// Play field containing optionally colored locked blocks.
    pub grid: [[Option<Color>; GRID_HEIGHT as usize]; GRID_WIDTH as usize],
    /// Currently dropping tetromino piece.
    pub current_piece: Piece,
    /// Absolute grid coordinate offset of the active piece.
    pub current_pos: (i16, i16),
    /// Accumulative player score.
    pub score: u32,
    /// End state flag.
    pub is_over: bool,
    /// Game ticks tracker to trigger downward step gravity.
    pub tick_count: u32,
    /// Seed for random next piece generation.
    pub rng_seed: u32,
}

impl TetrixGame {
    /// Creates and configures a new TetrixGame instance.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::tetrix::TetrixGame;
    /// let game = TetrixGame::new();
    /// assert_eq!(game.is_over, false);
    /// assert_eq!(game.score, 0);
    /// ```
    pub fn new() -> Self {
        let mut rng_seed = generate_random_seed();
        let first_type = random_piece_type(&mut rng_seed);
        let current_piece = Piece::new(first_type);
        let current_pos = (4, 0);

        Self {
            grid: [[None; GRID_HEIGHT as usize]; GRID_WIDTH as usize],
            current_piece,
            current_pos,
            score: 0,
            is_over: false,
            tick_count: 0,
            rng_seed,
        }
    }

    /// Checks if placing the given piece at the offset coordinate causes grid collision.
    fn check_collision(&self, piece: &Piece, pos: (i16, i16)) -> bool {
        for &(rx, ry) in &piece.coords {
            let gx = pos.0 + rx;
            let gy = pos.1 + ry;

            if !(0..GRID_WIDTH).contains(&gx) {
                return true;
            }
            if gy >= GRID_HEIGHT {
                return true;
            }
            if gy >= 0 && self.grid[gx as usize][gy as usize].is_some() {
                return true;
            }
        }
        false
    }

    /// Drops the active piece to its lowest non-colliding coordinate instantly.
    fn hard_drop(&mut self) {
        if self.is_over {
            return;
        }
        let mut temp_y = self.current_pos.1;
        while !self.check_collision(&self.current_piece, (self.current_pos.0, temp_y + 1)) {
            temp_y += 1;
        }
        self.current_pos.1 = temp_y;
        self.lock_piece();
    }

    /// Embeds the active piece into the static grid, clears full lines, and spawns the next piece.
    fn lock_piece(&mut self) {
        for &(rx, ry) in &self.current_piece.coords {
            let gx = self.current_pos.0 + rx;
            let gy = self.current_pos.1 + ry;
            if (0..GRID_WIDTH).contains(&gx) && (0..GRID_HEIGHT).contains(&gy) {
                self.grid[gx as usize][gy as usize] = Some(self.current_piece.color);
            }
        }

        self.clear_lines();

        let next_type = random_piece_type(&mut self.rng_seed);
        self.current_piece = Piece::new(next_type);
        self.current_pos = (4, 0);

        if self.check_collision(&self.current_piece, self.current_pos) {
            self.is_over = true;
        }
    }

    /// Checks and removes complete rows, shifting columns down and awarding score.
    fn clear_lines(&mut self) {
        let mut lines_cleared = 0;
        let mut y = GRID_HEIGHT - 1;

        while y >= 0 {
            let mut is_full = true;
            for x in 0..GRID_WIDTH {
                if self.grid[x as usize][y as usize].is_none() {
                    is_full = false;
                    break;
                }
            }

            if is_full {
                lines_cleared += 1;
                for src_y in (1..=y).rev() {
                    for x in 0..GRID_WIDTH {
                        self.grid[x as usize][src_y as usize] =
                            self.grid[x as usize][(src_y - 1) as usize];
                    }
                }
                for x in 0..GRID_WIDTH {
                    self.grid[x as usize][0] = None;
                }
            } else {
                if y == 0 {
                    break;
                }
                y -= 1;
            }
        }

        if lines_cleared > 0 {
            self.score += match lines_cleared {
                1 => 100,
                2 => 300,
                3 => 500,
                4 => 800,
                _ => 1000,
            };
        }
    }
}

impl Default for TetrixGame {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for TetrixGame {
    fn update(&mut self) {
        if self.is_over {
            return;
        }

        self.tick_count += 1;
        if self.tick_count >= 5 {
            self.tick_count = 0;
            let next_pos = (self.current_pos.0, self.current_pos.1 + 1);
            if !self.check_collision(&self.current_piece, next_pos) {
                self.current_pos.1 += 1;
            } else {
                self.lock_piece();
            }
        }
    }

    /// Processes keyboard controls for piece sliding, rotations, and drop actions.
    ///
    /// # Behavior
    ///
    /// When the player triggers a rotation (Up Arrow / 'W'):
    /// 1. Computes the rotated piece offsets using `self.current_piece.rotate()`.
    /// 2. If the rotated coordinates fit directly at `self.current_pos` without collision, the rotation is locked.
    /// 3. If a collision occurs (e.g. against the side walls), the input handler executes a **Wall Kick** search,
    ///    testing alternative offset coordinates `x - 1`, `x + 1`, `x - 2`, and `x + 2`.
    /// 4. The first non-colliding wall kick coordinate is assigned as the new piece center. If all fail, the rotation is cancelled.
    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over {
            return;
        }

        match key.code {
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                let next_pos = (self.current_pos.0 - 1, self.current_pos.1);
                if !self.check_collision(&self.current_piece, next_pos) {
                    self.current_pos = next_pos;
                }
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                let next_pos = (self.current_pos.0 + 1, self.current_pos.1);
                if !self.check_collision(&self.current_piece, next_pos) {
                    self.current_pos = next_pos;
                }
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                let next_pos = (self.current_pos.0, self.current_pos.1 + 1);
                if !self.check_collision(&self.current_piece, next_pos) {
                    self.current_pos = next_pos;
                    self.tick_count = 0;
                } else {
                    self.lock_piece();
                }
            }
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                let rotated = self.current_piece.rotate();
                if !self.check_collision(&rotated, self.current_pos) {
                    self.current_piece = rotated;
                } else {
                    for kick in &[-1, 1, -2, 2] {
                        let kick_pos = (self.current_pos.0 + kick, self.current_pos.1);
                        if !self.check_collision(&rotated, kick_pos) {
                            self.current_pos = kick_pos;
                            self.current_piece = rotated;
                            break;
                        }
                    }
                }
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                self.hard_drop();
            }
            _ => {}
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let board_rect = get_board_rect(area);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" Tetrix | Score: {} ", self.score))
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Yellow));

        frame.render_widget(block, board_rect);

        if board_rect.width < (GRID_WIDTH * 2 + 2) as u16
            || board_rect.height < (GRID_HEIGHT + 2) as u16
        {
            return;
        }

        let buffer = frame.buffer_mut();

        // 1. Draw static grid blocks
        for x in 0..GRID_WIDTH {
            for y in 0..GRID_HEIGHT {
                if let Some(color) = self.grid[x as usize][y as usize] {
                    let sx = board_rect.x + 1 + (x * 2) as u16;
                    let sy = board_rect.y + 1 + y as u16;
                    if let Some(cell1) = buffer.cell_mut((sx, sy)) {
                        cell1.set_symbol("█").set_fg(color);
                    }
                    if let Some(cell2) = buffer.cell_mut((sx + 1, sy)) {
                        cell2.set_symbol("█").set_fg(color);
                    }
                }
            }
        }

        // 2. Draw active piece blocks
        for &(rx, ry) in &self.current_piece.coords {
            let gx = self.current_pos.0 + rx;
            let gy = self.current_pos.1 + ry;
            if (0..GRID_WIDTH).contains(&gx) && (0..GRID_HEIGHT).contains(&gy) {
                let sx = board_rect.x + 1 + (gx * 2) as u16;
                let sy = board_rect.y + 1 + gy as u16;
                if let Some(cell1) = buffer.cell_mut((sx, sy)) {
                    cell1.set_symbol("█").set_fg(self.current_piece.color);
                }
                if let Some(cell2) = buffer.cell_mut((sx + 1, sy)) {
                    cell2.set_symbol("█").set_fg(self.current_piece.color);
                }
            }
        }

        // 3. Draw Game Over floating panel
        if self.is_over {
            let banner_width = 18;
            let banner_height = 5;
            let bx = board_rect.x + (board_rect.width.saturating_sub(banner_width)) / 2;
            let by = board_rect.y + (board_rect.height.saturating_sub(banner_height)) / 2;
            let banner_area = Rect {
                x: bx,
                y: by,
                width: banner_width,
                height: banner_height,
            };

            let text = vec![
                Line::from(Span::styled(
                    "GAME OVER",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(format!("Score: {}", self.score)),
                Line::from(Span::styled(
                    "[Esc] quit",
                    Style::default().fg(Color::DarkGray),
                )),
            ];

            let banner_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Red))
                .style(Style::default().bg(Color::Black));

            let paragraph = Paragraph::new(text)
                .block(banner_block)
                .alignment(Alignment::Center);

            frame.render_widget(Clear, banner_area);
            frame.render_widget(paragraph, banner_area);
        }
    }
}

/// Helper to center the fixed Tetris game area.
fn get_board_rect(area: Rect) -> Rect {
    let required_width = (GRID_WIDTH * 2 + 2) as u16;
    let required_height = (GRID_HEIGHT + 2) as u16;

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

/// Generates system duration based LCG seed.
fn generate_random_seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(42)
}

/// Outputs a random PieceType using LCG operations.
fn random_piece_type(seed: &mut u32) -> PieceType {
    *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    match (*seed / 65536) % 7 {
        0 => PieceType::I,
        1 => PieceType::O,
        2 => PieceType::T,
        3 => PieceType::S,
        4 => PieceType::Z,
        5 => PieceType::J,
        _ => PieceType::L,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_rotation() {
        let piece = Piece::new(PieceType::T);
        // Initial local coords: [(-1, 0), (0, 0), (1, 0), (0, 1)]
        let rotated = piece.rotate();
        // Clockwise mapping: (x, y) -> (-y, x)
        // (-1, 0) -> (0, -1)
        // (0, 0) -> (0, 0)
        // (1, 0) -> (0, 1)
        // (0, 1) -> (-1, 0)
        let expected = vec![(0, -1), (0, 0), (0, 1), (-1, 0)];
        assert_eq!(rotated.coords, expected);
    }

    #[test]
    fn test_clear_lines() {
        let mut game = TetrixGame::new();
        // Fill row 19 completely
        for x in 0..GRID_WIDTH {
            game.grid[x as usize][19] = Some(Color::Red);
        }
        // Place one block in row 18
        game.grid[5][18] = Some(Color::Blue);

        game.clear_lines();

        // Row 19 cleared, row 18 block shifted down to 19
        assert_eq!(game.grid[5][19], Some(Color::Blue));
        assert_eq!(game.grid[5][18], None);
        assert!(game.score > 0);
    }
}
