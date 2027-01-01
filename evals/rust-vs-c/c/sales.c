#include "table.h"

int main(int argc, char **argv) {
    FILE *file = open_file(argc, argv, 1);
    char *line = NULL;
    size_t space = 0;
    struct table totals = {0};
    if (getline(&line, &space, file) < 0)
        return 1;
    while (getline(&line, &space, file) > 0) {
        char *rest = line;
        strsep(&rest, ",");
        strsep(&rest, ",");
        char *country = strsep(&rest, ",");
        strsep(&rest, ",");
        if (!rest) {
            fputs("not a sale\n", stderr);
            return 1;
        }
        find(&totals, country, strlen(country))->sum += strtod(rest, NULL);
    }
    sort_table(&totals, by_key);
    for (size_t i = 0; i < totals.used; i++)
        printf("%s %.2f\n", totals.entries[i].key, totals.entries[i].sum);
}
