#include "files.hpp"
#include <algorithm>
#include <numeric>

std::vector<std::string> words(std::ifstream file) {
    return {std::istream_iterator<std::string>(file), {}};
}

std::size_t distance(std::string_view a, std::string_view b) {
    std::vector<std::size_t> row(b.size() + 1);
    std::iota(row.begin(), row.end(), 0);
    for (std::size_t i = 0; i < a.size(); i++) {
        std::size_t corner = i;
        row[0] = i + 1;
        for (std::size_t j = 0; j < b.size(); j++) {
            std::size_t replace = corner + (a[i] != b[j]);
            corner = row[j + 1];
            row[j + 1] = std::min(std::min(replace, row[j] + 1), corner + 1);
        }
    }
    return row.back();
}

std::string_view closest(std::string_view typo, const std::vector<std::string> &words) {
    std::string_view found;
    std::size_t least = std::string_view::npos;
    for (std::string_view word : words)
        if (std::size_t far = distance(typo, word); far < least) {
            least = far;
            found = word;
        }
    return found;
}

int main(int argc, char **argv) {
    auto all = words(open(argc, argv, 1));
    for (const auto &typo : words(open(argc, argv, 2)))
        std::cout << typo << ' ' << closest(typo, all) << '\n';
}
