#include <iostream>

enum class Plan { free, pro, team };

int price(Plan plan) {
    switch (plan) {
    case Plan::free:
        return 0;
    case Plan::pro:
        return 19;
    }
    return -1;
}

int main() {
    std::cout << price(Plan::team) << '\n';
}
