# RustBall

A tribute to the classic **DX-Ball** brick breaker, written entirely in Rust.
50 levels, powerups, lasers, multi-ball, explosive bricks and a saved high-score table.

**RustBall is a Linux-first game.** It is developed and tested on Linux (Fedora, GNOME),
and everything below assumes a Linux desktop. Other platforms are not a goal right now.

## Features

- **50 levels** across 20 layouts (pyramids, hearts, castles, hourglasses, meteor showers...),
  getting steadily harder: faster ball, narrower paddle, more tough, steel and explosive bricks.
- **Powerups** that fall from broken bricks:

  | Capsule | Effect | | Capsule | Effect |
  |---|---|---|---|---|
  | **E** | Expand paddle | | **-** | Shrink paddle (bad) |
  | **M** | Multi-ball | | **>** | Fast ball (bad) |
  | **S** | Slow ball | | **X** | Death (bad) |
  | **L** | Laser | | **+** | Extra life |
  | **F** | Fireball (burns through bricks) | | **C** | Catch (ball sticks to paddle) |
  | **B** | Barrier (one-time floor shield) | | | |

- **Brick types:** normal, tough (2-3 hits), steel (indestructible) and explosive (chain reactions).
- Mouse lock, full screen, synthesized sound effects, and a persistent top-10 score table.

## Download and run

### Option 1: prebuilt binary (x86_64 Linux)

1. Download `rustball-linux-x86_64.tar.gz` from the
   [latest release](https://github.com/SolarynDev/rustball/releases/latest).
2. Extract and run it:

   ```bash
   tar xzf rustball-linux-x86_64.tar.gz
   cd rustball-linux-x86_64
   ./rustball
   ```

The binary is built on a recent Fedora, so it needs a fairly new glibc. If it fails with a
`GLIBC_2.xx not found` error, use Option 2 instead.

### Option 2: build from source

You need a recent stable Rust toolchain and a C linker (`gcc`).

```bash
# Install Rust if you don't have it
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Fedora: sudo dnf install gcc      Debian/Ubuntu: sudo apt install build-essential
git clone https://github.com/SolarynDev/rustball.git
cd rustball
cargo run --release
```

To start on a later level, pass its number: `cargo run --release -- 25`.

### Runtime requirements

The game opens an X11/OpenGL window (it runs under Wayland through XWayland). These libraries
are loaded at runtime and are installed on practically every desktop Linux system:

| | Fedora | Debian / Ubuntu |
|---|---|---|
| X11 and input | `libX11 libXi` | `libx11-6 libxi6` |
| OpenGL | `mesa-libGL` | `libgl1` |

**Sound** is optional. RustBall plays its effects through whichever of `paplay`, `pw-play`
or `aplay` is on your `PATH` (PipeWire/PulseAudio systems have one by default). With none
installed the game simply runs silently. Press **M** to mute.

## Controls

| Input | Action |
|---|---|
| Mouse | Move paddle (the cursor is locked to the window while playing) |
| Left / Right or A / D | Move paddle with the keyboard |
| Click or Space | Launch ball, hold to fire the laser |
| P or Esc | Pause (this also releases the mouse) |
| F, F11 or Alt+Enter | Toggle full screen |
| M | Mute / unmute |
| H or Tab (title screen) | View high scores |
| Q (pause menu) | End the current game |
| Esc or Q (title screen) | Quit |

## High scores

When a game ends with a top-10 score you are asked for a name. Scores are saved to
`~/.local/share/rustball/highscores.txt` (or `$XDG_DATA_HOME/rustball/`). Delete that file
to reset the table. Generated sound files are cached in `~/.cache/rustball/sfx/`.

## Troubleshooting

- **No window, or an OpenGL error:** make sure Mesa/GPU drivers are installed and `libGL` is present.
- **No sound:** check that `paplay`, `pw-play` or `aplay` exists (`which paplay`), and that M hasn't muted the game.
- **Mouse stuck in the window:** press Esc to pause, which releases it.

## Development

```bash
cargo test            # level generation, high scores, sound synthesis
cargo run --release
```

Source layout: `src/main.rs` (game loop, physics, drawing), `src/levels.rs` (the 50 levels),
`src/sound.rs` (synthesized effects), `src/scores.rs` (high scores).
Built with [macroquad](https://macroquad.rs/).

## License

MIT, see [LICENSE](LICENSE).
