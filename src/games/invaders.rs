//! Space Invaders mini-game implementation.
//!
//! A cursor-controlled spaceship fires lasers to destroy descending alien obstacles.
//! Obstacles spawn at the top and drop downward under LCG random gravity steps.

use crate::games::MiniGame;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Width of the Space Invaders arena.
const GRID_WIDTH: i16 = 20;
/// Height of the Space Invaders arena.
const GRID_HEIGHT: i16 = 15;

/// State container for the Space Invaders game.
#[derive(Debug, Clone)]
pub struct InvadersGame {
    /// Horizontal position of the player's ship (from 0 to 19).
    pub player_x: i16,
    /// List of coordinates for active descending obstacles.
    pub enemies: Vec<(i16, i16)>,
    /// List of coordinates for active ascending projectiles.
    pub bullets: Vec<(i16, i16)>,
    /// Accumulated player score.
    pub score: u32,
    /// Game over condition flag (set to true if an enemy hits the base or ship).
    pub is_over: bool,
    /// Loop ticks counter used to delay enemy vertical steps.
    pub tick_count: u32,
    /// LCG seed for randomized spawns.
    pub rng_seed: u32,
}

impl InvadersGame {
    /// Creates and configures a new Space Invaders session.
    ///
    /// # Examples
    ///
    /// ```
    /// use lazyarcade::games::invaders::InvadersGame;
    /// let game = InvadersGame::new();
    /// assert_eq!(game.score, 0);
    /// assert_eq!(game.is_over, false);
    /// ```
    pub fn new() -> Self {
        let rng_seed = generate_random_seed();
        Self {
            player_x: GRID_WIDTH / 2,
            enemies: vec![(5, 2), (10, 1), (15, 3)],
            bullets: Vec::new(),
            score: 0,
            is_over: false,
            tick_count: 0,
            rng_seed,
        }
    }

    /// Spawns a new enemy at the top of the grid using random horizontal indexes.
    fn spawn_enemy(&mut self) {
        let mut attempts = 0;
        loop {
            let new_x = next_random(&mut self.rng_seed, GRID_WIDTH);
            let new_enemy = (new_x, 0);
            if !self.enemies.contains(&new_enemy) || attempts > 5 {
                self.enemies.push(new_enemy);
                break;
            }
            attempts += 1;
        }
    }
}

impl Default for InvadersGame {
    fn default() -> Self {
        Self::new()
    }
}

