// Link to the measured object to exercise the C ABI directly.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { const uint32_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
extern Pair sable_plain(Slice a, Slice b);
extern Pair sable_score(Slice a, Slice b);
extern Pair sable_tuned(Slice a, Slice b);

static void check(Slice a, Slice b) {
    uint64_t status = (a.len == b.len && a.len % 3 == 0) ? 0 : 4;
    uint64_t plain = 0, score = 0;
    if (!status) {
        for (uint32_t i = 0; i < a.len; ++i) {
            uint64_t p = (uint64_t)a.ptr[i] * b.ptr[i];
            plain += p;
            score += p * (i < 3 ? 4 : 1);
        }
    }
    Pair u = sable_plain(a, b);
    Pair v = sable_score(a, b);
    Pair w = sable_tuned(a, b);
    assert(u.status == status && u.value == plain);
    assert(v.status == status && v.value == score);
    assert(w.status == status && w.value == score);
}

static void exercise(const uint32_t *x, const uint32_t *y, uint32_t n) {
    check((Slice){x, n}, (Slice){y, n});
    check((Slice){x + 1, n}, (Slice){y + 3, n});
    check((Slice){x, n}, (Slice){x, n});
    check((Slice){x + 1, n}, (Slice){x, n});
    check((Slice){x, n}, (Slice){x + 2, n});
    check((Slice){x, n}, (Slice){y, n + 3});
    check((Slice){x, n + 3}, (Slice){y, n});
}

int main(void) {
    enum { size = 32768 * 3 + 3 };
    uint32_t x[size], y[size];
    for (uint32_t i = 0; i < size; ++i) {
        x[i] = UINT32_MAX - i * 2654435761u;
        y[i] = (i * 747796405u + 2891336453u) ^ (i >> 2);
    }
    check((Slice){NULL, 0}, (Slice){NULL, 0});
    check((Slice){NULL, 0}, (Slice){x, 3});
    check((Slice){x, 0}, (Slice){NULL, 0});
    for (uint32_t n = 0; n < 512; ++n) exercise(x, y, n);
    exercise(x, y, 341 * 3);
    exercise(x, y, 4096 * 3);
    exercise(x, y, 32768 * 3);
    for (uint32_t i = 0; i < size; ++i) x[i] = UINT32_MAX;
    exercise(x, x, 32768 * 3);
    puts("sable OK");
}
