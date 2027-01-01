#include <iostream>
#include <memory>
#include <string>

void show(std::unique_ptr<std::string> name) {
    std::cout << *name << '\n';
}

int main() {
    auto name = std::make_unique<std::string>("Ada");
    show(std::move(name));
    std::cout << *name << '\n';
}
