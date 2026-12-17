// @ref LLP 0049.007#trial — one reset and one checked result per call.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef uint64_t call(uint64_t *, uint32_t);
extern call direct, helper, shared, rust_compact, narrow, tuned, expert;
static call *const arms[] = {
    direct, helper, shared, rust_compact, narrow, tuned, expert, direct
};
enum { COUNT = sizeof arms / sizeof *arms, WORDS = 32768, MAX = 4096 };
static uint64_t input[WORDS], answer[WORDS], buffer[WORDS + 2], results[WORDS / 31];
static uint64_t counts[WORDS / 31], seed;
static const uint64_t guard = UINT64_C(0x72f05cd8b97707c3);

static uint64_t next(void) {
    seed ^= seed << 13;
    seed ^= seed >> 7;
    seed ^= seed << 17;
    return seed;
}

static void read_exact(uint64_t *p, size_t count) {
    if (fread(p, sizeof *p, count, stdin) != count) abort();
}

static void reset(size_t words) {
    buffer[0] = buffer[words + 1] = guard;
    memcpy(buffer + 1, input, words * 8);
}

static void verify(size_t words) {
    if (buffer[0] != guard || buffer[words + 1] != guard ||
        memcmp(buffer + 1, answer, words * 8)) abort();
}

static void examples(void) {
    for (int j = 0; j < 2187; j++) {
        uint64_t n, live;
        read_exact(&n, 1);
        read_exact(&live, 1);
        if (n > MAX || live > n) abort();
        read_exact(input, n);
        read_exact(answer, n);
        for (int a = 0; a < COUNT; a++) {
            reset(n);
            if (arms[a](buffer + 1, n) != live) abort();
            verify(n);
        }
    }
    if (getchar() != EOF) abort();
}

static void measure(unsigned n, unsigned rate, unsigned offset) {
    const unsigned batch = WORDS / n, words = batch * n;
    uint64_t times[COUNT] = {0};
    // Generate a new batch for every pass. Each arm gets the same inputs,
    // alignment and base. The reverse pass gives each arm the opposite rank.
    for (unsigned pass = 0; pass < 2 * COUNT + 1; pass++) {
        for (unsigned i = 0; i < words; i++) {
            uint64_t x = next();
            input[i] = (x >> 61) < rate ? x : 0;
        }
        memcpy(answer, input, words * 8);
        for (unsigned i = 0; i < batch; i++) {
            unsigned out = i * n;
            for (unsigned j = 0; j < n; j++) {
                uint64_t x = input[i * n + j];
                if (x) answer[out++] = x;
            }
            counts[i] = out - i * n;
        }
        for (unsigned rank = 0; rank < COUNT; rank++) {
            unsigned a = (pass + offset + (pass > COUNT ? COUNT - 1 - rank : rank)) % COUNT;
            call *fn = arms[a];
            reset(words);
            uint64_t start = clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
            for (unsigned j = 0; j < batch; j++)
                results[j] = fn(buffer + 1 + j * n, n);
            uint64_t end = clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
            if (pass) times[a] += end - start;
            if (memcmp(results, counts, batch * 8)) abort();
            verify(words);
        }
    }
    printf("%u,%u,%u", n, rate, batch * 2 * COUNT);
    for (unsigned a = 0; a < COUNT; a++) printf(",%" PRIu64, times[a]);
    putchar('\n');
}

int main(int argc, char **argv) {
    if (argc == 1) { examples(); return 0; }
    unsigned trial = atoi(argv[1]);
    seed = UINT64_C(0xfe34f578ce51aa6b) * (trial + 1);
    const unsigned sizes[] = {31,512,4096}, rates[] = {8,4,1};
    for (unsigned i = 0; i < 9; i++) {
        unsigned j = (trial + i) % 9;
        measure(sizes[j / 3], rates[j % 3], trial);
    }
}