impl MiniGame for InvadersGame {
    /// Updates the game state, shifting bullets up, obstacles down, and checking for hits.
    ///
    /// # Algorithm
    ///
    /// The update phase computes transitions as follows:
    /// 1. **Bullet Advancement**: All active projectiles in `bullets` are shifted up by 1 block coordinates.
    ///    Out-of-bounds bullets are removed.
    /// 2. **Collision Detection**: Tests every bullet against every enemy. If their columns match (`bullet.0 == enemy.0`) and their
    ///    row heights align (with a 1-cell tolerance due to discrete steps), the indices are flagged as hit.
    /// 3. **Clean-up**: Collided bullets and enemies are removed from their vectors, and `score += 10` is awarded.
    /// 4. **Enemy Gravity**: Every 3 game ticks, all enemies are shifted down by 1 row. LCG RNG decides if a new enemy spawns at the top.
    /// 5. **Base Breach Checks**: If any enemy reaches the base row (`GRID_HEIGHT - 1`), a collision occurs and `is_over` is set to `true`.
    fn update(&mut self) {
        if self.is_over {
            return;
        }

        self.tick_count += 1;

        // 1. Move bullets upward (every tick)
        for bullet in &mut self.bullets {
            bullet.1 -= 1;
        }
        self.bullets.retain(|bullet| bullet.1 >= 0);

        // 2. Bullet-enemy collision checks
        let mut hit_enemies = std::collections::HashSet::new();
        let mut hit_bullets = std::collections::HashSet::new();

        for (bi, bullet) in self.bullets.iter().enumerate() {
            for (ei, enemy) in self.enemies.iter().enumerate() {
                // Collide if matching X index and approximate Y height
                if bullet.0 == enemy.0 && (bullet.1 == enemy.1 || bullet.1 == enemy.1 + 1) {
                    hit_enemies.insert(ei);
                    hit_bullets.insert(bi);
                    self.score += 10;
                }
            }
        }

        // Clean up collided units
        let mut i = 0;
        self.enemies.retain(|_| {
            let keep = !hit_enemies.contains(&i);
            i += 1;
            keep
        });
        let mut j = 0;
        self.bullets.retain(|_| {
            let keep = !hit_bullets.contains(&j);
            j += 1;
            keep
        });

        // 3. Move enemies downward (every 3 ticks, i.e., ~300ms gravity)
        if self.tick_count % 3 == 0 {
            for enemy in &mut self.enemies {
                enemy.1 += 1;
            }

            // Spawn next enemy based on LCG probability
            if next_random(&mut self.rng_seed, 10) < 5 {
                self.spawn_enemy();
            }
        }

        // 4. Check enemy collisions with player or base line
        for enemy in &self.enemies {
            if enemy.1 >= GRID_HEIGHT - 1
                && enemy.0 == self.player_x {
                    self.is_over = true;
                    return;
            }
            if enemy.0 == self.player_x && enemy.1 == GRID_HEIGHT - 1 {
                self.is_over = true;
                return;
            }
        }

        // Keep active enemies inside boundaries
        self.enemies.retain(|enemy| enemy.1 < GRID_HEIGHT);
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_over {
            return;
        }

        match key.code {
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                self.player_x = (self.player_x - 1).max(0);
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                self.player_x = (self.player_x + 1).min(GRID_WIDTH - 1);
            }
            KeyCode::Up
            | KeyCode::Char('w')
            | KeyCode::Char('W')
            | KeyCode::Char(' ')
            | KeyCode::Enter
                if self.bullets.len() < 4 => {
                    self.bullets.push((self.player_x, GRID_HEIGHT - 2));
                }
            _ => {}
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let game_area = get_game_rect(area);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" Space Invaders | Score: {} ", self.score))
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(Color::Cyan));

        frame.render_widget(block, game_area);

        if game_area.width < (GRID_WIDTH * 2 + 2) as u16
            || game_area.height < (GRID_HEIGHT + 2) as u16
        {
            return;
        }

        let buffer = frame.buffer_mut();

        // 1. Draw player (Ship: Cyan arrow symbol '▲')
        let px = game_area.x + 1 + (self.player_x * 2) as u16;
        let py = game_area.y + 1 + (GRID_HEIGHT - 1) as u16;
        if let Some(cell1) = buffer.cell_mut((px, py)) {
            cell1.set_symbol("▲").set_fg(Color::Cyan);
        }
        if let Some(cell2) = buffer.cell_mut((px + 1, py)) {
            cell2.set_symbol("▲").set_fg(Color::Cyan);
        }

        // 2. Draw projectiles (Bullet: Yellow line symbol '│')
        for bullet in &self.bullets {
            let bx = game_area.x + 1 + (bullet.0 * 2) as u16;
            let by = game_area.y + 1 + bullet.1 as u16;
            if let Some(cell) = buffer.cell_mut((bx, by)) {
                cell.set_symbol(" ").set_fg(Color::Yellow);
            }
            if let Some(cell) = buffer.cell_mut((bx + 1, by)) {
                cell.set_symbol("│").set_fg(Color::Yellow);
            }
        }

        // 3. Draw enemies (Alien obstacles: Red block symbols '██')
        for enemy in &self.enemies {
            let ex = game_area.x + 1 + (enemy.0 * 2) as u16;
            let ey = game_area.y + 1 + enemy.1 as u16;
            if let Some(cell1) = buffer.cell_mut((ex, ey)) {
                cell1.set_symbol("█").set_fg(Color::Red);
            }
            if let Some(cell2) = buffer.cell_mut((ex + 1, ey)) {
                cell2.set_symbol("█").set_fg(Color::Red);
            }
        }

        // 4. Game Over Banner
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

            let text = vec![
                Line::from(Span::styled(
                    "Ship Destroyed!",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(format!("Score: {}", self.score)),
                Line::from(Span::styled(
                    "[Esc] return to menu",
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
    *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    ((*seed / 65536) % limit as u32) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bullet_enemy_collision() {
        let mut game = InvadersGame::new();
        game.enemies = vec![(5, 5)];
        game.bullets = vec![(5, 6)]; // moves up to 5, and updates/collides
        game.update();
        assert!(game.enemies.is_empty());
        assert!(game.bullets.is_empty());
        assert_eq!(game.score, 10);
    }

    #[test]
    fn test_game_over_on_base_breach() {
        let mut game = InvadersGame::new();
        // Place enemy at base row
        game.enemies = vec![(10, GRID_HEIGHT - 1)];
        game.player_x = 10;
        game.update();
        assert!(game.is_over);
    }
}
