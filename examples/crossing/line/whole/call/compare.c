// @ref LLP 0049.019.007#revised-experiment
#ifdef NDEBUG
#error "The native comparison requires assertions"
#endif
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef uint32_t U;
typedef uint64_t W;
typedef struct { const U *ptr; U len; } Read;
typedef struct { U *ptr; U len; } Edit;
typedef struct { W packed; U rank, mark; } Result;
_Static_assert(sizeof(Result) == 16, "Unexpected result size");
extern U rustneon_fit(Read, Edit, U, U, W *);
extern U rustneon_hit(Read, U, U, U *);
extern U dirty(Read, Edit, U, U, Result *, U);

static U seed = 7117;
static U draw(void) {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    return seed;
}

enum { SIZE = 512, MAX = 1048576 };
static U advances[SIZE], line[SIZE + 2], trials;

static void initialize(U *dst, size_t bytes, U cap, U used) {
    if (cap >= MAX) memset(dst, 0x71, bytes);
    memcpy(dst, line, sizeof line);
    if (cap == MAX && used == MAX) {
        for (U i = 1; i <= MAX; ++i) dst[i] = 2*i;
    }
}

static void check(U len, U cap, U used, U limit, U q) {
    // Even on rejection, the Rust contract requires actual storage
    // for the declared extent. Include both guard words in the check.
    static U wanted[MAX+3], b[MAX+3];
    assert(len <= SIZE && cap <= MAX+1 && (cap <= SIZE || cap >= MAX));
    size_t bytes = (cap >= MAX ? MAX+3 : SIZE+2) * sizeof(U);
    initialize(wanted, bytes, cap, used);
    Result expected = {UINT64_MAX, UINT32_MAX, draw() | 1};
    int invalid = cap > MAX || used > cap;
    if (!invalid) {
        W width = used ? wanted[used] : 0;
        U end = used;
        for (U i = 0; i < len && end < cap; ++i) {
            if (width + advances[i] > limit) break;
            width += advances[i];
            wanted[++end] = (U)width;
        }
        expected.packed = ((W)end << 32) | width;
        U rank = 0;
        while (rank < end && wanted[rank+1] <= q) ++rank;
        expected.rank = rank;
    }
    for (int k = 0; k < 2; ++k) {
        U a[SIZE];
        memcpy(a, advances, sizeof a);
        initialize(b, bytes, cap, used);
        Result actual = {~expected.packed, ~expected.rank, expected.mark};
        Read src = {a, len};
        Edit dst = {b+1, cap};
        if (k) {
            assert(!dirty(src, dst, used, limit, &actual, q));
        } else {
            assert(!rustneon_fit(src, dst, used, limit, &actual.packed));
            assert((U)(actual.packed >> 32) == (U)(expected.packed >> 32));
            assert(!rustneon_hit((Read){dst.ptr, cap}, (U)(actual.packed >> 32), q, &actual.rank));
        }
        assert(!memcmp(a, advances, sizeof a));
        assert(!memcmp(b, wanted, bytes));
        assert(!memcmp(&actual, &expected, sizeof actual));
    }
    // Separately require K to reject inaccessible storage before
    // loading either input. This is deliberately outside the Rust run.
    if (invalid) {
        Result actual = {0, 0, expected.mark};
        assert(!dirty((Read){NULL, len}, (Edit){NULL, cap}, used, limit, &actual, q));
        assert(!memcmp(&actual, &expected, sizeof actual));
    }
    ++trials;
}

int main(void) {
    for (int k = 0; k < 4; ++k) {
        U limit = k == 1 ? 0xa206d128 : 1176;
        for (U i = 0; i < 48; ++i) advances[i] = (i+1) * (k == 1 ? 0x234567 : 1);
        for (U i = 0; i < SIZE+2; ++i) line[i] = 7777;
        if (k >= 2) { line[1] = 3; line[2] = 7; }
        if (k == 2) advances[47] = UINT32_MAX;
        U queries[] = {0, 3, 7, 299, 300, 301, 1135, limit-1, limit, UINT32_MAX};
        for (U j = 0; j < 10; ++j)
            check(48, k < 2 ? 48 : k == 2 ? 52 : 1, k < 2 ? 0 : 2, limit, queries[j]);
    }
    check(0, MAX+1, 0, 0, 0);
    for (U t = 0; t < 4096; ++t) {
        U cap = t % (SIZE+1), n = draw() % (SIZE+1), used = draw() % (cap+2);
        U sum = 0;
        for (U i = 0; i < SIZE; ++i) {
            advances[i] = draw() % 17;
            line[i+1] = i < used ? (sum += draw() % 11) : draw();
        }
        if (n && t%3 == 0) advances[draw()%n] = UINT32_MAX;
        U limit = t%2 ? UINT32_MAX : draw()%3000;
        check(n, cap, used, limit, draw()%4000);
        check(n, cap, used, limit, sum);
    }
    // Extend the corpus without advancing the earlier trial sequence.
    for (U i = 0; i < 48; ++i) advances[i] = i+1;
    check(48, MAX+1, 0, UINT32_MAX, UINT32_MAX);
    check(48, MAX, 0, UINT32_MAX, UINT32_MAX);
    // Hit the deepest dispatch and both ends of its sorted range.
    check(48, MAX, MAX, UINT32_MAX, 0);
    check(48, MAX, MAX, UINT32_MAX, MAX+1);
    check(48, MAX, MAX, UINT32_MAX, UINT32_MAX);
    printf("%u comparisons passed per implementation\n", trials);
}
