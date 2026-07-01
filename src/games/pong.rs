//! Classic Pong game implementation.
//!
//! Simulates ball coordinate physics using floating-point coordinates and implements
//! reflection physics where bounce angles vary depending on the distance from the paddle center.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the Pong game field area.
const GRID_WIDTH: i16 = 30;
/// Height of the Pong game field area.
const GRID_HEIGHT: i16 = 15;

/// State container for the Pong game.
#[derive(Debug, Clone)]
pub struct PongGame {
    /// Vertical coordinate of the player's left paddle (top cell, height is 3).
    pub left_y: i16,
    /// Vertical coordinate of the AI's right paddle (top cell, height is 3).
    pub right_y: i16,
    /// Floating-point X coordinate of the ball.
    pub ball_x: f32,
    /// Floating-point Y coordinate of the ball.
    pub ball_y: f32,
    /// Velocity vector X component of the ball.
    pub dx: f32,
    /// Velocity vector Y component of the ball.
    pub dy: f32,
    /// Player score counter.
    pub player_score: u32,
    /// AI score counter.
    pub ia_score: u32,
    /// Game over condition flag (set to true if a player reaches 5 points).
    pub is_over: bool,
    /// Loop ticks counter used to throttle AI updates.
    pub tick_count: u32,
}

impl PongGame {
    /// Creates and configures a new PongGame session.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::pong::PongGame;
    /// let game = PongGame::new();
    /// assert_eq!(game.player_score, 0);
    /// assert_eq!(game.ia_score, 0);
    /// ```
    pub fn new() -> Self {
        Self {
            left_y: 6,
            right_y: 6,
            ball_x: 15.0,
            ball_y: 7.0,
            dx: -1.0,
            dy: 0.2,
            player_score: 0,
            ia_score: 0,
            is_over: false,
            tick_count: 0,
        }
    }

    /// Resets the ball to the center of the board with a horizontal impulse direction.
    fn reset_ball(&mut self, next_dx: f32) {
        self.ball_x = 15.0;
        self.ball_y = 7.0;
        self.dx = next_dx;
        self.dy = 0.2;
    }
}

