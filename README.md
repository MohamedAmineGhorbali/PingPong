# Ping Pong

A small windowed Pong game written in Rust. Play against a beatable CPU opponent; first to five points wins.

## Run

```sh
cargo run
```

- `W` / `S` or the arrow keys: move your paddle
- `Enter`: start a new match after the game ends
- `Esc`: quit

The game uses [Macroquad](https://macroquad.rs/) as its only direct dependency for the window, drawing, and keyboard input.

## Screenshots

![Ping Pong gameplay](screenshots/ping-pong-gameplay.png)

![Ping Pong victory screen](screenshots/ping-pong-victory.png)
