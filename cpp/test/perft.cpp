// Rules test. Counts all move sequences to a depth.
// Numbers must match https://www.chessprogramming.org/Perft_Results.
// Match = move rules are correct.

#include <cctype>
#include <cstdint>
#include <iostream>
#include <sstream>
#include <string>
#include "../board.h"

// Load a position from a FEN string. Test use only.
Board fromFEN(const std::string& fen) {
    std::istringstream in(fen);
    std::string place, side, castling, ep;
    in >> place >> side >> castling >> ep;
    Board b;
    b.sq.fill(' ');
    int r = 7, f = 0;
    for (char c : place) {
        if (c == '/') { --r; f = 0; }
        else if (std::isdigit(static_cast<unsigned char>(c))) f += c - '0';
        else b.sq[r * 8 + f++] = c;
    }
    b.turn = side == "w" ? WHITE : BLACK;
    const std::string rights = "KQkq";
    for (int i = 0; i < 4; ++i) b.castle[i] = castling.find(rights[i]) != std::string::npos;
    b.ep = ep == "-" ? -1 : (ep[1] - '1') * 8 + (ep[0] - 'a');
    return b;
}

// Count positions `depth` moves deep.
std::uint64_t perft(const Board& b, int depth) {
    if (depth == 0) return 1;
    std::uint64_t n = 0;
    for (const Move& m : b.legalMoves()) {
        Board next = b;
        next.make(m);
        n += perft(next, depth - 1);
    }
    return n;
}

int main() {
    struct Case { const char* fen; int depth; std::uint64_t expected; };
    const Case cases[] = {
        {"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -", 4, 197281},
        {"r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -", 3, 97862},
        {"8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 4, 43238},
        {"r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -", 3, 9467},
        {"rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -", 3, 62379},
    };
    int failed = 0;
    for (const Case& c : cases) {
        const std::uint64_t got = perft(fromFEN(c.fen), c.depth);
        failed += got != c.expected;
        std::cout << (got == c.expected ? "PASS " : "FAIL ") << got << " (expected " << c.expected << ")\n";
    }
    return failed;
}
