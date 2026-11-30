// Draws the board and runs the game.
// Two players, one keyboard. Moves look like e2e4. Add n/b/r to pick a promotion (default queen).

#include <cctype>
#include <iostream>
#include <string>
#include "board.h"

namespace {

const char* name(Color c) { return c == WHITE ? "WHITE" : "BLACK"; }

// Side to move gets a highlighted banner.
std::string label(const Board& b, Color c) {
    if (b.turn == c) return std::string("      \033[7m >>> ") + name(c) + " to move <<< \033[0m\n";
    return std::string("            ") + name(c) + "\n";
}

// Print the board.
void draw(const Board& b) {
    const std::string border = "  +---+---+---+---+---+---+---+---+\n";
    const std::string files = "    a   b   c   d   e   f   g   h\n";
    std::cout << '\n' << label(b, BLACK) << files << border;
    for (int r = 7; r >= 0; --r) {
        std::cout << r + 1 << " |";
        for (int f = 0; f < 8; ++f) std::cout << ' ' << b.sq[r * 8 + f] << " |";
        std::cout << ' ' << r + 1 << '\n' << border;
    }
    std::cout << files << label(b, WHITE);
}

// Turn "e2e4" into squares. False if bad input.
bool parse(const std::string& line, int& from, int& to, char& promo) {
    std::string s;
    for (char c : line)
        if (c != ' ') s += static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    if (s.size() < 4 || s[0] < 'a' || s[0] > 'h' || s[1] < '1' || s[1] > '8' ||
        s[2] < 'a' || s[2] > 'h' || s[3] < '1' || s[3] > '8')
        return false;
    from = (s[1] - '1') * 8 + (s[0] - 'a');
    to = (s[3] - '1') * 8 + (s[2] - 'a');
    promo = s.size() > 4 ? s[4] : 'q';  // default: queen
    return true;
}

}  // namespace

int main() {
    Board board;
    std::string line;

    // Loop: draw, check for game over, read a move, play it.
    while (true) {
        draw(board);
        const auto moves = board.legalMoves();
        if (moves.empty()) {  // no moves = checkmate or stalemate
            if (board.inCheck(board.turn)) std::cout << "\nCheckmate! " << name(board.turn == WHITE ? BLACK : WHITE) << " wins.\n";
            else std::cout << "\nStalemate! It's a draw.\n";
            break;
        }
        if (board.inCheck(board.turn)) std::cout << "Check!\n";

        std::cout << name(board.turn) << "> ";
        if (!std::getline(std::cin, line) || line == "quit") break;

        int from, to;
        char promo;
        const Move* chosen = nullptr;  // find the typed move in the legal list
        if (parse(line, from, to, promo))
            for (const Move& m : moves)
                if (m.from == from && m.to == to && (m.promo == 0 || m.promo == promo)) chosen = &m;

        if (chosen) board.make(*chosen);
        else std::cout << "Illegal move. Type a move like e2e4, or quit.\n";
    }
    return 0;
}
