#include "table.h"

static int by_count(const void *left, const void *right) {
    const struct entry *a = left, *b = right;
    if (a->count != b->count)
        return a->count < b->count ? 1 : -1;
    return strcmp(a->key, b->key);
}

int main(int argc, char **argv) {
    FILE *file = open_file(argc, argv, 1);
    char *line = NULL;
    size_t space = 0;
    struct table counts = {0};
    while (getline(&line, &space, file) > 0) {
        for (char *word = line + strspn(line, " \t\r\n"); *word;) {
            size_t length = strcspn(word, " \t\r\n");
            find(&counts, word, length)->count++;
            word += length;
            word += strspn(word, " \t\r\n");
        }
    }
    sort_table(&counts, by_count);
    for (size_t i = 0; i < 20 && i < counts.used; i++)
        printf("%s %lld\n", counts.entries[i].key, counts.entries[i].count);
}
