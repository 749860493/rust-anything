#include "common.h"

struct entry {
    char *key;
    uint64_t hash;
    double sum;
    long long count, extra;
};

struct table {
    struct entry *entries;
    size_t used, room;
};

static inline uint64_t hash_of(const char *text, size_t length) {
    uint64_t hash = 14695981039346656037u;
    for (size_t i = 0; i < length; i++)
        hash = (hash ^ (unsigned char)text[i]) * 1099511628211u;
    return hash ^ (hash >> 32);
}

static inline struct entry *place(struct table *table, uint64_t hash, const char *key, size_t length) {
    size_t at = hash & (table->room - 1);
    while (table->entries[at].key) {
        struct entry *entry = &table->entries[at];
        if (entry->hash == hash && strncmp(entry->key, key, length) == 0 && entry->key[length] == '\0')
            break;
        at = (at + 1) & (table->room - 1);
    }
    return &table->entries[at];
}

static inline struct entry *find(struct table *table, const char *key, size_t length) {
    if (table->used * 4 >= table->room * 3) {
        struct table bigger = {.used = table->used, .room = table->room ? table->room * 2 : 64};
        bigger.entries = must(calloc(bigger.room, sizeof *bigger.entries), "memory");
        for (size_t i = 0; i < table->room; i++) {
            struct entry old = table->entries[i];
            if (old.key)
                *place(&bigger, old.hash, old.key, strlen(old.key)) = old;
        }
        free(table->entries);
        *table = bigger;
    }
    uint64_t hash = hash_of(key, length);
    struct entry *entry = place(table, hash, key, length);
    if (!entry->key) {
        entry->key = must(strndup(key, length), "memory");
        entry->hash = hash;
        table->used++;
    }
    return entry;
}

static inline void sort_table(struct table *table, int (*compare)(const void *, const void *)) {
    size_t kept = 0;
    for (size_t i = 0; i < table->room; i++)
        if (table->entries[i].key)
            table->entries[kept++] = table->entries[i];
    qsort(table->entries, kept, sizeof *table->entries, compare);
}

static inline int by_key(const void *a, const void *b) {
    return strcmp(((const struct entry *)a)->key, ((const struct entry *)b)->key);
}
