// Board and rules.
// Pieces are chars. Uppercase = White, lowercase = Black, ' ' = empty.
// Squares 0-63. a1 = 0, h1 = 7, a8 = 56, h8 = 63.

#include <array>
#include <vector>

enum Color { WHITE, BLACK };

struct Move {
    int from, to;
    char promo = 0;  // promotion piece, 0 if none
};

struct Board {
    std::array<char, 64> sq;
    Color turn = WHITE;
    bool castle[4] = {true, true, true, true};  // castling rights: W short, W long, B short, B long
    int ep = -1;  // en passant square, -1 if none

    Board();
    std::vector<Move> legalMoves() const;
    void make(const Move& m);  // play a move
    bool inCheck(Color c) const;
    bool attacked(int s, Color by) const;

private:
    void pseudoMoves(std::vector<Move>& out) const;
};
