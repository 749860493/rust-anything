#include "files.hpp"
#include <optional>
#include <queue>
#include <tuple>

int main(int argc, char **argv) {
    std::vector<std::string> grid;
    auto file = open(argc, argv, 1);
    for (std::string line; std::getline(file, line);)
        grid.push_back(line);
    std::size_t height = grid.size(), width = grid[0].size();
    std::vector best(height, std::vector<std::optional<unsigned>>(width));
    using Spot = std::tuple<unsigned, std::size_t, std::size_t>;
    std::priority_queue<Spot, std::vector<Spot>, std::greater<>> queue;
    queue.emplace(0, 0, 0);
    while (!queue.empty()) {
        auto [cost, y, x] = queue.top();
        queue.pop();
        if (best[y][x])
            continue;
        best[y][x] = cost;
        for (auto [ny, nx] : {std::pair{y - 1, x}, {y + 1, x}, {y, x - 1}, {y, x + 1}})
            if (ny < height && nx < width && !best[ny][nx])
                queue.emplace(cost + (grid[ny][nx] - '0'), ny, nx);
    }
    std::cout << best.back().back().value() << '\n';
}
