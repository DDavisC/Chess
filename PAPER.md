# Chess in C++ and Rust: Comparing Imperative and Functional Programming

*Denis Chandler Davis*

## Project Summary

For this project, we built chess, plain and simple. Two players share one computer and take turns making moves by typing the square of the piece they want to move and the square they want it to go to, such as `e2e4`. The board is drawn in the terminal with lines and letters, and the game highlights whose turn it is.

We chose chess because nearly everyone has played it, which made it a good way to show the differences between C++ and Rust. Going in, we expected C++ to be complicated but fast, and Rust to be the exact opposite: simpler, but slower.

## C++ Implementation and Design

The C++ version is split into a few files, which felt natural to work with: one pair of files holds the board and the rules for how each piece moves, and the main file draws the board and runs the game. I kept the design simple on purpose rather than going for style. Each square of the board is stored as a single letter, and the board updates directly whenever a player makes a move.

The game also handles mistakes from the players. If someone types something that isn't a legal move, a simple error message appears and they can try again. The one thing it can't catch is a legal move the player didn't mean, such as typing `e2e3` when they meant `e2e4`.

To check whether a move is legal, the game tries it on a copy of the board first. If it tested the move on the real board, the testing itself would cause problems, because the test move would become a real move and the game would end up in the wrong position.

Memory was a big concern going in. Valgrind has been hard to pass in the past, and I have spent nights making sure my old work passed. Those old projects had memory problems because I was inexperienced and hated C++. This time, the board is a plain array and the game never uses `new` or `delete`, so there was nothing to leak. Valgrind keeps C++ in check and makes sure there aren't any memory problems, and this time it came back clean: 0 errors and 0 leaks.

## Rust Implementation and Design

The Rust version was written under one rule: no mutation, meaning nothing could be changed after it was created. Since I was learning Rust at the same time, this didn't feel like a restriction. In C++, giving up mutation would mean giving up something I rely on, but in Rust I never had it to begin with, so "no `mut`" didn't mean anything to me. To stay away from mutation, the game builds a brand-new board every time a move is made instead of editing the old one.

This design made other parts easier. An empty square is `None` instead of a blank space, which is much clearer; in the C++ version, seeing `' '` made me do a double take every time I checked the code. Undo was also easy: since old boards never change, going back a move just means returning to the previous board. Loops were another surprise. Rust's way of walking a piece's path across the board felt more natural than C++'s `while` loop, which felt like overkill for a single move.

The hardest part was simply learning Rust in the first place: a different language with different words. Once I got past that, the wording of the language made the code easy to read. Adding the special moves (castling, en passant and promotion) at the end was simple; I just had to add checks.

## Functional Advantages

**Testing a move can't break the game.** To find the legal moves, the game has to try each move and see whether it leaves the king in check. In C++, this works by copying the board and trying the move on the copy, and if the copy is ever forgotten, the test move happens on the real board and the game ends up in the wrong position. In Rust, the old board can never change; trying a move always produces a new board. This removes any problems the testing could cause if it were the real move.

```cpp
Board copy = *this;   // C++: must remember to copy
copy.make(m);
```

```rust
self.apply(m)         // Rust: always a new board
```

**Types catch mistakes.** In C++, a piece is just a letter, and the code treats any letter it doesn't recognize as a bishop, rook or queen. A typo like `'x'` compiles without a warning, and that piece silently moves like a queen. In Rust, piece types are a fixed list, and the code must handle every one of them or the program won't build. I would rather have a program that won't run until it's fixed than one that runs with a hidden bug. This is just a chess game, but if I were making something serious, the safety around it would need to be top notch.

```cpp
default:  // C++: any unknown letter moves like a bishop, rook or queen
```

```rust
match piece.kind { Kind::Pawn => ..., Kind::Knight => ..., /* all six required */ }
```

**Bonus: simpler file structure.** C++ needs two files for one thing, such as `board.h` and `board.cpp` with the same name. Rust needs just `board.rs`. This is more of a Rust advantage than a functional one, but it made the project easier to organize.

## Imperative Advantages

**Changing the board is simple.** In C++, making a move takes three lines: put the piece on its new square, clear the old square, and switch turns. In Rust, the game has to decide what all 64 squares of the new board should be, even though only two of them change. C++ was easier here because basic C++, without importing anything, is more worked out than the limit I put on myself with Rust. I didn't want to use anything beyond basic Rust, and that made simple things take more work.

```cpp
sq[m.to] = p;          // C++: just change what moved
sq[m.from] = ' ';
turn = other(turn);
```

**Speed.** The C++ version ran the same tests about 14 times faster than the Rust version. C++ edits a single board, while Rust builds a brand-new board for every move it tries, including every move it only tests. I expected C++ to be faster, but I didn't expect the two programs to be that different. Thankfully, chess is a simple game, so players never notice the difference. It only shows up in the tests, which try hundreds of thousands of positions. I think the difference would probably shrink with more complicated games.

It is also worth noting that Rust itself is not the reason for the gap. I held Rust back to make sure I didn't break the no-mutation rule. Without that rule, there would be no holding back, and Rust could edit the board the same way C++ does.

## Measurements

| | C++ | Rust |
|---|---|---|
| Perft tests passed | 5 / 5 | 5 / 5 |
| Positions counted | 410,227 | 410,227 |
| Time for all tests | 0.033 s | 0.45 s |
| Lines of game code | 258 | 468 |

Both versions passed every perft test, counting exactly the same 410,227 positions as the published reference numbers, so both play correct chess. Times were measured on the same computer, and the Rust time does not include compiling. Times change slightly from run to run, but C++ was consistently much faster.

The Rust version has almost twice as many lines. That surprised me only after I finished writing both, and the surprise disappears when I look at how complicated the C++ files are, with a `.h` and a `.cpp` for the same thing.

## Conclusion

I enjoyed Rust. Its wording feels like a second language to me, and it uses things I already know, like `println`. I will probably use Rust from now on for just about everything. Only when another language is known to run something better would I temporarily switch to it, and then I would switch back to Rust afterwards.

The biggest thing I learned from this project is how Rust runs. Instead of tracking memory while the program runs or forcing me to manually free it, Rust's compiler checks ownership, borrowing, and lifetimes before the code ever executes.
