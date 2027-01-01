#include <iostream>
#include <vector>

int main() {
    std::vector<int> prices{10, 20};
    int &first = prices[0];
    prices.resize(10000);
    std::vector<int> other{99, 99};
    std::cout << first << ' ' << prices[0] << '\n';
}
