#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    int side = argc > 1 ? atoi(argv[1]) : 30000;
    int bytes = side * side * 4;
    printf("%d bytes\n", bytes);
}
