//! Minimal PGN reader: walks the main line of the first game in a file.

use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{Board, CastlingMode, Chess, Position};

/// A game as the list of positions along its main line.
#[derive(Debug, Clone)]
pub struct Game {
    /// Player names from the `[White]` and `[Black]` tags, if present.
    pub white: Option<String>,
    pub black: Option<String>,
    positions: Vec<Chess>,
    cursor: usize,
}

impl Game {
    pub fn parse(pgn: &str) -> Result<Self, String> {
        let pgn = pgn.trim_start_matches('\u{feff}');
        let mut pos = start_position(pgn)?;
        let mut positions = vec![pos.clone()];

        for token in movetext_tokens(pgn) {
            let san = token.replace("0-0-0", "O-O-O").replace("0-0", "O-O");
            let ply = positions.len();
            let mv = SanPlus::from_ascii(san.as_bytes())
                .map_err(|e| format!("Bad move '{token}' (ply {ply}): {e}"))?
                .san
                .to_move(&pos)
                .map_err(|e| format!("Illegal move '{token}' (ply {ply}): {e}"))?;
            pos.play_unchecked(mv);
            positions.push(pos.clone());
        }

        Ok(Self {
            white: player(pgn, "White"),
            black: player(pgn, "Black"),
            positions,
            cursor: 0,
        })
    }

    /// The current position's pieces.
    pub fn board(&self) -> &Board {
        self.positions[self.cursor].board()
    }

    #[cfg(test)]
    pub fn fen(&self) -> String {
        use shakmaty::EnPassantMode;
        Fen::from_position(&self.positions[self.cursor], EnPassantMode::Legal).to_string()
    }

    pub fn restart(&mut self) {
        self.cursor = 0;
    }

    pub fn back(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn forward(&mut self) {
        self.cursor = (self.cursor + 1).min(self.positions.len() - 1);
    }

    pub fn end(&mut self) {
        self.cursor = self.positions.len() - 1;
    }

    /// (current ply, total plies)
    pub fn progress(&self) -> (usize, usize) {
        (self.cursor, self.positions.len() - 1)
    }
}

/// The value of the first `[name "..."]` tag.
fn tag(pgn: &str, name: &str) -> Option<String> {
    pgn.lines().map(str::trim).find_map(|line| {
        line.strip_prefix('[')?
            .strip_prefix(name)?
            .strip_prefix(' ')?
            .trim_end_matches(']')
            .trim()
            .strip_prefix('"')?
            .strip_suffix('"')
            .map(str::to_owned)
    })
}

/// A player's name, skipping the "?" placeholder for unknown values.
fn player(pgn: &str, side: &str) -> Option<String> {
    tag(pgn, side).filter(|name| !name.trim().is_empty() && name != "?")
}

/// Honours a `[FEN "..."]` tag, otherwise the standard start position.
fn start_position(pgn: &str) -> Result<Chess, String> {
    match tag(pgn, "FEN") {
        None => Ok(Chess::default()),
        Some(fen) => Fen::from_ascii(fen.as_bytes())
            .map_err(|e| format!("Bad FEN tag: {e}"))?
            .into_position(CastlingMode::Standard)
            .map_err(|e| format!("Bad FEN tag: {e}")),
    }
}

/// Main-line move tokens: tags, comments, variations, NAGs and move numbers removed.
fn movetext_tokens(pgn: &str) -> Vec<String> {
    let mut cleaned = String::with_capacity(pgn.len());
    let mut depth = 0usize; // variation nesting
    let mut chars = pgn.chars().peekable();
    let mut line_start = true;

    while let Some(ch) = chars.next() {
        match ch {
            '[' if line_start && depth == 0 => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                cleaned.push('\n');
                continue;
            }
            '{' => {
                for c in chars.by_ref() {
                    if c == '}' {
                        break;
                    }
                }
                cleaned.push(' ');
            }
            ';' => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                cleaned.push('\n');
                line_start = true;
                continue;
            }
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            _ => cleaned.push(ch),
        }
        line_start = ch == '\n' || (line_start && ch.is_whitespace());
    }

    cleaned
        .split_whitespace()
        .take_while(|t| !matches!(*t, "1-0" | "0-1" | "1/2-1/2" | "*"))
        .filter(|t| !t.starts_with('$'))
        .map(strip_move_number)
        .filter(|t| !t.is_empty())
        .map(|t| t.trim_end_matches(['!', '?']).to_owned())
        .collect()
}

/// "12." / "12..." / "12.e4" -> "" / "" / "e4"; leaves "0-0" alone.
fn strip_move_number(token: &str) -> &str {
    let rest = token.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() < token.len() && rest.starts_with('.') {
        rest.trim_start_matches('.')
    } else {
        token
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opera_game() {
        let pgn = include_str!("../example-games/opera-game.pgn");
        let mut game = Game::parse(pgn).unwrap();
        assert_eq!(game.progress(), (0, 33));
        game.end();
        assert_eq!(game.progress(), (33, 33));
        game.restart();
        assert_eq!(game.white.as_deref(), Some("Paul Morphy"));
        assert_eq!(game.black.as_deref(), Some("Duke Karl / Count Isouard"));
        for _ in 0..40 {
            game.forward();
        }
        assert!(game.fen().starts_with("1n1Rkb1r/p4ppp/4q3/4p1B1/4P3/8/PPP2PPP/2K5"));
    }

    #[test]
    fn comments_and_variations() {
        let pgn = "[Event \"x\"]\n\n1. e4 {best} e5 (1... c5 2. Nf3) 2. Nf3?! $1 Nc6 ; note\n3. Bb5 1-0";
        let game = Game::parse(pgn).unwrap();
        assert_eq!(game.progress(), (0, 5));
    }

    #[test]
    fn all_example_games_parse() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/example-games");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let game = Game::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(game.progress().1 > 0, "{} has no moves", path.display());
        }
    }
}
