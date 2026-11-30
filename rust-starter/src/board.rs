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
    pub promo: Option<Kind>, // what a pawn turns into, None for normal moves
}

/// Squares are 0..64: index = rank * 8 + file, so a1 = 0 and h8 = 63 (same as the C++ version).
/// `Board` is `Copy`: it lives on the stack, so no Box/Rc is needed for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Board {
    squares: [Option<Piece>; 64],
    pub side: Color,
    en_passant: Option<usize>, // square a pawn just skipped over
    castling: [bool; 4],       // White short, White long, Black short, Black long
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

/// One move normally, or four (queen, rook, bishop, knight) when a pawn reaches the last rank.
fn promotions(piece: Piece, from: usize, to: usize) -> Vec<Move> {
    let last_rank = to / 8 == 0 || to / 8 == 7;
    match (piece.kind, last_rank) {
        (Kind::Pawn, true) => [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight]
            .into_iter()
            .map(|k| Move { from, to, promo: Some(k) })
            .collect(),
        _ => vec![Move { from, to, promo: None }],
    }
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
            en_passant: None,
            castling: [true; 4],
        }
    }

    pub fn at(&self, sq: usize) -> Option<Piece> {
        self.squares[sq]
    }

    /// The heart of the functional design: returns a NEW board.
    /// (C++: `void makeMove(const Move&)` changed the board in place.)
    pub fn apply(&self, m: Move) -> Board {
        let piece = self.squares[m.from];
        let kind = piece.map(|p| p.kind);
        let is_pawn = kind == Some(Kind::Pawn);
        let is_king = kind == Some(Kind::King);

        // Square of the pawn taken en passant (it sits behind the target square).
        let ep_victim = (is_pawn && Some(m.to) == self.en_passant)
            .then(|| if self.side == Color::White { m.to - 8 } else { m.to + 8 });

        // Castling also moves a rook: (rook from, rook to).
        let rook_move = match (is_king, m.to as i32 - m.from as i32) {
            (true, 2) => Some((m.from + 3, m.from + 1)),  // short: h-rook to f
            (true, -2) => Some((m.from - 4, m.from - 1)), // long: a-rook to d
            _ => None,
        };

        Board {
            squares: std::array::from_fn(|i| match i {
                _ if i == m.to => match m.promo {
                    Some(k) => Some(Piece { kind: k, color: self.side }),
                    None => piece,
                },
                _ if i == m.from => None,
                _ if Some(i) == ep_victim => None,
                _ if rook_move.is_some_and(|(_, to)| to == i) => rook_move.and_then(|(from, _)| self.squares[from]),
                _ if rook_move.is_some_and(|(from, _)| from == i) => None,
                _ => self.squares[i],
            }),
            side: self.side.opposite(),
            // A 2-square pawn push leaves the skipped square open for en passant.
            en_passant: (is_pawn && m.to.abs_diff(m.from) == 16).then(|| (m.from + m.to) / 2),
            // Moving the king or a rook, or capturing a rook, loses that castling right.
            castling: std::array::from_fn(|i| {
                let squares = [[4, 7], [4, 0], [60, 63], [60, 56]][i];
                self.castling[i] && !squares.iter().any(|&sq| sq == m.from || sq == m.to)
            }),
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
            .filter(|&sq| self.at(sq).is_some_and(|p| p.color != color) || Some(sq) == self.en_passant);
        one.into_iter().chain(two).chain(captures).collect()
    }

    fn targets(&self, from: usize, piece: Piece) -> Vec<usize> {
        let raw = match piece.kind {
            Kind::Pawn => self.pawn_targets(from, piece.color),
            Kind::Knight => self.steps(from, &KNIGHT),
            Kind::King => self.steps(from, &KING),
            Kind::Bishop => self.slides(from, &BISHOP),
            Kind::Rook => self.slides(from, &ROOK),
            Kind::Queen => self.slides(from, &[ROOK, BISHOP].concat()),
        };
        // Never land on your own piece.
        raw.into_iter()
            .filter(|&to| self.at(to).is_none_or(|p| p.color != piece.color))
            .collect()
    }

    /// Every move by the piece rules, except castling. Might leave your king in check.
    fn basic_moves(&self) -> Vec<Move> {
        (0..64)
            .filter_map(|sq| self.at(sq).filter(|p| p.color == self.side).map(|p| (sq, p)))
            .flat_map(|(from, p)| self.targets(from, p).into_iter().flat_map(move |to| promotions(p, from, to)))
            .collect()
    }

    /// Can `by` attack square `sq`? Puts a fake enemy piece there and checks if `by` can capture it.
    fn attacked(&self, sq: usize, by: Color) -> bool {
        let probe = Board {
            squares: std::array::from_fn(|i| if i == sq { Some(Piece { kind: Kind::Pawn, color: by.opposite() }) } else { self.squares[i] }),
            side: by,
            ..*self
        };
        probe.basic_moves().iter().any(|m| m.to == sq)
    }

    /// Castling moves: rights still held, path empty, king never in or through check.
    fn castle_moves(&self) -> Vec<Move> {
        let (home, ci) = match self.side {
            Color::White => (0, 0),
            Color::Black => (56, 2),
        };
        let enemy = self.side.opposite();
        let king_home = self.at(home + 4) == Some(Piece { kind: Kind::King, color: self.side });
        let empty = |sqs: &[usize]| sqs.iter().all(|&sq| self.at(sq).is_none());
        let safe = |sqs: &[usize]| sqs.iter().all(|&sq| !self.attacked(sq, enemy));
        let short = self.castling[ci] && empty(&[home + 5, home + 6]) && safe(&[home + 4, home + 5, home + 6]);
        let long = self.castling[ci + 1] && empty(&[home + 1, home + 2, home + 3]) && safe(&[home + 4, home + 3, home + 2]);
        [(short, home + 6), (long, home + 2)]
            .into_iter()
            .filter(|&(ok, _)| king_home && ok)
            .map(|(_, to)| Move { from: home + 4, to, promo: None })
            .collect()
    }

    /// All moves by the piece rules, castling included. Might leave your king in check.
    pub fn pseudo_moves(&self) -> Vec<Move> {
        self.basic_moves().into_iter().chain(self.castle_moves()).collect()
    }

    pub fn in_check(&self, color: Color) -> bool {
        let king = (0..64).find(|&sq| self.at(sq) == Some(Piece { kind: Kind::King, color }));
        king.is_some_and(|k| self.attacked(k, color.opposite()))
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
        let after = start.apply(Move { from: 12, to: 28, promo: None }); // e2e4
        assert_eq!(start, Board::initial());
        assert_ne!(start, after);
    }

    fn perft(b: Board, depth: u32) -> u64 {
        match depth {
            0 => 1,
            _ => b.legal_moves().into_iter().map(|m| perft(b.apply(m), depth - 1)).sum(),
        }
    }

    /// Build a board from FEN text (test use only).
    fn from_fen(fen: &str) -> Board {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        // Expand digits into dots, giving 64 chars, rank 8 first.
        let chars: Vec<char> = parts[0]
            .split('/')
            .flat_map(|rank| rank.chars().flat_map(|c| c.to_digit(10).map_or(vec![c], |n| vec!['.'; n as usize])))
            .collect();
        Board {
            squares: std::array::from_fn(|i| Piece::from_char(chars[(7 - i / 8) * 8 + i % 8])),
            side: if parts[1] == "w" { Color::White } else { Color::Black },
            en_passant: parse_square(parts[3]),
            castling: std::array::from_fn(|i| parts[2].contains(['K', 'Q', 'k', 'q'][i])),
        }
    }

    #[test]
    fn perft_start() {
        assert_eq!(perft(Board::initial(), 4), 197281);
    }

    #[test]
    fn perft_kiwipete() {
        // Tests castling, en passant and promotion.
        assert_eq!(perft(from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -"), 3), 97862);
    }

    #[test]
    fn perft_more() {
        assert_eq!(perft(from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -"), 4), 43238);
        assert_eq!(perft(from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -"), 3), 9467);
        assert_eq!(perft(from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -"), 3), 62379);
    }
}
