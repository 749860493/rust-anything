#include "files.hpp"
#include <algorithm>
#include <cstdio>

struct Sale {
    long long id;
    std::string day, country, product;
    double amount;
};

int main(int argc, char **argv) {
    auto file = open(argc, argv, 1);
    std::vector<Sale> sales;
    std::string line;
    std::getline(file, line);
    while (std::getline(file, line)) {
        std::string_view rest = line;
        auto id = cut(rest, ','), day = cut(rest, ','), country = cut(rest, ','), product = cut(rest, ',');
        sales.push_back({number<long long>(id), std::string(day), std::string(country), std::string(product), number<double>(rest)});
    }
    std::ranges::sort(sales, [](const Sale &a, const Sale &b) { return a.amount != b.amount ? a.amount > b.amount : a.id < b.id; });
    for (std::size_t i = 0; i < 20 && i < sales.size(); i++)
        std::printf("%lld %s %s %s %.2f\n", sales[i].id, sales[i].day.c_str(), sales[i].country.c_str(), sales[i].product.c_str(), sales[i].amount);
}
