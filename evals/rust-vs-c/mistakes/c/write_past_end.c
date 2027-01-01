#include <stdio.h>
#include <stdlib.h>

struct user {
    int scores[4];
    int admin;
};

int main(int argc, char **argv) {
    struct user user = {0};
    int count = argc > 1 ? atoi(argv[1]) : 5;
    for (int i = 0; i < count; i++)
        user.scores[i] = 1;
    puts(user.admin ? "admin" : "guest");
}
