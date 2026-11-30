# Terminal Chess — C++ → Rust

C++ Version 

Two-player chess for one shared computer, drawn with lines and letters. Built first in C++ (imperative), then in Rust (no mutation) to compare the two styles.

```
          BLACK
    a   b   c   d   e   f   g   h
  +---+---+---+---+---+---+---+---+
8 | r | n | b | q | k | b | n | r | 8
  +---+---+---+---+---+---+---+---+
7 | p | p | p | p | p | p | p | p | 7
  ...
1 | R | N | B | Q | K | B | N | R | 1
  +---+---+---+---+---+---+---+---+
    a   b   c   d   e   f   g   h
      >>> WHITE to move <<<
```

Uppercase = White, lowercase = Black. The side whose turn it is gets the highlighted `>>> ... <<<` banner.

## Layout

```
cpp/
  board.h / board.cpp   the position and all the rules
  main.cpp              drawing the board + the game loop
  tests/perft.cpp       move-generator correctness tests
  tests/game.txt        scripted game for valgrind
  Makefile
rust-starter/           functional (no-mut) Rust skeleton
RUST_NOTES.md           how to port it to Rust without mutation
```

## C++: build and run

```bash
cd cpp
make            # builds ./chess
./chess         # play: type moves like e2e4 (e7e8n to pick a promotion; default is queen), or quit
make test       # perft: compares move counts to known-correct values
make valgrind   # plays a scripted game under valgrind (expects 0 leaks, 0 errors)
```

Rules: legal-move checking, check, checkmate, stalemate, castling, en passant, promotion.

Memory: pieces are plain `char`s in a `std::array`, and boards are plain values. There's no `new`, no `delete` and no destructors, so there's nothing for valgrind to find.

## Rust

```bash
cd rust-starter
cargo run
cargo test
```

See `RUST_NOTES.md`.
