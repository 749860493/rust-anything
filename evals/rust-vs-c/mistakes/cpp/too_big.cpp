#include <iostream>
#include <string>

int main(int argc, char **argv) {
    int side = argc > 1 ? std::stoi(argv[1]) : 30000;
    int bytes = side * side * 4;
    std::cout << bytes << " bytes\n";
}
