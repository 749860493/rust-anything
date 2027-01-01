#include <charconv>
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

inline std::ifstream open(int argc, char **argv, int number) {
    if (argc <= number)
        throw std::runtime_error("no file");
    std::ifstream file(argv[number], std::ios::binary);
    if (!file)
        throw std::runtime_error(argv[number]);
    return file;
}

inline std::string_view cut(std::string_view &rest, char separator) {
    auto end = rest.find(separator);
    auto part = rest.substr(0, end);
    rest = end == std::string_view::npos ? std::string_view{} : rest.substr(end + 1);
    return part;
}

template <typename Number>
Number number(std::string_view text) {
    Number value;
    auto [end, error] = std::from_chars(text.data(), text.data() + text.size(), value);
    if (error != std::errc{} || end != text.data() + text.size())
        throw std::runtime_error("not a number");
    return value;
}

struct Hash {
    using is_transparent = void;
    std::size_t operator()(std::string_view text) const { return std::hash<std::string_view>{}(text); }
};
