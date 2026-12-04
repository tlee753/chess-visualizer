# Chess Visualizer
Open source chess program devised to create a psuedo heat map of a chess board with color representation of attack and defense values of each square. Green represents white, red represents black, and yellow square are under tension. The greener/redder the square, the more control white/black has over it.

[More Info](http://tlee753.com/chess-visualizer/)

### Quickstart
1. Install Rust: [rustup.rs](https://rustup.rs)
2. `cargo run --release`

Open a `.pgn` file (examples live in `example-games`) and step through it to see the heatmap change move by move. **Screenshot** (or `S`) saves just the board as a PNG next to the executable. `cargo test` runs the analysis and PGN tests.

### Demo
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

The original Java/JavaFX version lives on the `master` branch.

### Windows Cross Compilation
Needs the Windows target and the MinGW-w64 toolchain (`rustup target add x86_64-pc-windows-gnu`, `brew install mingw-w64`):
```bash
cargo build --target x86_64-pc-windows-gnu --release
```

### Credits
- Piece artwork by Colin M.L. Burnett ("cburnett"), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), via [lichess](https://github.com/lichess-org/lila)
- [Lexend](https://www.lexend.com) font, [SIL Open Font License 1.1](https://openfontlicense.org)

### TODO
- [x] about/instruction pop up boxes
- [x] neutral tension squares in yellow
- [x] svg pieces :) & image views
- [x] logo
- [x] error detection with FEN strings
- [x] score 
- [x] further analytics
- [x] .pgn imports
- [x] keyboard navigation
- [x] file chooser
- [x] white and black toggle heatmap
- [x] dark mode
- [ ] small scale game database
- [ ] moveable piece implementation
- [ ] valid position checking
- [ ] highlighted fen strings (clickable to position)
- [ ] toggle piece view
- [ ] total piece mobility (sum of piece movement throughout game) analytic
- [ ] only show tension squares view
- [ ] notepad text show game moves (clickable view)
- [ ] highlight last piece movement (outline square)
- [ ] notation arrows/highlighting
