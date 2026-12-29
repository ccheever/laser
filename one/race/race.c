// Time the same functions from several libraries in turn, on the same inputs. `race.py` builds the libraries and reads
// what this prints: a line for each run with its case, round, version, layout and nanoseconds for one call.
#include <dlfcn.h>
#include <pthread/qos.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64; typedef int64_t i64;
enum { VERSIONS = 24, LAYOUTS = 8, TEXTS = 1 << 15, LONG = 1 << 16, PIXELS = 4096, NUMBERS = 1 << 14, CELLS = 1000000, KEYS = 1 << 24, WANTED = 1 << 17, ROWS = 1 << 13, MEMORY = 1 << 12 };

static u64 rng = 88172645463325252u;
static u64 next(void) { return rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; }
// The time that this thread worked. Others want the same processors, and waiting for them says nothing about a program.
static double now(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return t.tv_sec * 1e9 + t.tv_nsec; }

static u8 *text, *ends, *lines; static u32 from[TEXTS], size[TEXTS], order[TEXTS];
static u8 *over, *under, *work; static u32 row[ROWS], wide[ROWS];
static u32 *numbers, *small_a, *small_b, *sums;
static u8 *cell, *record; static u16 *width; static u8 *kind, *line; static u64 *word, *start; static u32 *which;
static u64 *keys, *wanted;
static i64 *memory;
// For the two loops that somebody else chose. The numbers are those of their description: LLP 0065.002.008.
enum { WORDS = 3145728, OLD = 4259840, NURSERY = 65536, ARRAYS = 1024 };
static u32 *objects, *arrays, caches[48], *born_all, *born_few, *space, roots_all[16], roots_few[16], roots[16]; static u64 regs[16], out[3];

static void shuffle(u32 *x, u32 n) { for (u32 i = n; i > 1; i--) { u32 j = next() % i, t = x[i - 1]; x[i - 1] = x[j], x[j] = t; } }

// The bytecode of plain.lsrr.
enum { HALT, NUMBER, MOVE, ADD, SUB, MUL, REM, HALF, LESS, SAME, JUMP, LOAD, STORE, FILL };
#define I(op, a, b, c) ((u32)(op) | (u32)(a) << 8 | (u32)(b) << 16 | (u32)(u8)(c) << 24)
#define N(op, a, n) ((u32)(op) | (u32)(a) << 8 | (u32)(n) << 16)
// The sum of i * j % 1000 for all i and j below 450.
static const u32 grid[] = {
    N(NUMBER, 0, 0), N(NUMBER, 1, 1), N(NUMBER, 2, 450), N(NUMBER, 3, 1000), N(NUMBER, 4, 0), N(NUMBER, 7, 0),
    N(NUMBER, 5, 0),                                        // 6: j = 0
    I(MUL, 6, 4, 5), I(REM, 6, 6, 3), I(ADD, 0, 0, 6), I(ADD, 5, 5, 1), I(LESS, 5, 2, -5),
    I(ADD, 4, 4, 1), I(LESS, 4, 2, -8), I(HALT, 0, 0, 0) };
// How many primes are below 4,096, sixty times. `FILL` is the rare step.
static const u32 sieve[] = {
    N(NUMBER, 0, 0), N(NUMBER, 1, 1), N(NUMBER, 2, 4096), N(NUMBER, 3, 0), N(NUMBER, 9, 60), N(NUMBER, 8, 0),
    I(FILL, 0, 2, 0), N(NUMBER, 3, 0), N(NUMBER, 4, 2),     // 6: a new round
    I(LOAD, 5, 4, 0), I(LESS, 0, 5, 5),                     // 9: is it crossed out?
    I(ADD, 3, 3, 1), I(ADD, 6, 4, 4),
    I(LESS, 6, 2, 1), N(JUMP, 0, 16), N(JUMP, 0, 20),       // 13
    I(ADD, 4, 4, 1), I(LESS, 4, 2, -9), I(ADD, 8, 8, 1), N(JUMP, 0, 23),        // 16
    I(STORE, 1, 6, 0), I(ADD, 6, 6, 4), N(JUMP, 0, 13),     // 20: cross out
    I(LESS, 8, 9, 1), I(HALT, 3, 0, 0), N(JUMP, 0, 6) };    // 23
