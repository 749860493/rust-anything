#include "common.h"

static int compare(const void *a, const void *b) {
    return strcmp(*(char *const *)a, *(char *const *)b);
}

int main(int argc, char **argv) {
    size_t size, count = 0, room = 1024;
    char *text = read_file(open_file(argc, argv, 1), &size);
    char **lines = must(malloc(room * sizeof *lines), "memory");
    for (char *line = text; line < text + size;) {
        char *end = strchr(line, '\n');
        if (count == room)
            lines = must(realloc(lines, (room *= 2) * sizeof *lines), "memory");
        lines[count++] = line;
        if (!end)
            break;
        *end = '\0';
        line = end + 1;
    }
    qsort(lines, count, sizeof *lines, compare);
    for (size_t i = 0; i < count; i++)
        puts(lines[i]);
}
