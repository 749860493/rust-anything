#include "files.hpp"
#include <cstdio>
#include <map>

int main(int argc, char **argv) {
    auto file = open(argc, argv, 1);
    std::map<std::string, double, std::less<>> totals;
    std::string line;
    std::getline(file, line);
    while (std::getline(file, line)) {
        std::string_view rest = line;
        cut(rest, ',');
        cut(rest, ',');
        auto country = cut(rest, ',');
        cut(rest, ',');
        auto amount = number<double>(rest);
        if (auto found = totals.find(country); found != totals.end())
            found->second += amount;
        else
            totals.emplace(country, amount);
    }
    for (const auto &[country, total] : totals)
        std::printf("%s %.2f\n", country.c_str(), total);
}
