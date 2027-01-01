#include <array>
#include <cstdlib>
#include <iostream>

struct User {
    std::array<int, 4> scores{};
    int admin = 0;
};

int main(int argc, char **argv) {
    User user;
    std::size_t count = argc > 1 ? std::atoi(argv[1]) : 5;
    for (std::size_t i = 0; i < count; i++)
        user.scores[i] = 1;
    std::cout << (user.admin ? "admin" : "guest") << '\n';
}
