#include "files.hpp"
#include <algorithm>
#include <unordered_map>

int main(int argc, char **argv) {
    auto file = open(argc, argv, 1);
    std::unordered_map<std::string, long long, Hash, std::equal_to<>> counts;
    constexpr std::string_view spaces = " \t\r\n";
    for (std::string line; std::getline(file, line);) {
        std::string_view rest = line;
        for (auto start = rest.find_first_not_of(spaces); start != std::string_view::npos; start = rest.find_first_not_of(spaces)) {
            rest.remove_prefix(start);
            auto word = rest.substr(0, rest.find_first_of(spaces));
            rest.remove_prefix(word.size());
            if (auto found = counts.find(word); found != counts.end())
                found->second++;
            else
                counts.emplace(word, 1);
        }
    }
    std::vector<std::pair<std::string, long long>> sorted(counts.begin(), counts.end());
    std::ranges::sort(sorted, [](const auto &a, const auto &b) { return a.second != b.second ? a.second > b.second : a.first < b.first; });
    for (std::size_t i = 0; i < 20 && i < sorted.size(); i++)
        std::cout << sorted[i].first << ' ' << sorted[i].second << '\n';
}
