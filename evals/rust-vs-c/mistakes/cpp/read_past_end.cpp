#include <array>
#include <iostream>
#include <string>
#include <string_view>

struct Server {
    std::array<char, 8> message{"hello"};
    std::array<char, 16> password{"hunter2"};
};

int main(int argc, char **argv) {
    Server server;
    std::size_t asked = argc > 1 ? std::stoul(argv[1]) : 16;
    std::cout << std::string_view(server.message.data(), asked) << '\n';
}
