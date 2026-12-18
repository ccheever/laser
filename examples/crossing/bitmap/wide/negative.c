// @ref LLP 0049.013.000#revision — all four blocks have valid modular semantics.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { const uint64_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
typedef Pair (*Scan)(Slice, Slice);
extern Pair overflow_value_different(Slice, Slice);
extern Pair portable_overflow_value_different(Slice, Slice);
extern Pair merge_value_different(Slice, Slice);
extern Pair portable_merge_value_different(Slice, Slice);

static uint64_t a[16384], b[16384];
static void check(Scan f, uint32_t n) {
    Pair r = f((Slice){a,n-8}, (Slice){b,n-8});
    assert(!r.status && r.value == 64*(n-8));
    r = f((Slice){a,n}, (Slice){b,n});
    assert(!r.status && r.value == 0);
    printf("At %u words got 0, expected %u\n", n, 64*n);
}
int main(void) {
    memset(b, 255, sizeof b);
    check(overflow_value_different, 16384);
    check(portable_overflow_value_different, 16384);
    check(merge_value_different, 8192);
    check(portable_merge_value_different, 8192);
}
