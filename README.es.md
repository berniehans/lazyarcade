# LazyArcade 🎮

[![Rust](https://img.shields.io/badge/rust-2024%2B-orange.svg?style=flat-square)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](https://opensource.org/licenses/MIT)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue.svg?style=flat-square)](#)

🌐 *[English](README.md) · Español*

Un emulador multijuegos retro de alto rendimiento para terminal (TUI) construido en Rust. Utiliza `ratatui` para el renderizado del búfer de pantalla y `crossterm` para el mapeo no bloqueante de eventos de teclado.

---

## Índice
1. [Introducción](#introducción)
2. [Arquitectura de Software](#arquitectura-de-software)
3. [Catálogo de Juegos y Controles](#catálogo-de-juegos-y-controles)
4. [Requisitos e Instalación](#requisitos-e-instalación)
5. [Controles del Sistema y Terminal Guard](#controles-del-sistema-y-terminal-guard)

---

### Introducción
**LazyArcade** es un emulador multijuegos para terminal diseñado para ejecutarse directamente en la consola. Escrito en Rust, ofrece una experiencia de juego fluida y con baja latencia al integrar el motor gráfico de dibujo en búfer de `ratatui` con el mapeador de eventos de teclado no bloqueante de `crossterm`. El proyecto demuestra que es factible ejecutar minijuegos interactivos de consola sin dependencias gráficas de escritorio. Todos los comentarios del código fuente y de la interfaz están estandarizados en inglés como base.

---

### Arquitectura de Software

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

* **El Trait `MiniGame`**: El motor del arcade está diseñado de manera modular. Cada juego implementa el trait `MiniGame`, cumpliendo tres métodos de ciclo de vida:
  * `fn update(&mut self)` - Actualiza la física y lógica en cada tick (~100ms).
  * `fn handle_input(&mut self, key: KeyEvent)` - Captura e interpreta eventos de teclado.
  * `fn render(&self, frame: &mut Frame, area: Rect)` - Dibuja el tablero en pantalla celda por celda.
  Esta abstracción modular permite la adición de juegos sin alterar la máquina de estados de la aplicación principal.
* **Doble Búfer (Double Buffering)**: Para evitar el molesto parpadeo (*flickering*) en la consola, `ratatui` calcula la diferencia entre fotogramas y actualiza en pantalla únicamente las celdas cuyos caracteres o estilos han cambiado.
* **Compensación de Relación de Aspecto**: Dado que los caracteres del terminal son rectangulares (más altos que anchos), el motor gráfico mapea cada coordenada lógica del juego en dos columnas de caracteres (ej: `██`) para mantener proporciones cuadradas adecuadas.
* **LCG RNG Integrado**: Los minijuegos utilizan un Generador Congruencial Lineal (LCG) propio inicializado con el reloj del procesador para generar eventos aleatorios de forma determinista, rápida y libre de dependencias externas.

---

### Catálogo de Juegos y Controles

#### 1. Snake Game 🐍
El clásico juego de la serpiente. Muévete por el tablero consumiendo manzanas rojas para crecer, cuidando no chocar con las paredes o contigo mismo.
* **Controles**:
  * `Flecha Arriba` / `W`: Mover Arriba
  * `Flecha Abajo` / `S`: Mover Abajo
  * `Flecha Izquierda` / `A`: Mover Izquierda
  * `Flecha Derecha` / `D`: Mover Derecha
  * `Q`: Forzar Game Over instantáneo (autodestrucción)

#### 2. Tetrix Game 🧱
Implementación de Tetris en consola. Incluye las siete piezas clásicas, gravedad por ticks, rotación con Wall Kicks básicos, caída rápida y limpieza de líneas completas.
* **Controles**:
  * `Flecha Izquierda` / `A`: Mover Izquierda
  * `Flecha Derecha` / `D`: Mover Derecha
  * `Flecha Abajo` / `S`: Caída Suave ( Soft Drop )
  * `Flecha Arriba` / `W`: Rotar Pieza (con soporte para Wall Kick)
  * `Espacio` / `Enter`: Caída Rápida ( Hard Drop )

#### 3. Space Invaders 🚀
Controla una nave en la fila inferior y destruye los obstáculos enemigos que descienden en oleadas aleatorias desde el borde superior.
* **Controles**:
  * `Flecha Izquierda` / `A`: Mover Nave a la Izquierda
  * `Flecha Derecha` / `D`: Mover Nave a la Derecha
  * `Espacio` / `Enter` / `W`: Disparar Láser (límite de 4 proyectiles simultáneos)

#### 4. Classic Pong 🏓
Ping-Pong para un jugador contra una IA. La IA sigue la pelota con una velocidad de reacción calibrada para ofrecer un desafío entretenido pero superable.
* **Controles**:
  * `Flecha Arriba` / `W`: Desplazar Paleta Izquierda Arriba
  * `Flecha Abajo` / `S`: Desplazar Paleta Izquierda Abajo
  * **Puntuación**: Partida al primero en anotar 5 puntos.

#### 5. Connect 4 🔴
El célebre juego de mesa de 7 columnas por 6 filas. Enfréntate a una IA que calculará sus movimientos para ganar o bloquear tus combinaciones de fichas.
* **Controles**:
  * `Flecha Izquierda` / `A`: Mover Cursor a la Izquierda
  * `Flecha Derecha` / `D`: Mover Cursor a la Derecha
  * `Espacio` / `Enter` / `Flecha Abajo` / `S`: Soltar Ficha
  * **Gane**: Alinear 4 fichas consecutivas de forma horizontal, vertical o diagonal.

#### 6. Minesweeper 💣
Tablero de 10x10 con 15 minas ocultas. Usa banderas para señalar los peligros y despeja el terreno seguro.
* **Controles**:
  * `Flechas` / `WASD`: Mover Cursor de Selección
  * `Espacio` / `Enter`: Revelar Casilla (desencadena una expansión por inundación recursiva si no hay minas alrededor)
  * `F` / `B`: Colocar o quitar bandera (`⚑`)
  * **Victoria**: Revelar la totalidad de casillas libres de minas.

---

### Requisitos e Instalación

Es necesario disponer de la suite de desarrollo moderna de **Rust** y **Cargo**.

1. Ingresar a la carpeta del proyecto:
   ```bash
   cd lazyarcade
   ```

2. Compilar y ejecutar la aplicación:
   ```bash
   cargo run --release
   ```

3. (Opcional) Compilar el ejecutable optimizado:
   ```bash
   cargo build --release
   ```
   El binario ejecutable se encontrará en `target/release/lazyarcade`.

---

### Controles del Sistema y Terminal Guard

* **Interacción del Sistema**:
  * `Flechas Arriba / Abajo`: Desplazamiento cíclico por las 7 opciones del Menú Principal.
  * `Enter`: Seleccionar juego / Avanzar pantallas de bienvenida.
  * `Esc`: Interrumpe de inmediato cualquier partida en curso y regresa de forma segura al Menú Principal.
* **Terminal Guard (RAII)**:
  La manipulación de la consola en modo Raw cambia la conducta habitual de entrada de la terminal. Para garantizar la seguridad del entorno de consola ante pánicos o salidas imprevistas, se utiliza una estructura `TerminalGuard` con la implementación del trait `Drop`. Al destruirse el objeto (incluso en caso de `panic!`), se desactiva el modo raw, se abandona la pantalla alterna y se muestra de nuevo el cursor.
