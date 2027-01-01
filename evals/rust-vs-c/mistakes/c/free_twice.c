#include <stdio.h>
#include <stdlib.h>

static void show(char *name) {
    puts(name);
    free(name);
}

int main(void) {
    char *name = malloc(8);
    snprintf(name, 8, "Ada");
    show(name);
    free(name);
    puts("done");
}
