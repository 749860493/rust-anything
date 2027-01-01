#include <iostream>

int main(int argc, char **) {
    int discount;
    if (argc > 1)
        discount = 10;
    std::cout << "Ada pays " << 100 - discount << '\n';
}
