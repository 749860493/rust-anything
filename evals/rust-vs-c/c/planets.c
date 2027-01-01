#include "common.h"
#include <math.h>

struct body {
    double x, y, z, vx, vy, vz, mass;
};

static void step(struct body *bodies, int count, double dt) {
    for (int i = 0; i < count; i++) {
        struct body *a = &bodies[i];
        for (int j = i + 1; j < count; j++) {
            struct body *b = &bodies[j];
            double dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
            double squared = dx * dx + dy * dy + dz * dz;
            double pull = dt / (squared * sqrt(squared));
            a->vx -= dx * b->mass * pull;
            a->vy -= dy * b->mass * pull;
            a->vz -= dz * b->mass * pull;
            b->vx += dx * a->mass * pull;
            b->vy += dy * a->mass * pull;
            b->vz += dz * a->mass * pull;
        }
    }
    for (int i = 0; i < count; i++) {
        struct body *body = &bodies[i];
        body->x += dt * body->vx;
        body->y += dt * body->vy;
        body->z += dt * body->vz;
    }
}

static double energy(const struct body *bodies, int count) {
    double total = 0.0;
    for (int i = 0; i < count; i++) {
        const struct body *body = &bodies[i];
        total += 0.5 * body->mass * (body->vx * body->vx + body->vy * body->vy + body->vz * body->vz);
    }
    for (int i = 0; i < count; i++) {
        for (int j = i + 1; j < count; j++) {
            const struct body *a = &bodies[i], *b = &bodies[j];
            double dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
            total -= a->mass * b->mass / sqrt(dx * dx + dy * dy + dz * dz);
        }
    }
    return total;
}

static void print_shortest(double number) {
    char text[32];
    for (int digits = 1; digits <= 17; digits++) {
        snprintf(text, sizeof text, "%.*g", digits, number);
        if (strtod(text, NULL) == number)
            break;
    }
    puts(text);
}

int main(int argc, char **argv) {
    struct body bodies[] = {
        {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 39.47841760435743},
        {4.84143144, -1.16032004, -0.10362204, 0.60632639, 2.81198684, -0.02521836, 0.03769367},
        {8.34336671, 4.12479856, -0.4035234, -1.01077434, 1.82566237, 0.00841576, 0.01128633},
        {12.89436956, -15.11115140, -0.22330757, 1.08279100, 0.86871301, -0.01083263, 0.00172372},
        {15.37969711, -25.91931460, 0.17925877, 0.97909073, 0.59469899, -0.03475595, 0.00203368},
    };
    int count = sizeof bodies / sizeof *bodies;
    long steps = argc > 1 ? strtol(argv[1], NULL, 10) : 0;
    print_shortest(energy(bodies, count));
    for (long i = 0; i < steps; i++)
        step(bodies, count, 0.01);
    print_shortest(energy(bodies, count));
}
