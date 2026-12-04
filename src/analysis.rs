//! Square-control analysis: the heat map itself.
//!
//! Every square gets +1 for each white piece attacking it and -1 for each
//! black piece attacking it. A square attacked equally (and at least once) by
//! both sides is "under tension".

use shakmaty::{Board, Color, Square, attacks};

/// Which heat map to paint. The scores always count both sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Both,
    White,
    Black,
    /// Only the squares under tension.
    Tension,
    /// No heat map.
    Neither,
}

/// Per-square attack counts for one position.
#[derive(Debug, Clone)]
pub struct Heatmap {
    white: [u8; 64],
    black: [u8; 64],
}

impl Heatmap {
    pub fn new(board: &Board) -> Self {
        let mut white = [0u8; 64];
        let mut black = [0u8; 64];
        let occupied = board.occupied();

        for (square, piece) in board {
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

    /// Attackers counted by `side`: white minus black for `Both`, one side's
    /// attackers (black as negative) for `White` and `Black`, none otherwise.
    pub fn control(&self, square: Square, side: Side) -> i32 {
        let i = usize::from(square);
        let (white, black) = (i32::from(self.white[i]), i32::from(self.black[i]));
        match side {
            Side::Both => white - black,
            Side::White => white,
            Side::Black => -black,
            Side::Tension | Side::Neither => 0,
        }
    }

    /// How many attackers each side has on a square under tension: both sides
    /// attack it equally and at least once. Zero when it isn't.
    pub fn tension(&self, square: Square) -> u8 {
        let i = usize::from(square);
        if self.white[i] == self.black[i] { self.white[i] } else { 0 }
    }

    /// Number of squares under tension.
    pub fn tension_squares(&self) -> usize {
        Square::ALL.iter().filter(|&&sq| self.tension(sq) > 0).count()
    }

    /// Total white attacks across the board.
    pub fn white_score(&self) -> i32 {
        self.white.iter().map(|&n| i32::from(n)).sum()
    }

    /// Total black attacks across the board.
    pub fn black_score(&self) -> i32 {
        self.black.iter().map(|&n| i32::from(n)).sum()
    }

    /// White minus black; positive favours white.
    pub fn score(&self) -> i32 {
        self.white_score() - self.black_score()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_board(fen: &str) -> Result<Board, shakmaty::fen::ParseFenError> {
        Board::from_ascii_board_fen(fen.as_bytes())
    }

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

    #[test]
    fn start_position_is_symmetric() {
        let map = Heatmap::new(&parse_board(START).unwrap());
        assert_eq!(map.score(), 0);
        // Pawns on d2 and e2 cover the third rank; knights add to some squares.
        assert_eq!(map.control(Square::F3, Side::Both), 3); // e2, g2, g1
        assert_eq!(map.control(Square::F6, Side::Both), -3);
        assert_eq!(map.control(Square::E4, Side::Both), 0);
        assert_eq!(map.tension(Square::E4), 0);
        assert_eq!(map.tension_squares(), 0);
    }

    #[test]
    fn single_side_counts() {
        let board = parse_board("r7/8/8/8/8/8/8/R7").unwrap();
        let map = Heatmap::new(&board);
        assert_eq!(map.control(Square::A4, Side::White), 1);
        assert_eq!(map.control(Square::A4, Side::Black), -1);
        assert_eq!(map.control(Square::H1, Side::Black), 0);
        assert!(Square::ALL.iter().all(|&sq| map.control(sq, Side::Neither) == 0));
    }

    #[test]
    fn tension_square() {
        // White rook a1 and black rook a8 both see a2..a7 down an open file.
        let map = Heatmap::new(&parse_board("r7/8/8/8/8/8/8/R7").unwrap());
        assert_eq!(map.control(Square::A4, Side::Both), 0);
        assert_eq!(map.tension(Square::A4), 1);
        assert_eq!(map.tension_squares(), 6);

        // Add a knight each that also hits a4: two attackers apiece.
        let map = Heatmap::new(&parse_board("r7/8/1n6/8/8/8/1N6/R7").unwrap());
        assert_eq!(map.tension(Square::A4), 2);
    }

    #[test]
    fn sliders_stop_at_blockers() {
        let map = Heatmap::new(&parse_board("8/8/8/8/8/8/P7/R7").unwrap());
        assert_eq!(map.control(Square::A2, Side::Both), 1);
        assert_eq!(map.control(Square::A3, Side::Both), 0);
    }
}
