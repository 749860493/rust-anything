#include <iostream>
#include <optional>
#include <string>

std::optional<std::string> phone_of(const std::string &name) {
    if (name == "Ada")
        return "555-0100";
    return std::nullopt;
}

int main(int argc, char **argv) {
    auto phone = phone_of(argc > 1 ? argv[1] : "Bob");
    std::cout << phone->size() << " digits\n";
}
