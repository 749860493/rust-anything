#include <iostream>
#include <string>

int main(int argc, char **argv) {
    std::string name = argc > 1 ? argv[1] : "Bartholomew the Second";
    std::cout << name << '\n';
}
