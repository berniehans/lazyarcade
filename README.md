# LazyArcade 🎮

[![Rust](https://img.shields.io/badge/rust-2024%2B-orange.svg?style=flat-square)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](https://opensource.org/licenses/MIT)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue.svg?style=flat-square)](#)

🌐 *English · [Español](README.es.md)*

A high-performance, modular retro arcade cabinet terminal application (TUI) built in Rust. It utilizes `ratatui` for screen buffer rendering and `crossterm` for non-blocking key event mapping. All source code comments, documentation, and user interfaces are standardized in English.

---

## Table of Contents
1. [Introduction](#introduction)
2. [Software Architecture](#software-architecture)
3. [Game Catalog & Controls](#game-catalog--controls)
4. [Requirements & Installation](#requirements--installation)
5. [System Controls & Terminal Guard](#system-controls--terminal-guard)

---

### Introduction
**LazyArcade** is a terminal-based multi-game cabinet designed to run directly in your console. Built entirely in Rust, it delivers a smooth, low-latency gaming experience by combining `ratatui`'s buffer drawing engine with `crossterm`'s non-blocking input handling. The project aims to prove that complex, interactive retro games can run efficiently inside any modern terminal emulator with zero desktop graphics dependencies.

---

### Software Architecture

```mermaid
graph TD
    Main[main.rs Game Loop] -->|Poll Events 100ms| Input[Input Manager]
    Main -->|Tick elapsed| Update[App/Games Update]
    Main -->|Draw Frame| Render[UI Render Engine]
    Update --> App[App State Machine]
    App -->|Delegate| Games[MiniGame Trait Implementations]
    Render --> UI[UI Layout Router]
    UI -->|Render Active Game| Games
```

* **The `MiniGame` Trait**: The core game engine is highly modular. Every minigame implements the `MiniGame` trait, enforcing three lifecycle methods:
  * `fn update(&mut self)` - Update internal logic every tick (~100ms).
  * `fn handle_input(&mut self, key: KeyEvent)` - Intercept keyboard events.
  * `fn render(&self, frame: &mut Frame, area: Rect)` - Draw the game grid cell-by-cell.
  This trait-driven abstraction allows adding new minigames dynamically without rewriting the central App state router.
* **Double Buffering Rendering**: The engine renders using a double-buffer technique managed by `ratatui`. By computing diffs between frames and modifying only updated cells, the TUI completely avoids screen flickering.
* **Aspect Ratio Compensation**: Standard terminal cells are taller than they are wide. To achieve square pixels suitable for games, the renderer maps each logical coordinate to double characters (e.g., `██`) horizontally.
* **LCG RNG (No External Dependencies)**: Games use a custom Linear Congruential Generator (LCG) seeded with Unix system time to manage all random events (food spawning, mines distribution, obstacles placing) in a fast, lightweight, and deterministic manner.

---

### Game Catalog & Controls

#### 1. Snake Game 🐍
A classic arcade snake game where you steer a growing snake to eat red apples while avoiding boundaries and your own body.
* **Controls**:
  * `Up` / `W`: Move Up
  * `Down` / `S`: Move Down
  * `Left` / `A`: Move Left
  * `Right` / `D`: Move Right
  * `Q`: Instantly trigger Game Over (self-destruct)

#### 2. Tetrix Game 🧱
A complete terminal implementation of Tetris featuring tetromino pieces, gravity drop rates, rotation wall kicks, line clearing, and high-scores.
* **Controls**:
  * `Left` / `A`: Shift Left
  * `Right` / `D`: Shift Right
  * `Down` / `S`: Soft Drop
  * `Up` / `W`: Rotate Piece (with simple Wall Kick support)
  * `Space` / `Enter`: Hard Drop (instant drop to bottom)

#### 3. Space Invaders 🚀
Defend your base at the bottom against waves of descending alien obstacles spawning from the top.
* **Controls**:
  * `Left` / `A`: Shift Left
  * `Right` / `D`: Shift Right
  * `Space` / `Enter` / `W`: Fire Projectiles (maximum of 4 active lasers on screen)

#### 4. Classic Pong 🏓
A classic 1-player Pong match against a smart AI. The AI moves horizontally tracking the ball with adaptive reaction delays to make matches challenging yet winnable.
* **Controls**:
  * `Up` / `W`: Slide Paddle Up
  * `Down` / `S`: Slide Paddle Down
  * **Win Condition**: First player to score 5 points wins.

#### 5. Connect 4 🔴
The popular 7x6 board game where you take turns dropping tokens. Play against a tactical AI that tries to connect four chips while blocking your winning lines.
* **Controls**:
  * `Left` / `A`: Shift Cursor Left
  * `Right` / `D`: Shift Cursor Right
  * `Space` / `Enter` / `Down` / `S`: Drop Chip
  * **Winning Paths**: 4 consecutive chips vertically, horizontally, or diagonally.

#### 6. Minesweeper 💣
A 10x10 board with 15 hidden mines. Use flags to mark dangers and reveal secure zones.
* **Controls**:
  * `Arrows` / `WASD`: Move Selection Cursor
  * `Space` / `Enter`: Reveal Cell (triggers a recursive *Flood Fill* expansion on empty areas)
  * `F` / `B`: Toggle Flag (`⚑`)
  * **Win Condition**: Reveal all safe (non-mine) cells.

---

### Requirements & Installation

You need a modern installation of **Rust** and **Cargo**.

1. Clone or download the repository:
   ```bash
   cd lazyarcade
   ```

2. Build and run in release mode:
   ```bash
   cargo run --release
   ```

3. (Optional) Compile optimized binary:
   ```bash
   cargo build --release
   ```
   The executable will be located in `target/release/lazyarcade`.

---

### System Controls & Terminal Guard

* **Global Navigation**:
  * `Up` / `Down` Arrows: Navigate cyclically through the Main Menu options.
  * `Enter`: Choose a game or proceed from welcome screens.
  * `Esc`: Instantly terminate the active game and return to the main menu.
* **Terminal Guard (RAII Guard)**:
  Operating directly in terminal raw mode changes console inputs and captures keys. To prevent leaving the terminal in a broken state upon panic, the application wraps setup in a `TerminalGuard` implementing `Drop`. If the game crashes, raw mode is disabled, the alternate screen exited, and the cursor restored automatically.
