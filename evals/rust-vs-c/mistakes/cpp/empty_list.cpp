#include <iostream>
#include <numeric>
#include <string>
#include <vector>

int main(int argc, char **argv) {
    std::vector<int> grades;
    for (int i = 1; i < argc; i++)
        grades.push_back(std::stoi(argv[i]));
    int total = std::accumulate(grades.begin(), grades.end(), 0);
    std::cout << "average " << total / static_cast<int>(grades.size()) << '\n';
}