// The longest way down to 1 of all numbers below 6,000, where an even one is halved and an odd one becomes 3n + 1.
static const u32 hops[] = {
    N(NUMBER, 0, 0), N(NUMBER, 1, 1), N(NUMBER, 2, 2), N(NUMBER, 3, 3), N(NUMBER, 4, 6000), N(NUMBER, 5, 1),
    I(MOVE, 6, 5, 0), N(NUMBER, 7, 0),                      // 6: a new start
    I(SAME, 6, 1, 7), I(REM, 8, 6, 2), I(ADD, 7, 7, 1), I(SAME, 8, 1, 2), I(HALF, 6, 6, 1), N(JUMP, 0, 8), // 8
    I(MUL, 6, 6, 3), N(JUMP, 0, 21),                        // 14
    I(LESS, 0, 7, 1), N(JUMP, 0, 19), I(MOVE, 0, 7, 0),     // 16: is it longer?
    I(ADD, 5, 5, 1), N(JUMP, 0, 23),                        // 19
    I(ADD, 6, 6, 1), N(JUMP, 0, 8),                         // 21
    I(LESS, 5, 4, 1), I(HALT, 0, 0, 0), N(JUMP, 0, 6) };    // 23

typedef u32 (*Run)(const u8 *, u32, u64 *, u32, const u32 *, u32, const u32 *, u32, u32, u64 *, u32);
typedef u32 (*Collect)(u32 *, u32, u32, u32, u32, u32, u32 *, u32, const u32 *, u32);
typedef u32 (*Find)(const u8 *, u32); typedef void (*Blend)(u8 *, u32, const u8 *, u32); typedef u64 (*Total)(const u32 *, u32);
typedef void (*Adds)(u32 *, u32, const u32 *, u32, const u32 *, u32); typedef u64 (*Cells)(const u8 *, u32, u8);
typedef u64 (*Lookup)(const u64 *, u32, const u64 *, u32);
typedef u64 (*All)(const void *, u32, u8); typedef u64 (*Some)(const void *, u32, const u32 *, u32); typedef void (*Set)(void *, u32, const u32 *, u32);
typedef u64 (*AllColumns)(const u8 *, u32, const u8 *, u32, const u16 *, u32, const u64 *, u32, u8);
typedef u64 (*SomeColumns)(const u8 *, u32, const u8 *, u32, const u16 *, u32, const u64 *, u32, const u32 *, u32); typedef i64 (*Machine)(const u32 *, u32, i64 *, u32);

static u64 mixed(const void *p, u64 n) { u64 h = n; for (u64 i = 0; i < n; i++) h = (h ^ ((const u8 *)p)[i]) * 0x100000001b3u; return h; }
static u64 finds(void *f) { return ((Find)f)(text, LONG); }
static u64 finds_short(void *f) { u64 s = 0; for (u32 i = 0; i < TEXTS; i++) s += ((Find)f)(ends + from[order[i]], size[order[i]]); return s; }
static u64 counts(void *f) { return ((Find)f)(lines, LONG); }
static u64 counts_short(void *f) { u64 s = 0; for (u32 i = 0; i < TEXTS; i++) s += ((Find)f)(lines + from[order[i]] % (LONG - 64), size[order[i]]); return s; }
static u64 blends(void *f) { ((Blend)f)(work, PIXELS, over, PIXELS); return 0; }
static u64 blends_short(void *f) { for (u32 i = 0; i < ROWS; i++) ((Blend)f)(work + 4 * row[i], wide[i], over + 4 * row[i], wide[i]); return 0; }
static u64 totals(void *f) { return ((Total)f)(numbers, NUMBERS); }
static u64 addss(void *f) { ((Adds)f)(sums, NUMBERS, small_a, NUMBERS, small_b, NUMBERS); return 0; }
static u64 cells(void *f) { return ((Cells)f)(cell, CELLS, 2); }
static u64 cells_few(void *f) { return ((Cells)f)(cell, 1000, 2); }
static u64 records_all(void *f) { return ((All)f)(record, CELLS, 2); }
static u64 words_all(void *f) { return ((All)f)(word, CELLS, 2); }
static u64 columns_all(void *f) { return ((AllColumns)f)(kind, CELLS, line, CELLS, width, CELLS, start, CELLS, 2); }
static u64 records_some(void *f) { return ((Some)f)(record, CELLS, which, WANTED); }
static u64 words_some(void *f) { return ((Some)f)(word, CELLS, which, WANTED); }
static u64 columns_some(void *f) { return ((SomeColumns)f)(kind, CELLS, line, CELLS, width, CELLS, start, CELLS, which, WANTED); }
static u64 records_set(void *f) { ((Set)f)(record, CELLS, which, WANTED); return 0; }
static u64 words_set(void *f) { ((Set)f)(word, CELLS, which, WANTED); return 0; }
static u64 columns_set(void *f) { ((Set)f)(width, CELLS, which, WANTED); return 0; }
static u64 lookups(void *f) { return ((Lookup)f)(keys, KEYS, wanted, WANTED); }
static u64 lookups_small(void *f) { return ((Lookup)f)(keys, 1000, wanted, WANTED); }
static u64 grids(void *f) { return ((Machine)f)(grid, sizeof grid / 4, memory, MEMORY); }
static u64 sieves(void *f) { return ((Machine)f)(sieve, sizeof sieve / 4, memory, MEMORY); }
static u64 hopss(void *f) { return ((Machine)f)(hops, sizeof hops / 4, memory, MEMORY); }

