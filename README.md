# Chess Visualizer
Open source chess program devised to create a psuedo heat map of a chess board with color representation of attack and defense values of each square. Green represents white, red represents black, and yellow square are under tension. The greener/redder the square, the more control white/black has over it.

[More Info](http://tlee753.com/chess-visualizer/)

### Quickstart
1. Install Rust: [rustup.rs](https://rustup.rs)
2. `cargo run --release`

Open a `.pgn` file or a folder of them (examples live in `example-games`); the other games in that folder are listed in the sidebar. Step through a game to see the heatmap change move by move. **Screenshot** (or `S`) saves just the board as a PNG next to the executable. `cargo test` runs the analysis and PGN tests.

### Demo
![Chess Visualizer showing AlphaZero vs. Stockfish, move 45](demo/program.png)

Fischer's "Game of the Century" (Byrne vs. Fischer, 1956), middlegame and final position:

<p>
  <img src="demo/game-of-the-century-ply-34.png" width="400" alt="Middlegame heatmap">
  <img src="demo/game-of-the-century-ply-82.png" width="400" alt="Final position heatmap">
</p>

### Long Term Vision
I really hope that far more mainstream chess programs will implement the ideas I have presented on this project within their chess platforms. This is really just a feature I was keen to explore and happened to have the programming know how to try it out. Long term it will be hard to maintain as an individual and therefore I hope the merits of teaching chess visually will be realized.

### Repository Layout
- `src` : the Rust/[iced](https://iced.rs) application
    - `analysis.rs` : square-control heatmap
    - `pgn.rs` : PGN reader (main line of the first game)
    - `main.rs` : UI
    - `style.rs` : light/dark themes matching tlee753.com
    - `pieces` : SVG piece artwork
    - `lexend.ttf` : UI font
- `example-games` : example `.pgn` games
- `demo` : screenshots used in this README

The original Java/JavaFX version lives on the `java` branch.

### Release Binaries
Each build produces a single self-contained executable to upload to a GitHub release. Bump `version` in `Cargo.toml` first; the About dialog reads it.

#### Windows (cross-compiled from macOS)
Needs the Windows target and the MinGW-w64 toolchain (`rustup target add x86_64-pc-windows-gnu`, `brew install mingw-w64`):
```bash
cargo build --target x86_64-pc-windows-gnu --release
```
Upload `target/x86_64-pc-windows-gnu/release/chess-visualizer.exe`.

#### macOS (Apple Silicon, built on a Mac)
```bash
cargo build --release
cd target/release && zip chess-visualizer-macos-arm64.zip chess-visualizer
```
Upload `target/release/chess-visualizer-macos-arm64.zip`; zipping keeps the executable bit. The binary isn't signed, so macOS blocks it on first launch: right-click it and choose **Open**, or allow it under System Settings → Privacy & Security.

#### Linux (x86_64, built on Linux)
Needs a C toolchain and the Wayland/keyboard headers (Debian/Ubuntu: `sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev`):
```bash
cargo build --release
tar -czf chess-visualizer-linux-x86_64.tar.gz -C target/release chess-visualizer
```
Upload `chess-visualizer-linux-x86_64.tar.gz`. It runs on Wayland; the file dialogs use the desktop's portal (`xdg-desktop-portal`, standard on GNOME and KDE). Building on an older distro makes the binary run on more systems.

### Credits
- Piece artwork by Colin M.L. Burnett ("cburnett"), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), via [lichess](https://github.com/lichess-org/lila)
- [Lexend](https://www.lexend.com) font, [SIL Open Font License 1.1](https://openfontlicense.org)

### TODO
- [ ] Clickable move list
- [ ] Highlight the last move (outline its squares)
- [ ] Notation arrows and highlighting
- [ ] Tension-only heatmap view
- [ ] Toggle pieces on/off
- [ ] Piece mobility analytic (total piece movement over a game)
- [ ] Movable pieces
