// @ref LLP 0049.013#decision-before-measurement — every implementation
// sees the same shared words. Count one pixel at a time outside timing.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { const uint64_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
typedef Pair (*Checked)(Slice, Slice);
typedef uint32_t (*Raw)(const uint8_t *, const uint8_t *, int);
extern Pair blue_value_different(Slice, Slice);
extern Pair gold_value_different(Slice, Slice);
extern Pair portable_blue_value_different(Slice, Slice);
extern Pair portable_gold_value_different(Slice, Slice);
extern Pair natural(Slice, Slice);
extern Pair tuned(Slice, Slice);
extern uint32_t HammingDistance_NEON(const uint8_t *, const uint8_t *, int);
extern uint32_t HammingDistance_NEON_DotProd(const uint8_t *, const uint8_t *, int);

static Pair dispatch(Raw f, Slice a, Slice b) {
    if (a.len != b.len || a.len % 4) return (Pair){4, 0};
    uint64_t total = 0;
    for (uint32_t i = 0; i < a.len;) {
        uint32_t n = a.len - i > 4096 ? 4096 : a.len - i;
        total += f((const uint8_t *)(a.ptr+i), (const uint8_t *)(b.ptr+i), 8*n);
        i += n;
    }
    return (Pair){0, total};
}
Pair guarded(Slice a, Slice b) { return dispatch(HammingDistance_NEON, a, b); }
Pair guarded_dot(Slice a, Slice b) { return dispatch(HammingDistance_NEON_DotProd, a, b); }

typedef struct { const char *name; Checked f; Raw direct; } Arm;
static const Arm arms[] = {
    {"blue", blue_value_different, 0}, {"gold", gold_value_different, 0},
    {"natural", natural, 0}, {"tuned", tuned, 0},
    {"guard", guarded, 0}, {"guard_dot", guarded_dot, 0},
    {"neon", 0, HammingDistance_NEON}, {"dot", 0, HammingDistance_NEON_DotProd},
    {"blue_repeat", blue_value_different, 0},
    {"pblue", portable_blue_value_different, 0}, {"pgold", portable_gold_value_different, 0}
};
enum { N = sizeof(arms)/sizeof(*arms), CAP = 16384+128 };
static _Alignas(64) uint64_t a[CAP], b[CAP], save_a[CAP], save_b[CAP];
static unsigned cases;

static void fill(uint64_t seed) {
    for (int i = 0; i < CAP; i++) {
        seed = seed*6364136223846793005ULL + 1;
        a[i] = seed;
        seed = seed*6364136223846793005ULL + 1;
        b[i] = seed ^ (seed >> 25);
    }
}
static void save(void) {
    memcpy(save_a, a, sizeof a);
    memcpy(save_b, b, sizeof b);
}
static void unchanged(void) {
    assert(!memcmp(save_a, a, sizeof a));
    assert(!memcmp(save_b, b, sizeof b));
}

static uint64_t pixels(Slice x, Slice y) {
    uint64_t total = 0;
    for (uint32_t i = 0; i < x.len; i++)
        for (unsigned bit = 0; bit < 64; bit++)
            total += ((x.ptr[i] >> bit) & 1) != ((y.ptr[i] >> bit) & 1);
    return total;
}

static void check(Slice x, Slice y) {
    unsigned bad = x.len != y.len || x.len % 4;
    uint64_t want = bad ? 0 : pixels(x, y);
    for (int i = 0; i < N; i++) {
        if (arms[i].direct && (bad || !x.len || x.len > 4096)) continue;
        Pair r = arms[i].f ? arms[i].f(x,y) : (Pair){0,arms[i].direct(
            (const uint8_t *)x.ptr, (const uint8_t *)y.ptr, 8*x.len)};
        if (r.status != (bad ? 4u : 0u) || r.value != want) {
            fprintf(stderr, "%s failed %u/%u expected %llu got %llu/%llu\n",
                    arms[i].name, x.len, y.len, want, r.status, r.value);
            abort();
        }
    }
    cases++;
}

static void edges(void) {
    fill(5);
    save();
    for (unsigned n = 0; n <= 521; n++) {
        check((Slice){a,n}, (Slice){b,n});
        check((Slice){a+1,n}, (Slice){b+3,n});
        check((Slice){a,n}, (Slice){a,n});
        check((Slice){a+1,n}, (Slice){a,n});
        check((Slice){a,n+4}, (Slice){b,n});
        check((Slice){a,n}, (Slice){b,n+4});
    }
    unchanged();
    memset(a, 0, sizeof a);
    memset(b, 0, sizeof b);
    for (unsigned bit = 0; bit < 256; bit++) {
        b[bit/64] = 1ULL << (bit%64);
        check((Slice){a,4}, (Slice){b,4});
        b[bit/64] = 0;
    }
    memset(b, 255, sizeof b);
    save();
    unsigned sizes[] = {4, 56, 60, 64, 116, 120, 124, 128, 4092, 4096, 4100,
                        8188, 8192, 8196, 16384};
    for (unsigned i = 0; i < sizeof(sizes)/sizeof(*sizes); i++) {
        unsigned n = sizes[i];
        check((Slice){a+1,n}, (Slice){b+2,n});
        check((Slice){b,n}, (Slice){b+1,n});
    }
    unchanged();
    printf("%u cases\n",cases);
}

static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }

__attribute__((noinline))
static double measure(Arm t, Slice x, Slice y, unsigned reps, uint64_t want) {
    uint64_t total = 0, bad = 0;
    uint64_t start = now();
    if (t.f) {
        for (unsigned i = 0; i < reps; i++) {
            Pair p = t.f(x,y);
            bad |= p.status;
            total += p.value;
        }
    } else {
        for (unsigned i = 0; i < reps; i++)
            total += t.direct((const uint8_t *)x.ptr, (const uint8_t *)y.ptr, x.len*8);
    }
    uint64_t elapsed = now()-start;
    assert(!bad && total == want*reps);
    return (double)elapsed/reps;
}

int main(int argc, char **argv) {
    if (argc == 1) { edges(); return 0; }
    unsigned trial = (unsigned)atoi(argv[1]);
    fill(701 + trial);
    save();
    unsigned sizes[] = {32, 512, 4096, 32768};
    for (unsigned k = 0; k < 4; k++) {
        unsigned bytes = sizes[(k+trial)%4];
        Slice x = {a+(trial%2), bytes/8}, y = {b+((trial/2)%2), bytes/8};
        check(x,y);
        uint64_t want = pixels(x,y);
        for (int j = 0; j < N; j++) {
            int i = (trial/2 + j) % N;
            Arm t = arms[trial%2 ? N-1-i : i];
            measure(t,x,y,64,want);
            double ns = measure(t,x,y,8388608/bytes,want);
            printf("%u,%s,%.6f\n",bytes,t.name,ns);
            unchanged();
        }
    }
    return 0;
}
