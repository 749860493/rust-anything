#include <stdio.h>

int main(int argc, char **argv) {
    int discount;
    if (argc > 1)
        discount = 10;
    printf("%s pays %d\n", argv[0] ? "Ada" : "", 100 - discount);
}
