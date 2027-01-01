#define _DEFAULT_SOURCE
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static inline void *must(void *pointer, const char *what) {
    if (!pointer) {
        perror(what);
        exit(1);
    }
    return pointer;
}

static inline FILE *open_file(int argc, char **argv, int number) {
    if (argc <= number) {
        fputs("no file\n", stderr);
        exit(1);
    }
    return must(fopen(argv[number], "r"), argv[number]);
}

static inline char *read_file(FILE *file, size_t *size) {
    size_t room = 1 << 16, used = 0, got;
    char *text = must(malloc(room), "memory");
    while ((got = fread(text + used, 1, room - used - 1, file)) > 0) {
        used += got;
        if (used == room - 1) {
            room *= 2;
            text = must(realloc(text, room), "memory");
        }
    }
    fclose(file);
    text[used] = '\0';
    *size = used;
    return text;
}
