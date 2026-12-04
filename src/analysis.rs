//! Square-control analysis: the heat map itself.
//!
//! Every square gets +1 for each white piece attacking it and -1 for each
//! black piece attacking it. A square attacked equally (and at least once) by
//! both sides is "under tension".

use shakmaty::{Board, Color, File, Piece, Rank, Square, attacks};

/// Which side's attacks to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Both,
    White,
    Black,
    /// No heat map: nothing is counted.
    Neither,
}

impl Side {
    fn counts(self, color: Color) -> bool {
        match self {
            Side::Both => true,
            Side::White => color == Color::White,
            Side::Black => color == Color::Black,
            Side::Neither => false,
        }
    }
}

/// Per-square control values for one position.
#[derive(Debug, Clone)]
pub struct Heatmap {
    white: [u8; 64],
    black: [u8; 64],
}

impl Heatmap {
    pub fn new(board: &Board, side: Side) -> Self {
        let mut white = [0u8; 64];
        let mut black = [0u8; 64];
        let occupied = board.occupied();

        for (square, piece) in board {
            if !side.counts(piece.color) {
                continue;
            }
            let counts = match piece.color {
                Color::White => &mut white,
                Color::Black => &mut black,
            };
            for target in attacks::attacks(square, piece, occupied) {
                counts[usize::from(target)] += 1;
            }
        }

        Self { white, black }
    }

    /// White attackers minus black attackers.
    pub fn control(&self, square: Square) -> i32 {
        let i = usize::from(square);
        i32::from(self.white[i]) - i32::from(self.black[i])
    }

    /// Both sides attack the square equally (and at least once).
    pub fn tension(&self, square: Square) -> bool {
        let i = usize::from(square);
        self.white[i] > 0 && self.white[i] == self.black[i]
    }

    /// Total control across the board; positive favours white.
    pub fn score(&self) -> i32 {
        Square::ALL.iter().map(|&sq| self.control(sq)).sum()
    }
}

/// Parses the piece-placement part of a FEN string.
///
/// Like the original viewer this is lenient: only the first field is read,
/// `/` separators are optional, and a short string leaves the rest of the
/// board empty, so the beginning of a FEN string is enough.
pub fn parse_board(fen: &str) -> Result<Board, String> {
    let placement = fen.split_whitespace().next().unwrap_or("");
    let mut board = Board::empty();
    let mut index: u32 = 0;

    for ch in placement.chars() {
        if ch == '/' {
            continue;
        }
        if let Some(skip) = ch.to_digit(10).filter(|d| (1..=8).contains(d)) {
            index += skip;
        } else if let Some(piece) = Piece::from_char(ch) {
            if index >= 64 {
                return Err("Position has more than 64 squares.".into());
            }
            let square = Square::from_coords(File::new(index % 8), Rank::new(7 - index / 8));
            board.set_piece_at(square, piece);
            index += 1;
        } else {
            return Err(format!("Unexpected character '{ch}' in position."));
        }

        if index > 64 {
            return Err("Position has more than 64 squares.".into());
        }
    }

    Ok(board)
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

    #[test]
    fn start_position_is_symmetric() {
        let map = Heatmap::new(&parse_board(START).unwrap(), Side::Both);
        assert_eq!(map.score(), 0);
        // Pawns on d2 and e2 cover the third rank; knights add to some squares.
        assert_eq!(map.control(Square::F3), 3); // e2, g2, g1
        assert_eq!(map.control(Square::F6), -3);
        assert_eq!(map.control(Square::E4), 0);
        assert!(!map.tension(Square::E4));
    }

    #[test]
    fn single_side_counts() {
        let board = parse_board(START).unwrap();
        let white = Heatmap::new(&board, Side::White);
        let black = Heatmap::new(&board, Side::Black);
        assert!(white.score() > 0);
        assert_eq!(white.score(), -black.score());
        assert_eq!(white.control(Square::F6), 0);

        let neither = Heatmap::new(&board, Side::Neither);
        assert!(Square::ALL.iter().all(|&sq| neither.control(sq) == 0 && !neither.tension(sq)));
    }

    #[test]
    fn tension_square() {
        // White rook a1 and black rook a8 both see a4 down an open file.
        let map = Heatmap::new(&parse_board("r7/8/8/8/8/8/8/R7").unwrap(), Side::Both);
        assert_eq!(map.control(Square::A4), 0);
        assert!(map.tension(Square::A4));
    }

    #[test]
    fn sliders_stop_at_blockers() {
        let map = Heatmap::new(&parse_board("8/8/8/8/8/8/P7/R7").unwrap(), Side::Both);
        assert_eq!(map.control(Square::A2), 1);
        assert_eq!(map.control(Square::A3), 0);
    }

    #[test]
    fn lenient_parsing() {
        let board = parse_board("R5k1/5ppp/8/8/8/8/8/6K1 w - - 0 1").unwrap();
        assert_eq!(board.occupied().count(), 6);
        assert!(parse_board("rnbqkbnr").is_ok());
        assert!(parse_board("rnbqxbnr").is_err());
        assert!(parse_board("8/8/8/8/8/8/8/8/K").is_err());
    }
}
