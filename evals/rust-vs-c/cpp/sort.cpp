#include "files.hpp"
#include <algorithm>

int main(int argc, char **argv) {
    auto file = open(argc, argv, 1);
    std::string text{std::istreambuf_iterator<char>(file), {}};
    std::vector<std::string_view> lines;
    for (std::string_view rest = text; !rest.empty();)
        lines.push_back(cut(rest, '\n'));
    std::ranges::sort(lines);
    for (auto line : lines)
        std::cout << line << '\n';
}
