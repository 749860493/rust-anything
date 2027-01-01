#include <stdio.h>
#include <stdlib.h>

struct server {
    char message[8];
    char password[16];
};

int main(int argc, char **argv) {
    struct server server = {"hello", "hunter2"};
    size_t asked = argc > 1 ? strtoul(argv[1], NULL, 10) : 16;
    fwrite(server.message, 1, asked, stdout);
    puts("");
}
