#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int *prices = calloc(2, sizeof *prices);
    prices[0] = 10;
    int *first = &prices[0];
    prices = realloc(prices, 10000 * sizeof *prices);
    int *other = calloc(2, sizeof *other);
    other[0] = 99;
    printf("%d %d\n", *first, prices[0]);
}