#define REF(a) (0xfffe000000000000u | (a))
#define NOTHING 0xfff9800000000000u
static u64 real(double d) { u64 x; memcpy(&x, &d, 8); return x; }
static const u8 shapes[] = { 8, 0, 0,  8, 1, 0,  8, 4, 0,  0x46, 6, 3, 4,  0x42, 7, 6, 0, 0, 0,  0x42, 8, 6, 1, 0, 1,  0x42, 9, 6, 2, 0, 2,  0x15, 10, 7, 8,  0x15, 11, 8, 9,
    0x11, 10, 10, 11,  0x15, 11, 9, 7,  0x11, 10, 10, 11,  0x11, 0, 0, 10,  0x39, 4, 5, 0xd2, 0xff,  0x39, 1, 2, 0xca, 0xff,  0, 0 };
static const u8 handler[] = { 8, 0, 0,  8, 2, 0,  0x46, 5, 1, 2,  0x35, 5, 4, 16, 0,  0x24, 6, 5, 15,  0x13, 0, 0, 6,  0x30, 7, 0,  0x11, 0, 0, 5,  0x39, 2, 3, 0xe8, 0xff,  0, 0 };
static u64 runs(void *f) {
    for (u32 i = 0; i < 12; i++) regs[i] = NOTHING;
    regs[2] = real(10), regs[3] = REF(64), regs[5] = real(8192);
    u32 status = ((Run)f)(shapes, sizeof shapes, regs, 12, objects, 81946, caches, 48, 1000000, out, 3);
    return status == 0 && out[0] == real(82862080) && out[1] == 65 && out[2] == 918081 ? 1 : (u64)printf("bytecode long: %u %llx %llu %llu\n", status, out[0], out[1], out[2]) << 40;
}
static u64 runs_short(void *f) {
    double sum = 0;
    for (u32 k = 0; k < ARRAYS; k++) {
        for (u32 i = 0; i < 7; i++) regs[i] = NOTHING;
        regs[1] = REF(64 + 104 * k), regs[3] = real(16), regs[4] = real(50);
        double x; u32 status = ((Run)f)(handler, sizeof handler, regs, 7, arrays, 26640, 0, 0, 1000000, out, 3);
        memcpy(&x, out, 8), sum += x + 1000 * status;
    }
    return (u64)(i64)sum ^ out[2];
}
// Only what the clock may see. Before each run `lay` puts everything back, and what the nursery held is written again.
static void lay(const u32 *born, const u32 *from) { memcpy(space + NURSERY / 4, born + NURSERY / 4, 4 * WORDS - NURSERY), memcpy(roots, from, 64); }
static const u32 old_cells[] = { OLD };
static u64 moves(void *f, u32 old_start, u32 right) {
    u32 end = ((Collect)f)(space, WORDS, NURSERY, OLD, old_start, 4 * WORDS, roots, 16, old_cells, 1);
    if (end != right) printf("moving: %u, not %u\n", end, right);
    return end;
}
static u64 moves_all(void *f) { return moves(f, 4261904, 8454872); }
static u64 moves_few(void *f) { return moves(f, 4260880, 4293856); }
static void lay_all(void) { lay(born_all, roots_all); }
static void lay_few(void) { lay(born_few, roots_few); }

