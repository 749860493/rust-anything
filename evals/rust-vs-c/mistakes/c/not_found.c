#include <stdio.h>
#include <string.h>

static const char *phone_of(const char *name) {
    return strcmp(name, "Ada") == 0 ? "555-0100" : NULL;
}

int main(int argc, char **argv) {
    const char *phone = phone_of(argc > 1 ? argv[1] : "Bob");
    printf("%zu digits\n", strlen(phone));
}
