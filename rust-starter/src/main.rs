//! main.rs — the game loop with no mutation.
//!
//! The C++ version uses `while (true)` and changes `game` each pass.
//! Here the loop is a *fold*: each input line turns the old Game into a
//! new Game. `try_fold` stops early when `step` returns `Break`.

mod board;

use board::{parse_square, square_name, Board, Kind, Move};
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::rc::Rc;

/// Persistent (shared) undo history: a linked list of earlier boards.
/// Each new Game points at the previous history instead of copying it.
/// `Rc` lets many Games share the same tail; it's freed when the last
/// Game that uses it is dropped (like `shared_ptr`).
enum History {
    Start,
    Then(Board, Rc<History>),
}

struct Game {
    board: Board,
    history: Rc<History>,
}

impl Game {
    fn new() -> Game {
        Game { board: Board::initial(), history: Rc::new(History::Start) }
    }

    fn play(&self, m: Move) -> Game {
        Game {
            board: self.board.apply(m),
            history: Rc::new(History::Then(self.board, Rc::clone(&self.history))),
        }
    }

    fn undo(&self) -> Option<Game> {
        match &*self.history {
            History::Start => None,
            History::Then(prev, rest) => Some(Game { board: *prev, history: Rc::clone(rest) }),
        }
    }
}

fn parse_move(board: &Board, text: &str) -> Option<Move> {
    let clean: String = text.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let from = parse_square(clean.get(0..2)?)?;
    let to = parse_square(clean.get(2..4)?)?;
    // 5th letter picks the promotion piece. No letter = queen.
    let promo = match clean.get(4..5) {
        Some("r") => Kind::Rook,
        Some("b") => Kind::Bishop,
        Some("n") => Kind::Knight,
        _ => Kind::Queen,
    };
    board
        .legal_moves()
        .into_iter()
        .find(|m| m.from == from && m.to == to && (m.promo.is_none() || m.promo == Some(promo)))
}

fn show(game: &Game, highlights: &[usize], message: &str) {
    println!("\n{}", game.board.render(highlights));
    if game.board.in_check(game.board.side) {
        println!("  CHECK!");
    }
    if !message.is_empty() {
        println!("  {message}");
    }
    print!("{}> ", game.board.side.name());
    let _ = io::stdout().flush(); // flush() on a temporary: no `mut` binding needed
}

/// One turn: old Game + a line of input -> new Game (Continue) or the end (Break).
fn step(game: Game, line: &str) -> ControlFlow<String, Game> {
    let input = line.trim();
    if input == "quit" {
        return ControlFlow::Break("Goodbye!".to_string());
    }
    if input == "undo" {
        let next = game.undo().unwrap_or(game);
        show(&next, &[], "");
        return ControlFlow::Continue(next);
    }
    if let Some(sq) = parse_square(input) {
        let targets: Vec<usize> = game.board.legal_moves().iter().filter(|m| m.from == sq).map(|m| m.to).collect();
        show(&game, &targets, &format!("Moves from {}", square_name(sq)));
        return ControlFlow::Continue(game);
    }
    match parse_move(&game.board, input) {
        None => {
            show(&game, &[], "Illegal move (try e2e4, a square like e2, undo, or quit).");
            ControlFlow::Continue(game)
        }
        Some(m) => {
            let next = game.play(m);
            match (next.board.legal_moves().is_empty(), next.board.in_check(next.board.side)) {
                (true, true) => {
                    show(&next, &[], "");
                    ControlFlow::Break(format!("CHECKMATE! {} wins.", next.board.side.opposite().name()))
                }
                (true, false) => ControlFlow::Break("Stalemate — draw.".to_string()),
                _ => {
                    show(&next, &[], "");
                    ControlFlow::Continue(next)
                }
            }
        }
    }
}

fn main() {
    let start = Game::new();
    show(&start, &[], "Type a move like e2e4, a square like e2, undo, or quit.");

    let outcome = io::stdin()
        .lines()
        .map_while(Result::ok)
        .try_fold(start, |game, line| step(game, &line));

    match outcome {
        ControlFlow::Break(message) => println!("\n{message}"),
        ControlFlow::Continue(_) => println!("\nInput ended."),
    }
}
