#include <stdio.h>

static char *greeting(const char *name) {
    char text[32];
    snprintf(text, sizeof text, "hello %s", name);
    return text;
}

int main(void) {
    puts(greeting("Ada"));
}
