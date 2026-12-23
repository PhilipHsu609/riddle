#include <fmt/core.h>

#include <algorithm>
#include <array>
#include <ranges>

constexpr int N = 1000;

int cycle(int d) {
    std::array<int, N> first{};
    int r = 1;
    int i = 0;

    while (r != 0 && first[r] == 0) {
        first[r] = ++i;
        r = r * 10 % d;
    }

    return r == 0 ? 0 : i + 1 - first[r];
}

int main() {
    auto max_d = std::ranges::max_element(std::views::iota(1, N), {}, cycle);
    fmt::print("{}\n", *max_d);
    return 0;
}
