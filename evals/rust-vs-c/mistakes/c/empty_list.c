#include <stdio.h>

int main(int argc, char **argv) {
    int total = 0, count = argc - 1;
    for (int i = 1; i < argc; i++)
        total += argv[i][0] - '0';
    printf("average %d\n", total / count);
}
