#include <array>
#include <iostream>
#include <string_view>
#include <thread>

int main() {
    std::array<long, 2> votes{};
    std::string_view ballots = "abbabaabbabaabbabaab";
    auto count = [&] {
        for (char ballot : ballots)
            for (int i = 0; i < 100000; i++)
                votes[(ballot + i) % 2]++;
    };
    std::thread one(count), two(count);
    one.join();
    two.join();
    std::cout << votes[0] + votes[1] << " votes\n";
}
