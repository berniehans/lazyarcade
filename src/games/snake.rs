//! Classic Snake Game implementation.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the playable snake game grid coordinates.
const GRID_WIDTH: i16 = 20;
/// Height of the playable snake game grid coordinates.
const GRID_HEIGHT: i16 = 15;

/// Directions the snake can face or move towards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// Core state container for the Snake game.
#[derive(Debug, Clone)]
pub struct SnakeGame {
    /// List of segments of the snake, head being segment at index 0.
    pub snake: Vec<(i16, i16)>,
    /// Active movement direction.
    pub direction: Direction,
    /// Pending direction change for the next game tick.
    pub next_direction: Direction,
    /// Position coordinates of the active food.
    pub food: (i16, i16),
    /// Current game score.
    pub score: u32,
    /// Identifies whether collision occurred and game is over.
    pub is_over: bool,
    /// Congruential generator seed for food positioning.
    pub rng_seed: u32,
}

impl SnakeGame {
    /// Creates and initializes a new SnakeGame session.
    pub fn new() -> Self {
        let mut rng_seed = generate_random_seed();
        let snake = vec![(10, 7), (9, 7), (8, 7)];
        let direction = Direction::Right;
        let next_direction = Direction::Right;

        let mut food = (
            next_random(&mut rng_seed, GRID_WIDTH),
            next_random(&mut rng_seed, GRID_HEIGHT),
        );
        while snake.contains(&food) {
            food = (
                next_random(&mut rng_seed, GRID_WIDTH),
                next_random(&mut rng_seed, GRID_HEIGHT),
            );
        }

        Self {
            snake,
            direction,
            next_direction,
            food,
            score: 0,
            is_over: false,
            rng_seed,
        }
    }

    /// Spawns food at a safe random coordinate not occupied by the snake.
    fn spawn_food(&mut self) {
        loop {
            let new_food = (
                next_random(&mut self.rng_seed, GRID_WIDTH),
                next_random(&mut self.rng_seed, GRID_HEIGHT),
            );
            if !self.snake.contains(&new_food) {
                self.food = new_food;
                break;
            }
        }
    }
}

impl Default for SnakeGame {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for SnakeGame {
    fn update(&mut self) {
        if self.is_over {
            return;
        }

        // Apply input direction change
        self.direction = self.next_direction;

        // Predict new head position
        let head = self.snake[0];
        let new_head = match self.direction {
            Direction::Up => (head.0, head.1 - 1),
            Direction::Down => (head.0, head.1 + 1),
            Direction::Left => (head.0 - 1, head.1),
            Direction::Right => (head.0 + 1, head.1),
        };

        // Check boundary collisions
        if new_head.0 < 0 || new_head.0 >= GRID_WIDTH || new_head.1 < 0 || new_head.1 >= GRID_HEIGHT
        {
            self.is_over = true;
            return;
        }

        // Check self body collisions
        if self.snake.contains(&new_head) {
            self.is_over = true;
            return;
        }

        // Insert new head coordinates
        self.snake.insert(0, new_head);

        // Consume food or step forward
        if new_head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.snake.pop();
        }
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over {
            return;
        }

        let dir = match key.code {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => Some(Direction::Up),
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => Some(Direction::Down),
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => Some(Direction::Left),
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => Some(Direction::Right),
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                self.is_over = true;
                None
            }
            _ => None,
        };

        if let Some(new_dir) = dir {
            // Prevent 180-degree instant suicide turns
            let is_opposite = matches!(
                (self.direction, new_dir),
                (Direction::Up, Direction::Down)
                    | (Direction::Down, Direction::Up)
                    | (Direction::Left, Direction::Right)
                    | (Direction::Right, Direction::Left)
            );

            if !is_opposite {
                self.next_direction = new_dir;
            }
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let game_area = get_game_rect(area);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" Snake Game | Score: {} ", self.score))
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Green));

        frame.render_widget(block, game_area);

        if game_area.width < (GRID_WIDTH * 2 + 2) as u16
            || game_area.height < (GRID_HEIGHT + 2) as u16
        {
            return;
        }

        let buffer = frame.buffer_mut();

        // 1. Draw Food (bright red, double width cells)
        let fx = game_area.x + 1 + (self.food.0 * 2) as u16;
        let fy = game_area.y + 1 + self.food.1 as u16;
        if let Some(cell1) = buffer.cell_mut((fx, fy)) {
            cell1.set_symbol("█").set_fg(Color::Red);
        }
        if let Some(cell2) = buffer.cell_mut((fx + 1, fy)) {
            cell2.set_symbol("█").set_fg(Color::Red);
        }

        // 2. Draw Snake segments
        for (i, segment) in self.snake.iter().enumerate() {
            let sx = game_area.x + 1 + (segment.0 * 2) as u16;
            let sy = game_area.y + 1 + segment.1 as u16;

            let color = if i == 0 { Color::Cyan } else { Color::Green };

            if let Some(cell1) = buffer.cell_mut((sx, sy)) {
                cell1.set_symbol("█").set_fg(color);
            }
            if let Some(cell2) = buffer.cell_mut((sx + 1, sy)) {
                cell2.set_symbol("█").set_fg(color);
            }
        }

        // 3. Draw Game Over popup
        if self.is_over {
            let banner_width = 30;
            let banner_height = 5;
            let bx = game_area.x + (game_area.width.saturating_sub(banner_width)) / 2;
            let by = game_area.y + (game_area.height.saturating_sub(banner_height)) / 2;
            let banner_area = Rect {
                x: bx,
                y: by,
                width: banner_width,
                height: banner_height,
            };

            let text = vec![
                Line::from(Span::styled(
                    "☠ GAME OVER ☠",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(format!("Final Score: {}", self.score)),
                Line::from(Span::styled(
                    "Press [Esc] to return to the menu",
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

/// Center and lock coordinate rects to fit the fixed 20x15 game boundaries.
fn get_game_rect(area: Rect) -> Rect {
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

/// Seed value initializer based on duration since epoch.
fn generate_random_seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(42)
}

/// Sequential pseudo-random LCG provider.
fn next_random(seed: &mut u32, limit: i16) -> i16 {
    *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    ((*seed / 65536) % limit as u32) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_movement() {
        let mut game = SnakeGame::new();
        game.snake = vec![(10, 7), (9, 7), (8, 7)];
        game.direction = Direction::Right;
        game.next_direction = Direction::Up;
        game.update();
        assert_eq!(game.snake[0], (10, 6));
    }

    #[test]
    fn test_snake_collision_wall() {
        let mut game = SnakeGame::new();
        game.snake = vec![(0, 7), (1, 7)];
        game.direction = Direction::Left;
        game.next_direction = Direction::Left;
        game.update();
        assert!(game.is_over);

        let mut game_right = SnakeGame::new();
        game_right.snake = vec![(GRID_WIDTH - 1, 7)];
        game_right.direction = Direction::Right;
        game_right.next_direction = Direction::Right;
        game_right.update();
        assert!(game_right.is_over);
    }
}
