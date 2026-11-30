//! board.rs — pieces, the board, and move generation.
//!
//! Rule for this whole crate: NO `mut`. Every function takes values or
//! `&` references and returns new values. Playing a move never changes a
//! Board; it builds a new one.

use std::iter::successors;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Color::White => "WHITE",
            Color::Black => "BLACK",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}

impl Piece {
    pub fn to_char(self) -> char {
        let c = match self.kind {
            Kind::Pawn => 'P',
            Kind::Knight => 'N',
            Kind::Bishop => 'B',
            Kind::Rook => 'R',
            Kind::Queen => 'Q',
            Kind::King => 'K',
        };
        match self.color {
            Color::White => c,
            Color::Black => c.to_ascii_lowercase(),
        }
    }

    pub fn from_char(c: char) -> Option<Piece> {
        let color = if c.is_ascii_uppercase() { Color::White } else { Color::Black };
        let kind = match c.to_ascii_lowercase() {
            'p' => Kind::Pawn,
            'n' => Kind::Knight,
            'b' => Kind::Bishop,
            'r' => Kind::Rook,
            'q' => Kind::Queen,
            'k' => Kind::King,
            _ => return None,
        };
        Some(Piece { kind, color })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

/// Squares are 0..64: index = rank * 8 + file, so a1 = 0 and h8 = 63 (same as the C++ version).
/// `Board` is `Copy`: it lives on the stack, so no Box/Rc is needed for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Board {
    squares: [Option<Piece>; 64],
    pub side: Color,
}

const KNIGHT: [(i32, i32); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
const ROOK: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const BISHOP: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Move `df` files and `dr` ranks from `sq`, or None if that falls off the board.
fn offset(sq: usize, df: i32, dr: i32) -> Option<usize> {
    let file = (sq % 8) as i32 + df;
    let rank = (sq / 8) as i32 + dr;
    ((0..8).contains(&file) && (0..8).contains(&rank)).then(|| (rank * 8 + file) as usize)
}

pub fn parse_square(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    match bytes {
        [f @ b'a'..=b'h', r @ b'1'..=b'8'] => Some(((r - b'1') * 8 + (f - b'a')) as usize),
        _ => None,
    }
}

pub fn square_name(sq: usize) -> String {
    format!("{}{}", (b'a' + (sq % 8) as u8) as char, sq / 8 + 1)
}

impl Board {
    pub fn initial() -> Board {
        // Rank 8 first, like you'd read it off a diagram. '.' = empty.
        const LAYOUT: &[u8; 64] =
            b"rnbqkbnrpppppppp................................PPPPPPPPRNBQKBNR";
        Board {
            squares: std::array::from_fn(|i| {
                let row_from_top = 7 - i / 8;
                Piece::from_char(LAYOUT[row_from_top * 8 + i % 8] as char)
            }),
            side: Color::White,
        }
    }

    pub fn at(&self, sq: usize) -> Option<Piece> {
        self.squares[sq]
    }

    /// The heart of the functional design: returns a NEW board.
    /// (C++: `void makeMove(const Move&)` changed the board in place.)
    pub fn apply(&self, m: Move) -> Board {
        Board {
            squares: std::array::from_fn(|i| match i {
                _ if i == m.to => self.squares[m.from],
                _ if i == m.from => None,
                _ => self.squares[i],
            }),
            side: self.side.opposite(),
        }
    }

    // ------------------------------------------------------------ move generation

    /// Squares reached by single steps (knight, king).
    fn steps(&self, from: usize, deltas: &[(i32, i32)]) -> Vec<usize> {
        deltas.iter().filter_map(|&(df, dr)| offset(from, df, dr)).collect()
    }

    /// Squares along one ray, stopping at (and including) the first piece.
    fn ray(&self, from: usize, (df, dr): (i32, i32)) -> Vec<usize> {
        let line: Vec<usize> = successors(offset(from, df, dr), |&sq| offset(sq, df, dr)).collect();
        match line.iter().position(|&sq| self.at(sq).is_some()) {
            Some(blocker) => line[..=blocker].to_vec(),
            None => line,
        }
    }

    fn slides(&self, from: usize, dirs: &[(i32, i32)]) -> Vec<usize> {
        dirs.iter().flat_map(|&d| self.ray(from, d)).collect()
    }

    fn pawn_targets(&self, from: usize, color: Color) -> Vec<usize> {
        let (dir, start_rank) = match color {
            Color::White => (1, 1),
            Color::Black => (-1, 6),
        };
        let empty = |sq: &usize| self.at(*sq).is_none();
        let one = offset(from, 0, dir).filter(empty);
        let two = one
            .filter(|_| from / 8 == start_rank)
            .and_then(|_| offset(from, 0, 2 * dir))
            .filter(empty);
        let captures = [-1, 1]
            .into_iter()
            .filter_map(|df| offset(from, df, dir))
            .filter(|&sq| self.at(sq).is_some_and(|p| p.color != color));
        // TODO(you): en passant capture and promotion.
        one.into_iter().chain(two).chain(captures).collect()
    }

    fn targets(&self, from: usize, piece: Piece) -> Vec<usize> {
        let raw = match piece.kind {
            Kind::Pawn => self.pawn_targets(from, piece.color),
            Kind::Knight => self.steps(from, &KNIGHT),
            Kind::King => self.steps(from, &KING), // TODO(you): castling
            Kind::Bishop => self.slides(from, &BISHOP),
            Kind::Rook => self.slides(from, &ROOK),
            Kind::Queen => self.slides(from, &[ROOK, BISHOP].concat()),
        };
        // Never land on your own piece.
        raw.into_iter()
            .filter(|&to| self.at(to).is_none_or(|p| p.color != piece.color))
            .collect()
    }

    /// Moves that follow piece movement rules but might leave your king in check.
    pub fn pseudo_moves(&self) -> Vec<Move> {
        (0..64)
            .filter_map(|sq| self.at(sq).filter(|p| p.color == self.side).map(|p| (sq, p)))
            .flat_map(|(from, p)| self.targets(from, p).into_iter().map(move |to| Move { from, to }))
            .collect()
    }

    pub fn in_check(&self, color: Color) -> bool {
        let king = (0..64).find(|&sq| self.at(sq) == Some(Piece { kind: Kind::King, color }));
        // "Pretend it's the enemy's turn: can any of their moves land on my king?"
        // (Pawn pushes can't, because the king's square is occupied.)
        let enemy_view = Board { side: color.opposite(), ..*self };
        king.is_some_and(|k| enemy_view.pseudo_moves().iter().any(|m| m.to == k))
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        self.pseudo_moves()
            .into_iter()
            .filter(|&m| !self.apply(m).in_check(self.side))
            .collect()
    }

    // ------------------------------------------------------------ drawing

    pub fn render(&self, highlights: &[usize]) -> String {
        let border = "  +---+---+---+---+---+---+---+---+";
        let files = "    a   b   c   d   e   f   g   h";
        let label = |c: Color| {
            if c == self.side {
                format!("      >>> {} to move <<<", c.name())
            } else {
                format!("          {}", c.name())
            }
        };
        let rows: String = (0..8)
            .rev()
            .map(|rank| {
                let cells: String = (0..8)
                    .map(|file| {
                        let sq = rank * 8 + file;
                        let ch = self.at(sq).map_or(' ', Piece::to_char);
                        match (highlights.contains(&sq), ch) {
                            (true, ' ') => " * |".to_string(),
                            (true, c) => format!("*{c}*|"),
                            (false, c) => format!(" {c} |"),
                        }
                    })
                    .collect();
                format!("{} |{} {}\n{}\n", rank + 1, cells, rank + 1, border)
            })
            .collect();
        format!(
            "{}\n{}\n{}\n{}{}\n{}",
            label(Color::Black),
            files,
            border,
            rows,
            files,
            label(Color::White)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_opening_moves() {
        assert_eq!(Board::initial().legal_moves().len(), 20);
    }

    #[test]
    fn apply_does_not_change_the_original() {
        let start = Board::initial();
        let after = start.apply(Move { from: 12, to: 28 }); // e2e4
        assert_eq!(start, Board::initial());
        assert_ne!(start, after);
    }

    fn perft(b: Board, depth: u32) -> u64 {
        match depth {
            0 => 1,
            _ => b.legal_moves().into_iter().map(|m| perft(b.apply(m), depth - 1)).sum(),
        }
    }

    #[test]
    fn perft_depth_3() {
        // Correct for depth <= 3 even without castling / en passant / promotion.
        assert_eq!(perft(Board::initial(), 3), 8902);
    }
}