// The name of a case, of the function that it calls, and what it looks at afterwards.
static const struct { const char *name, *calls; u64 (*run)(void *); void **after; u64 bytes; void (*before)(void); } cases[] = {
    { "find long", "find", finds }, { "find short", "find", finds_short },
    { "count long", "count", counts }, { "count short", "count", counts_short },
    { "blend long", "blend", blends, (void **)&work, 4 * PIXELS }, { "blend short", "blend", blends_short, (void **)&work, 4 * PIXELS },
    { "total", "total", totals }, { "adds", "adds", addss, (void **)&sums, 4 * NUMBERS },
    { "cells all", "cells", cells }, { "cells few", "cells", cells_few },
    { "record all", "record_all", records_all }, { "word all", "word_all", words_all }, { "columns all", "columns_all", columns_all },
    { "record some", "record_some", records_some }, { "word some", "word_some", words_some }, { "columns some", "columns_some", columns_some },
    { "record set some", "record_set", records_set }, { "word set some", "word_set", words_set }, { "columns set some", "columns_set", columns_set },
    { "lookup large", "lookup", lookups }, { "lookup small", "lookup", lookups_small },
    { "machine grid", "machine", grids }, { "machine sieve", "machine", sieves }, { "machine hops", "machine", hopss },
    { "bytecode long", "run", runs }, { "bytecode short", "run", runs_short },
    { "moving all", "collect", moves_all, (void **)&space, 4 * WORDS, lay_all }, { "moving few", "collect", moves_few, (void **)&space, 4 * WORDS, lay_few },
};
enum { CASES = sizeof cases / sizeof *cases };

