#include "board.h"

#include <cctype>
#include <cstdlib>
#include <string>

namespace {

// Knight jumps.
// 8 directions. Even = straight (rook), odd = diagonal (bishop).
const int KNIGHT[8][2] = {{1, 2}, {2, 1}, {2, -1}, {1, -2}, {-1, -2}, {-2, -1}, {-2, 1}, {-1, 2}};
const int DIRS[8][2] = {{1, 0}, {1, 1}, {0, 1}, {-1, 1}, {-1, 0}, {-1, -1}, {0, -1}, {1, -1}};

bool on(int f, int r) { return f >= 0 && f < 8 && r >= 0 && r < 8; }
char lower(char p) { return static_cast<char>(std::tolower(static_cast<unsigned char>(p))); }
bool owns(char p, Color c) { return p != ' ' && (std::isupper(static_cast<unsigned char>(p)) != 0) == (c == WHITE); }
Color other(Color c) { return c == WHITE ? BLACK : WHITE; }

}  // namespace

// Start position, rank 1 first.
Board::Board() {
    const std::string start = "RNBQKBNR" "PPPPPPPP" + std::string(32, ' ') + "pppppppp" "rnbqkbnr";  // the letters are the chest pieces
    for (int i = 0; i < 64; ++i) sq[i] = start[i];
}

// Can `by` attack square s?
bool Board::attacked(int s, Color by) const {
    const int f = s % 8, r = s / 8;
    // True if square (ff, rr) holds this piece for `by`.
    auto has = [&](int ff, int rr, char white) {
        return on(ff, rr) && sq[rr * 8 + ff] == (by == WHITE ? white : lower(white));
    };
    const int pawnRank = by == WHITE ? r - 1 : r + 1;
    if (has(f - 1, pawnRank, 'P') || has(f + 1, pawnRank, 'P')) return true;
    for (const auto& d : KNIGHT)
        if (has(f + d[0], r + d[1], 'N')) return true;
    for (int i = 0; i < 8; ++i) {
        if (has(f + DIRS[i][0], r + DIRS[i][1], 'K')) return true;
        // Walk to the first piece in this direction.
        int ff = f + DIRS[i][0], rr = r + DIRS[i][1];
        while (on(ff, rr) && sq[rr * 8 + ff] == ' ') { ff += DIRS[i][0]; rr += DIRS[i][1]; }
        if (has(ff, rr, i % 2 == 0 ? 'R' : 'B') || has(ff, rr, 'Q')) return true;
    }
    return false;
}

// Is c's king attacked?
bool Board::inCheck(Color c) const {
    const char king = c == WHITE ? 'K' : 'k';
    for (int s = 0; s < 64; ++s)
        if (sq[s] == king) return attacked(s, other(c));
    return false;
}

// All moves by piece rules. May leave own king in check.
void Board::pseudoMoves(std::vector<Move>& out) const {
    for (int s = 0; s < 64; ++s) {
        const char p = sq[s];
        if (!owns(p, turn)) continue;
        const int f = s % 8, r = s / 8;

        // Add move if on board and not our piece.
        // Returns true if empty, so sliders keep going.
        auto add = [&](int ff, int rr) {
            if (!on(ff, rr) || owns(sq[rr * 8 + ff], turn)) return false;
            out.push_back({s, rr * 8 + ff});
            return sq[rr * 8 + ff] == ' ';
        };

        switch (lower(p)) {
        case 'p': {
            const int dir = turn == WHITE ? 1 : -1;
            auto pawnTo = [&](int t) {
                if (t / 8 == 0 || t / 8 == 7)
                    for (char c : {'q', 'r', 'b', 'n'}) out.push_back({s, t, c});
                else
                    out.push_back({s, t});
            };
            if (sq[s + 8 * dir] == ' ') {
                pawnTo(s + 8 * dir);
                if (r == (turn == WHITE ? 1 : 6) && sq[s + 16 * dir] == ' ') out.push_back({s, s + 16 * dir});
            }
            for (int df : {-1, 1}) {
                if (!on(f + df, r + dir)) continue;
                const int t = (r + dir) * 8 + f + df;
                if ((sq[t] != ' ' && !owns(sq[t], turn)) || t == ep) pawnTo(t);
            }
            break;
        }
        case 'n':
            for (const auto& d : KNIGHT) add(f + d[0], r + d[1]);
            break;
        case 'k': {
            for (const auto& d : DIRS) add(f + d[0], r + d[1]);
            // Castling: need rights, empty path, no check on the way.
            const int home = turn == WHITE ? 0 : 56, ci = turn == WHITE ? 0 : 2;
            const Color them = other(turn);
            if (s == home + 4 && !attacked(s, them)) {
                if (castle[ci] && sq[home + 5] == ' ' && sq[home + 6] == ' ' &&
                    !attacked(home + 5, them) && !attacked(home + 6, them))
                    out.push_back({s, home + 6});
                if (castle[ci + 1] && sq[home + 1] == ' ' && sq[home + 2] == ' ' && sq[home + 3] == ' ' &&
                    !attacked(home + 3, them) && !attacked(home + 2, them))
                    out.push_back({s, home + 2});
            }
            break;
        }
        default:  // bishop, rook, queen
            for (int i = 0; i < 8; ++i) {
                if ((lower(p) == 'r' && i % 2 == 1) || (lower(p) == 'b' && i % 2 == 0)) continue;
                for (int k = 1; add(f + DIRS[i][0] * k, r + DIRS[i][1] * k); ++k) {}
            }
        }
    }
}

// Only moves that don't leave own king in check.
std::vector<Move> Board::legalMoves() const {
    std::vector<Move> all, legal;
    pseudoMoves(all);
    for (const Move& m : all) {
        Board copy = *this;  // test on a copy, drop if it leaves us in check
        copy.make(m);
        if (!copy.inCheck(turn)) legal.push_back(m);
    }
    return legal;
}

// Play a move. Changes the board.
void Board::make(const Move& m) {
    const char p = sq[m.from];
    const int dir = turn == WHITE ? 8 : -8;

    if (lower(p) == 'p' && m.to == ep) sq[m.to - dir] = ' ';  // en passant: remove captured pawn
    if (lower(p) == 'k' && m.to - m.from == 2) { sq[m.from + 1] = sq[m.from + 3]; sq[m.from + 3] = ' '; }  // short castle: move rook
    if (lower(p) == 'k' && m.from - m.to == 2) { sq[m.from - 1] = sq[m.from - 4]; sq[m.from - 4] = ' '; }  // long castle: move rook

    sq[m.to] = m.promo ? (turn == WHITE ? static_cast<char>(std::toupper(m.promo)) : m.promo) : p;
    sq[m.from] = ' ';
    ep = (lower(p) == 'p' && std::abs(m.to - m.from) == 16) ? m.from + dir : -1;

    // King or rook moved/captured = lose castling rights.
    for (int s : {m.from, m.to}) {
        if (s == 4 || s == 7) castle[0] = false;
        if (s == 4 || s == 0) castle[1] = false;
        if (s == 60 || s == 63) castle[2] = false;
        if (s == 60 || s == 56) castle[3] = false;
    }
    turn = other(turn);
}
