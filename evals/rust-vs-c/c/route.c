#include "common.h"

struct spot {
    uint32_t cost;
    size_t y, x;
};

struct queue {
    struct spot *spots;
    size_t used, room;
};

static bool before(struct spot a, struct spot b) {
    if (a.cost != b.cost)
        return a.cost < b.cost;
    return a.y != b.y ? a.y < b.y : a.x < b.x;
}

static void push(struct queue *queue, struct spot spot) {
    if (queue->used == queue->room) {
        queue->room = queue->room ? queue->room * 2 : 1024;
        queue->spots = must(realloc(queue->spots, queue->room * sizeof *queue->spots), "memory");
    }
    size_t at = queue->used++;
    while (at > 0 && before(spot, queue->spots[(at - 1) / 2])) {
        queue->spots[at] = queue->spots[(at - 1) / 2];
        at = (at - 1) / 2;
    }
    queue->spots[at] = spot;
}

static struct spot pop(struct queue *queue) {
    struct spot first = queue->spots[0], last = queue->spots[--queue->used];
    size_t at = 0;
    for (;;) {
        size_t child = 2 * at + 1;
        if (child >= queue->used)
            break;
        if (child + 1 < queue->used && before(queue->spots[child + 1], queue->spots[child]))
            child++;
        if (!before(queue->spots[child], last))
            break;
        queue->spots[at] = queue->spots[child];
        at = child;
    }
    queue->spots[at] = last;
    return first;
}

int main(int argc, char **argv) {
    size_t size;
    char *grid = read_file(open_file(argc, argv, 1), &size);
    size_t width = strcspn(grid, "\n"), height = size / (width + 1);
    uint32_t *best = must(malloc(width * height * sizeof *best), "memory");
    for (size_t i = 0; i < width * height; i++)
        best[i] = UINT32_MAX;
    struct queue queue = {0};
    push(&queue, (struct spot){0, 0, 0});
    while (queue.used) {
        struct spot spot = pop(&queue);
        if (best[spot.y * width + spot.x] != UINT32_MAX)
            continue;
        best[spot.y * width + spot.x] = spot.cost;
        size_t next[4][2] = {{spot.y - 1, spot.x}, {spot.y + 1, spot.x}, {spot.y, spot.x - 1}, {spot.y, spot.x + 1}};
        for (int i = 0; i < 4; i++) {
            size_t y = next[i][0], x = next[i][1];
            if (y < height && x < width && best[y * width + x] == UINT32_MAX)
                push(&queue, (struct spot){spot.cost + (uint32_t)(grid[y * (width + 1) + x] - '0'), y, x});
        }
    }
    printf("%u\n", best[width * height - 1]);
}
