#include <stdio.h>

enum plan { FREE, PRO, TEAM };

static int price(enum plan plan) {
    switch (plan) {
    case FREE:
        return 0;
    case PRO:
        return 19;
    }
    return -1;
}

int main(void) {
    printf("%d\n", price(TEAM));
}
