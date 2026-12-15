// Test-only decoder for the hex capture. Empty fields are significant.
#define _GNU_SOURCE 1
#define _DARWIN_C_SOURCE 1
#include "port.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint8_t digit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    assert(c >= 'a' && c <= 'f');
    return c - 'a' + 10;
}

static uint8_t byte(const char *s) {
    return digit(s[0]) * 16 + digit(s[1]);
}

static void compare(uint32_t *h, uint32_t cap, uint32_t at, const char *s) {
    assert(at < cap && h[at] < cap - at);
    assert(strlen(s) == 2 * h[at]);
    for (uint32_t i = 0; i < h[at]; i++) assert(h[at + 1 + i] == byte(s + 2 * i));
}

int main(int argc, char **argv) {
    assert(argc == 2);
    FILE *f = fopen(argv[1], "r");
    assert(f);
    uint32_t cap = 4096, count = 0, words = 0;
    uint32_t *heap = calloc(cap, sizeof *heap), *plan = NULL;
    char *line = NULL;
    size_t size = 0;
    while (getline(&line, &size, f) > 0) {
        char *cursor = line;
        char *kind = strsep(&cursor, " ");
        char *arg = strsep(&cursor, " \n");
        if (!strcmp(kind, "plan")) {
            assert(strlen(arg) % 8 == 0);
            words = strlen(arg) / 8;
            plan = realloc(plan, words * sizeof *plan);
            for (uint32_t i = 0; i < words; i++) {
                plan[i] = 0;
                for (unsigned j = 0; j < 4; j++)
                    plan[i] |= (uint32_t)byte(arg + 8*i + 2*j) << (8*j);
            }
            continue;
        }
        assert(!strcmp(kind, "url") && words);
        char *raw = strsep(&cursor, " ");
        uint32_t code = atoi(strsep(&cursor, " "));
        char *text = strsep(&cursor, " ");
        char *fix = strsep(&cursor, "\n");
        uint32_t n = strlen(raw) / 2, v;
        for (uint32_t j = 0; j < n; j++) raw[j] = byte(raw + 2*j);
        for (;;) {
            assert(!laser_cr_canonical((LaserSliceU32){plan, words},
                (LaserSliceU8){(uint8_t *)raw, n}, atoi(arg),
                (LaserSliceU8){(uint8_t *)"", 0}, (LaserMutSliceU32){heap, cap}, &v));
            if (!heap[1]) break;
            assert(cap < UINT32_MAX / 2);
            cap *= 2;
            heap = realloc(heap, cap * sizeof *heap);
            assert(heap);
        }
        assert(heap[2] == code);
        compare(heap, cap, code ? heap[3] : v, text);
        if (code) compare(heap, cap, heap[4], fix);
        count++;
    }
    assert(feof(f));
    free(line);
    free(plan);
    free(heap);
    fclose(f);
    printf("%u\n", count);
}