impl Default for PongGame {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for PongGame {
    /// Updates the physics steps and AI tracking logic.
    ///
    /// # Algorithm
    ///
    /// The update routine proceeds through the following calculations:
    /// 1. **Position Step**: Integrates position coordinates: `x += dx`, `y += dy`.
    /// 2. **Wall Bounce**: If the ball crosses top or bottom boundaries, the vertical vector component is inverted (`dy = -dy`).
    /// 3. **Left Paddle Collision**: Checks if the ball is moving left (`dx < 0.0`) and crosses `x = 2.0`. If its Y position falls within
    ///    `[left_y - 0.5, left_y + 3.5]`, a bounce occurs. The new Y speed is set to `(ball_y - center) * 0.4`, applying spin.
    /// 4. **Right Paddle Collision**: Checks similar conditions at `x = 27.0` against the AI paddle coordinates.
    /// 5. **AI Tracking**: Throttled to execute once every 2 ticks to simulate reaction delay. Shifts the paddle Y position towards the ball Y.
    /// 6. **Out-of-Bounds Detection**: If the ball goes beyond X boundaries, score is awarded and the ball resets.
    fn update(&mut self) {
        if self.is_over {
            return;
        }

        self.tick_count += 1;

        // 1. Update ball coordinates
        self.ball_x += self.dx;
        self.ball_y += self.dy;

        // 2. Bounce against top and bottom borders
        if self.ball_y <= 0.0 {
            self.ball_y = 0.0;
            self.dy = -self.dy;
        } else if self.ball_y >= (GRID_HEIGHT - 1) as f32 {
            self.ball_y = (GRID_HEIGHT - 1) as f32;
            self.dy = -self.dy;
        }

        // 3. Collision with player's left paddle (x = 1 to 2)
        if self.dx < 0.0 && self.ball_x <= 2.0 && self.ball_x >= 1.0 {
            let top = self.left_y as f32;
            let bottom = (self.left_y + 3) as f32;
            if self.ball_y >= top - 0.5 && self.ball_y <= bottom + 0.5 {
                self.dx = -self.dx;
                self.ball_x = 2.0;
                // Calculate bounce angle variation based on vertical hit height
                self.dy = (self.ball_y - (top + 1.0)) * 0.4;
            }
        }

        // 4. Collision with AI's right paddle (x = 27 to 28)
        if self.dx > 0.0 && self.ball_x >= 27.0 && self.ball_x <= 28.0 {
            let top = self.right_y as f32;
            let bottom = (self.right_y + 3) as f32;
            if self.ball_y >= top - 0.5 && self.ball_y <= bottom + 0.5 {
                self.dx = -self.dx;
                self.ball_x = 27.0;
                // Calculate bounce angle variation based on vertical hit height
                self.dy = (self.ball_y - (top + 1.0)) * 0.4;
            }
        }

        // 5. Smart AI tracking logic (throttled every 2 ticks to keep game winnable)
        if self.tick_count % 2 == 0 {
            let paddle_center = self.right_y + 1;
            if (self.ball_y as i16) > paddle_center {
                self.right_y = (self.right_y + 1).min(GRID_HEIGHT - 3);
            } else if (self.ball_y as i16) < paddle_center {
                self.right_y = (self.right_y - 1).max(0);
            }
        }

        // 6. Score check
        if self.ball_x < 0.0 {
            self.ia_score += 1;
            if self.ia_score >= 5 {
                self.is_over = true;
            } else {
                self.reset_ball(1.0);
            }
        } else if self.ball_x >= GRID_WIDTH as f32 {
            self.player_score += 1;
            if self.player_score >= 5 {
                self.is_over = true;
            } else {
                self.reset_ball(-1.0);
            }
        }
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over {
            return;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                self.left_y = (self.left_y - 1).max(0);
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                self.left_y = (self.left_y + 1).min(GRID_HEIGHT - 3);
            }
            _ => {}
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let game_area = get_game_rect(area);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " Pong | {} vs {} ",
                self.player_score, self.ia_score
            ))
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Magenta));

        frame.render_widget(block, game_area);

        if game_area.width < (GRID_WIDTH * 2 + 2) as u16
            || game_area.height < (GRID_HEIGHT + 2) as u16
        {
            return;
        }

        let buffer = frame.buffer_mut();

        // 1. Draw Player paddle (Green block column)
        for i in 0..3 {
            let sx = game_area.x + 1 + 2_u16;
            let sy = game_area.y + 1 + (self.left_y + i) as u16;
            if let Some(cell1) = buffer.cell_mut((sx, sy)) {
                cell1.set_symbol("█").set_fg(Color::Green);
            }
            if let Some(cell2) = buffer.cell_mut((sx + 1, sy)) {
                cell2.set_symbol("█").set_fg(Color::Green);
            }
        }

        // 2. Draw AI paddle (Red block column)
        for i in 0..3 {
            let sx = game_area.x + 1 + (28 * 2) as u16;
            let sy = game_area.y + 1 + (self.right_y + i) as u16;
            if let Some(cell1) = buffer.cell_mut((sx, sy)) {
                cell1.set_symbol("█").set_fg(Color::Red);
            }
            if let Some(cell2) = buffer.cell_mut((sx + 1, sy)) {
                cell2.set_symbol("█").set_fg(Color::Red);
            }
        }

        // 3. Draw dashed net line
        for y in 0..GRID_HEIGHT {
            if y % 2 == 0 {
                let sx = game_area.x + 1 + (15 * 2) as u16;
                let sy = game_area.y + 1 + y as u16;
                if let Some(cell) = buffer.cell_mut((sx, sy)) {
                    cell.set_symbol("│").set_fg(Color::DarkGray);
                }
            }
        }

        // 4. Draw ball (White circle symbol '●')
        let bx = game_area.x + 1 + (self.ball_x as i16 * 2) as u16;
        let by = game_area.y + 1 + self.ball_y as u16;
        if let Some(cell) = buffer.cell_mut((bx, by)) {
            cell.set_symbol("●").set_fg(Color::White);
        }

        // 5. Game Over floating banner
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

            let winner_text = if self.player_score >= 5 {
                "You Win!"
            } else {
                "AI Wins!"
            };

            let text = vec![
                Line::from(Span::styled(
                    winner_text,
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(format!("Score: {} - {}", self.player_score, self.ia_score)),
                Line::from(Span::styled(
                    "[Esc] return to menu",
                    Style::default().fg(Color::DarkGray),
                )),
            ];

            let banner_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ball_bounce_top_bottom() {
        let mut game = PongGame::new();
        // Force top boundary collision
        game.ball_y = 0.0;
        game.dy = -1.0;
        game.update();
        assert!(game.dy > 0.0);

        // Force bottom boundary collision
        game.ball_y = (GRID_HEIGHT - 1) as f32;
        game.dy = 1.0;
        game.update();
        assert!(game.dy < 0.0);
    }

    #[test]
    fn test_score_increment() {
        let mut game = PongGame::new();
        // Force out-of-bounds left (AI scores)
        game.ball_x = -1.0;
        game.dx = -1.0;
        game.update();
        assert_eq!(game.ia_score, 1);
        assert_eq!(game.ball_x, 15.0); // Reset back to center
    }
}
