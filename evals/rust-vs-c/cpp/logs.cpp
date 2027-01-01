#include "files.hpp"
#include <map>

struct Traffic {
    long long sent = 0, errors = 0;
};

int main(int argc, char **argv) {
    auto file = open(argc, argv, 1);
    std::map<std::string, Traffic, std::less<>> paths;
    for (std::string line; std::getline(file, line);) {
        std::string_view rest = line;
        for (int i = 0; i < 6; i++)
            cut(rest, ' ');
        auto path = cut(rest, ' ');
        cut(rest, ' ');
        auto status = cut(rest, ' ');
        auto found = paths.find(path);
        if (found == paths.end())
            found = paths.emplace(path, Traffic{}).first;
        found->second.sent += number<long long>(rest);
        found->second.errors += status >= "500";
    }
    for (const auto &[path, traffic] : paths)
        std::cout << path << ' ' << traffic.sent << ' ' << traffic.errors << '\n';
}
