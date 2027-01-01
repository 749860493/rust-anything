#include "common.h"

struct sale {
    long long id;
    char *day, *country, *product;
    double amount;
};

static int compare(const void *left, const void *right) {
    const struct sale *a = left, *b = right;
    if (a->amount != b->amount)
        return a->amount < b->amount ? 1 : -1;
    return (a->id > b->id) - (a->id < b->id);
}

int main(int argc, char **argv) {
    FILE *file = open_file(argc, argv, 1);
    char *line = NULL;
    size_t space = 0, count = 0, room = 0;
    struct sale *sales = NULL;
    if (getline(&line, &space, file) < 0)
        return 1;
    while (getline(&line, &space, file) > 0) {
        char *rest = line;
        char *id = strsep(&rest, ","), *day = strsep(&rest, ","), *country = strsep(&rest, ","), *product = strsep(&rest, ",");
        if (!rest) {
            fputs("not a sale\n", stderr);
            return 1;
        }
        if (count == room) {
            room = room ? room * 2 : 1024;
            sales = must(realloc(sales, room * sizeof *sales), "memory");
        }
        sales[count++] = (struct sale){
            .id = strtoll(id, NULL, 10),
            .day = must(strdup(day), "memory"),
            .country = must(strdup(country), "memory"),
            .product = must(strdup(product), "memory"),
            .amount = strtod(rest, NULL),
        };
    }
    qsort(sales, count, sizeof *sales, compare);
    for (size_t i = 0; i < 20 && i < count; i++)
        printf("%lld %s %s %s %.2f\n", sales[i].id, sales[i].day, sales[i].country, sales[i].product, sales[i].amount);
}