#define INT(v) ((u32)(v) << 3 | 4)
static void cells_of(u32 *m, u32 at, u32 n, const u32 *w) { memcpy(m + at / 4, w, 4 * n); }
#define PUT(m, at, ...) cells_of(m, at, sizeof (u32[]){ __VA_ARGS__ } / 4, (u32[]){ __VA_ARGS__ })
static void chosen(void) {
    objects = calloc(81946, 4), arrays = calloc(26640, 4), born_all = calloc(WORDS, 4), born_few = calloc(WORDS, 4), space = calloc(WORDS, 4);
    PUT(objects, 64, 5 | 1 << 16, 8192, 0, 88, 0, 0), PUT(objects, 88, 3, 8192, 8192, 0);
    for (u32 i = 0; i < 8192; i++) {
        u32 m = i % 4, at = 32872 + 144 * (i / 4) + (u32[]){ 0, 32, 64, 104 }[m], slots[6] = {0};
        for (u32 k = 0; k < m; k++) slots[k] = INT(k + 1);
        for (u32 k = 0; k < 3; k++) slots[m + k] = INT((i + k & 31) + 1);
        if (!m) slots[3] = 7;
        objects[88 / 4 + 4 + i] = at;
        PUT(objects, at, 2 | (u32[]){ 4, 4, 5, 6 }[m] << 16, m + 1, 0, 0), memcpy(objects + at / 4 + 4, slots, 4 * (u32[]){ 4, 4, 5, 6 }[m]);
    }
    for (u32 c = 0; c < 3; c++) for (u32 e = 0; e < 4; e++) memcpy(caches + 16 * c + 4 * e, (u32[]){ e + 1, 0, e + c, 1 }, 16);
    u32 x = 2463534242u;
    for (u32 k = 0; k < ARRAYS; k++) {
        u32 a = 64 + 104 * k;
        PUT(arrays, a, 5 | 1 << 16, 16, 0, a + 24, 0, 0), PUT(arrays, a + 24, 3, 16, 16, 0);
        for (u32 i = 0; i < 16; i++) x ^= x << 13, x ^= x >> 17, x ^= x << 5, arrays[(a + 24) / 4 + 4 + i] = INT(x % 100);
    }
    PUT(born_all, OLD, 3 | 1 << 14, 512, 453, 0);
    for (u32 b = 0; b < 512; b++) {
        u32 q = NURSERY + 9256 * b;
        born_all[OLD / 4 + 4 + b] = b < 453 ? q : 7;
        if (b >= 453) continue;
        PUT(born_all, q, 5 | 1 << 16, 256, 96, q + 24, 0, 0), PUT(born_all, q + 24, 3, 256, 256, 0);
        for (u32 i = 0; i < 256; i++) born_all[(q + 24) / 4 + 4 + i] = q + 1064 + 32 * i, PUT(born_all, q + 1064 + 32 * i, 2 | 4 << 16, 1, 0, 64, INT(b), INT(i), INT(b + i), INT(2 * i));
    }
    PUT(born_few, 65536, 6, 5, 0, 5), memcpy((u8 *)born_few + 65536 + 16, "north", 5), PUT(born_few, 65560, 6, 5, 0, 5), memcpy((u8 *)born_few + 65560 + 16, "local", 5);
    for (u32 i = 0; i < 18724; i++) {
        u32 p = 65584 + 224 * i; char s[64]; double half = i * 0.5;
        snprintf(s, sizeof s, "station_entry_%05u_caltrain_express", i), PUT(born_few, p, 6, 36, 0, 36), memcpy((u8 *)born_few + p + 16, s, 36);
        PUT(born_few, p + 56, 1, 0), memcpy((u8 *)born_few + p + 64, &half, 8);
        snprintf(s, sizeof s, "zone_%u", i & 7), PUT(born_few, p + 72, 6, 6, 0, 6), memcpy((u8 *)born_few + p + 88, s, 6);
        PUT(born_few, p + 96, 3, 4, 3, 0, 65537, 65561, p + 72 | 1, 7), PUT(born_few, p + 128, 5 | 1 << 16, 3, 96, p + 96, 0, 0);
        PUT(born_few, p + 152, 2 | 4 << 16, 3, 0, 64, INT((i & 3) + 1), INT(i % 60), 7, 7);
        PUT(born_few, p + 184, 2 | 6 << 16, 2, 0, 64, INT(i), p | 1, i % 2 ? 31 : 39, p + 56 | 3, p + 128, p + 152);
    }
    PUT(born_few, OLD, 3 | 1 << 14, 256, 147, 0);
    for (u32 j = 0; j < 256; j++) born_few[OLD / 4 + 4 + j] = j < 147 ? 65584 + 224 * 128 * j + 184 : 7;
    for (u32 k = 0; k < 16; k++) roots_all[k] = roots_few[k] = INT(k);
    roots_all[0] = 4249248, roots_all[1] = OLD, roots_few[0] = OLD;
}
static void inputs(void) {
    chosen();
    text = malloc(LONG), ends = malloc(TEXTS * 64), lines = malloc(LONG);
    for (u32 i = 0; i < LONG; i++) text[i] = 'a' + next() % 26, lines[i] = next() % 24 ? 'a' + next() % 26 : '\n';
    for (u32 i = 0, at = 0; i < TEXTS; i++, at += 64) {
        from[i] = at, size[i] = next() % 65, order[i] = i;
        for (u32 k = 0; k < 64; k++) ends[at + k] = ' ' + 1 + next() % 90 + 0;
        for (u32 k = 0; k < 64; k++) if (ends[at + k] == '"' || ends[at + k] == '\\') ends[at + k] = 'x';
        if (size[i]) ends[at + size[i] - 1] = "\"\\\n"[next() % 3];
    }
    over = malloc(4 * PIXELS), under = malloc(4 * PIXELS), work = malloc(4 * PIXELS);
    for (u32 i = 0; i < 4 * PIXELS; i++) over[i] = next(), under[i] = next();
    for (u32 i = 0; i < ROWS; i++) wide[i] = next() % 17, row[i] = next() % (PIXELS - 16);
    numbers = malloc(4 * NUMBERS), small_a = malloc(4 * NUMBERS), small_b = malloc(4 * NUMBERS), sums = malloc(4 * NUMBERS);
    for (u32 i = 0; i < NUMBERS; i++) numbers[i] = next(), small_a[i] = next() >> 33, small_b[i] = next() >> 33;
    cell = malloc(8 * CELLS), record = malloc(12 * CELLS), word = malloc(8 * CELLS), start = malloc(8 * CELLS), kind = malloc(CELLS), line = malloc(CELLS), width = malloc(2 * CELLS), which = malloc(4 * WANTED);
    for (u32 i = 0; i < CELLS; i++) {
        u8 k = next() % 4, l = next() % 32; u16 w = next() % 2000; u64 s = next() >> 24;
        cell[8 * i] = record[12 * i] = k, cell[8 * i + 1] = record[12 * i + 1] = l, memcpy(cell + 8 * i + 2, &w, 2), memcpy(cell + 8 * i + 4, &s, 4);
        memcpy(record + 12 * i + 2, &w, 2), memcpy(record + 12 * i + 4, &s, 8);
        kind[i] = k, line[i] = l, width[i] = w, start[i] = s, word[i] = k | l << 3 | (u64)w << 8 | s << 24;
    }
    for (u32 i = 0; i < WANTED; i++) which[i] = next() % CELLS;
    keys = malloc(8 * (u64)KEYS), wanted = malloc(8 * WANTED), memory = calloc(MEMORY, 8);
    u64 k = 0;
    for (u32 i = 0; i < KEYS; i++) keys[i] = k += 1 + next() % 255;
}
// New data where the processor could learn the old one by heart.
static void again(const char *name) {
    if (strstr(name, "short")) shuffle(order, TEXTS), shuffle(wide, ROWS);
    if (strstr(name, "some")) for (u32 i = 0; i < WANTED; i++) which[i] = next() % CELLS;
    if (strstr(name, "large")) for (u32 i = 0; i < WANTED; i++) wanted[i] = next() % keys[KEYS - 1];
    if (strstr(name, "small")) for (u32 i = 0; i < WANTED; i++) wanted[i] = next() % keys[999];
}

