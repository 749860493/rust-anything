#include "table.h"

int main(int argc, char **argv) {
    FILE *file = open_file(argc, argv, 1);
    char *line = NULL;
    size_t space = 0;
    struct table paths = {0};
    while (getline(&line, &space, file) > 0) {
        char *rest = line, *fields[10] = {0};
        for (int i = 0; i < 10 && rest; i++)
            fields[i] = strsep(&rest, " ");
        if (!fields[9]) {
            fputs("not a request\n", stderr);
            return 1;
        }
        struct entry *entry = find(&paths, fields[6], strlen(fields[6]));
        entry->count += strtoll(fields[9], NULL, 10);
        entry->extra += strcmp(fields[8], "500") >= 0;
    }
    sort_table(&paths, by_key);
    for (size_t i = 0; i < paths.used; i++)
        printf("%s %lld %lld\n", paths.entries[i].key, paths.entries[i].count, paths.entries[i].extra);
}
