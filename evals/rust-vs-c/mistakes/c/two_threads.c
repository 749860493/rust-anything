#include <pthread.h>
#include <stdio.h>

static long votes[2];

static void *count(void *ballots) {
    for (const char *ballot = ballots; *ballot; ballot++)
        for (int i = 0; i < 100000; i++)
            votes[(*ballot + i) % 2]++;
    return NULL;
}

int main(void) {
    char ballots[] = "abbabaabbabaabbabaab";
    pthread_t one, two;
    pthread_create(&one, NULL, count, ballots);
    pthread_create(&two, NULL, count, ballots);
    pthread_join(one, NULL);
    pthread_join(two, NULL);
    printf("%ld votes\n", votes[0] + votes[1]);
}