int main(int argc, char **argv) {                           // race ROUNDS SEED ONLY NAME=LIB,LIB... NAME=LIB,LIB...
    u32 rounds = atoi(argv[1]), versions = 0;
    pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);           // on the fast kind of processor, if there is room
    rng ^= strtoull(argv[2], 0, 10) * 0x9e3779b97f4a7c15u;
    static struct { char *name; void *lib[LAYOUTS]; u32 n; } v[VERSIONS];
    for (int i = 4; i < argc; i++, versions++) {
        v[versions].name = strtok(argv[i], "=");
        for (char *p; (p = strtok(0, ",")); v[versions].n++) if (!(v[versions].lib[v[versions].n] = dlopen(p, RTLD_NOW | RTLD_LOCAL))) return fprintf(stderr, "%s\n", dlerror()), 1;
    }
    inputs();
    for (u32 c = 0; c < CASES; c++) {
        if (strcmp(argv[3], "all") && !strstr(argv[3], cases[c].calls)) continue;
        void *f[VERSIONS][LAYOUTS] = {0}; u32 with[VERSIONS], n = 0;
        for (u32 i = 0; i < versions; i++) { for (u32 l = 0; l < v[i].n; l++) f[i][l] = dlsym(v[i].lib[l], cases[c].calls); if (f[i][0]) with[n++] = i; }
        if (!n) continue;
        again(cases[c].name);
        u64 right = 0; double least = 1e18;
        for (u32 k = 0; k < n; k++) for (u32 l = 0; l < v[with[k]].n; l++) {        // all have to give the same
            memcpy(work, under, 4 * PIXELS);
            if (cases[c].before) cases[c].before();
            double t = now(); u64 got = cases[c].run(f[with[k]][l]); t = now() - t;
            if (cases[c].before) memset(space + NURSERY / 4, 0, OLD - NURSERY), got ^= mixed(roots, 64);      // the nursery is free again, and nobody looks at it
            if (cases[c].after) got = got * 31 + mixed(*cases[c].after, cases[c].bytes);
            if (k + l == 0) right = got;
            if (got != right) return fprintf(stderr, "%s: %s gives %llx, not %llx\n", cases[c].name, v[with[k]].name, got, right), 1;
            if (t < least) least = t;
        }
        u32 turns = least < 1e6 ? (u32)(1e6 / least) + 1 : 1;                       // at least a millisecond for the fastest
        for (u32 r = 0; r < rounds; r++) {
            again(cases[c].name);
            shuffle(with, n);
            for (u32 k = 0; k < n; k++) {
                u32 l = next() % v[with[k]].n; void *g = f[with[k]][l]; u64 sum = 0;
                if (cases[c].before) cases[c].before();
                sum += cases[c].run(g);                     // what the others left in the caches is not its fault
                double t = 0, from = now();
                if (!cases[c].before) for (u32 i = 0; i < turns; i++) sum += cases[c].run(g);
                else for (u32 i = 0; i < turns; i++) cases[c].before(), from = now(), sum += cases[c].run(g), t += now() - from;
                if (!cases[c].before) t = now() - from;
                printf("%s,%u,%s,%u,%.1f\n", cases[c].name, r, v[with[k]].name, l, t / turns);
                if (sum == 1) printf("\n");
            }
        }
    }
}
