#include <iostream>
#include <string>
#include <string_view>

std::string_view greeting(const std::string &name) {
    std::string text = "hello to you, " + name;
    return text;
}

int main() {
    std::cout << greeting("Ada Lovelace") << '\n';
}
