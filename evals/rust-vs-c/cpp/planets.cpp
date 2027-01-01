#include <array>
#include <charconv>
#include <cmath>
#include <iostream>
#include <span>
#include <string>
#include <string_view>

struct Body {
    double x, y, z, vx, vy, vz, mass;
};

void step(std::span<Body> bodies, double dt) {
    for (std::size_t i = 0; i < bodies.size(); i++) {
        Body &a = bodies[i];
        for (Body &b : bodies.subspan(i + 1)) {
            double dx = a.x - b.x, dy = a.y - b.y, dz = a.z - b.z;
            double squared = dx * dx + dy * dy + dz * dz;
            double pull = dt / (squared * std::sqrt(squared));
            a.vx -= dx * b.mass * pull;
            a.vy -= dy * b.mass * pull;
            a.vz -= dz * b.mass * pull;
            b.vx += dx * a.mass * pull;
            b.vy += dy * a.mass * pull;
            b.vz += dz * a.mass * pull;
        }
    }
    for (Body &body : bodies) {
        body.x += dt * body.vx;
        body.y += dt * body.vy;
        body.z += dt * body.vz;
    }
}

double energy(std::span<const Body> bodies) {
    double total = 0.0;
    for (const Body &body : bodies)
        total += 0.5 * body.mass * (body.vx * body.vx + body.vy * body.vy + body.vz * body.vz);
    for (std::size_t i = 0; i < bodies.size(); i++) {
        const Body &a = bodies[i];
        for (const Body &b : bodies.subspan(i + 1)) {
            double dx = a.x - b.x, dy = a.y - b.y, dz = a.z - b.z;
            total -= a.mass * b.mass / std::sqrt(dx * dx + dy * dy + dz * dz);
        }
    }
    return total;
}

void print(double number) {
    std::array<char, 32> text;
    auto end = std::to_chars(text.data(), text.data() + text.size(), number).ptr;
    std::cout << std::string_view(text.data(), end) << '\n';
}

int main(int argc, char **argv) {
    std::array<Body, 5> bodies{{
        {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 39.47841760435743},
        {4.84143144, -1.16032004, -0.10362204, 0.60632639, 2.81198684, -0.02521836, 0.03769367},
        {8.34336671, 4.12479856, -0.4035234, -1.01077434, 1.82566237, 0.00841576, 0.01128633},
        {12.89436956, -15.11115140, -0.22330757, 1.08279100, 0.86871301, -0.01083263, 0.00172372},
        {15.37969711, -25.91931460, 0.17925877, 0.97909073, 0.59469899, -0.03475595, 0.00203368},
    }};
    long steps = argc > 1 ? std::stol(argv[1]) : 0;
    print(energy(bodies));
    for (long i = 0; i < steps; i++)
        step(bodies, 0.01);
    print(energy(bodies));
}
