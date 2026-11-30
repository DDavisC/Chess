CXXFLAGS = -std=c++17 -Wall -Wextra -pedantic -g

chess: main.cpp board.cpp board.h
	$(CXX) $(CXXFLAGS) main.cpp board.cpp -o chess

perft: tests/perft.cpp board.cpp board.h
	$(CXX) $(CXXFLAGS) -O2 tests/perft.cpp board.cpp -o perft

test: perft
	./perft

valgrind: chess
	valgrind --leak-check=full --error-exitcode=1 ./chess < tests/game.txt

clean:
	rm -f chess perft

.PHONY: test valgrind clean
