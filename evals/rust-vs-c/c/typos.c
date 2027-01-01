#include "common.h"

struct words {
    char **items;
    size_t count;
};

static struct words split(char *text) {
    struct words words = {0};
    size_t room = 0;
    char *rest = NULL;
    for (char *word = strtok_r(text, " \t\r\n", &rest); word; word = strtok_r(NULL, " \t\r\n", &rest)) {
        if (words.count == room) {
            room = room ? room * 2 : 64;
            words.items = must(realloc(words.items, room * sizeof *words.items), "memory");
        }
        words.items[words.count++] = word;
    }
    return words;
}

static size_t distance(const char *a, const char *b) {
    size_t length = strlen(b);
    size_t *row = must(malloc((length + 1) * sizeof *row), "memory");
    for (size_t j = 0; j <= length; j++)
        row[j] = j;
    for (size_t i = 0; a[i]; i++) {
        size_t corner = i;
        row[0] = i + 1;
        for (size_t j = 0; j < length; j++) {
            size_t best = corner + (a[i] != b[j]);
            corner = row[j + 1];
            if (row[j] + 1 < best)
                best = row[j] + 1;
            if (corner + 1 < best)
                best = corner + 1;
            row[j + 1] = best;
        }
    }
    size_t last = row[length];
    free(row);
    return last;
}

static const char *closest(const char *typo, struct words words) {
    const char *found = NULL;
    size_t least = SIZE_MAX;
    for (size_t i = 0; i < words.count; i++) {
        size_t far = distance(typo, words.items[i]);
        if (far < least) {
            least = far;
            found = words.items[i];
        }
    }
    return found;
}

int main(int argc, char **argv) {
    size_t size;
    struct words words = split(read_file(open_file(argc, argv, 1), &size));
    struct words typos = split(read_file(open_file(argc, argv, 2), &size));
    for (size_t i = 0; i < typos.count; i++)
        printf("%s %s\n", typos.items[i], closest(typos.items[i], words));
}
