// Force the first heap allocation of each arena to fail, then retry it.
#include <stdlib.h>
#include <assert.h>
static int fail;
static void *allocate(size_t n) { return fail ? NULL : malloc(n); }
static void *resize(void *p, size_t n) { return fail ? NULL : realloc(p, n); }
#define malloc allocate
#define realloc resize
#include "backing.c"
#undef malloc
#undef realloc

int main(void) {
    const uint32_t small[] = {1, 2, 3};
    uint32_t sizes[] = {1, 2, 3};
    State *state = API(_create)();
    assert(state && API(_reserve)(state, sizes));
    for (uint32_t i = 0; i < 3; i++) {
        uint32_t n;
        unsigned char *p = API(_view)(state, i, &n);
        assert(n == sizes[i] && p[0] == 0);
        p[0] = i + 1;
        sizes[i] = 4096 + i;
        fail = 1;
        assert(!API(_reserve)(state, sizes));
        fail = 0;
        assert(API(_reserve)(state, sizes));
    }
    assert(API(_reserve)(state, small));
    for (uint32_t i = 0; i < 3; i++) {
        uint32_t n;
        unsigned char *p = API(_view)(state, i, &n);
        assert(n == sizes[i] && p[0] == i + 1);
        for (size_t j = 1; j < n * (i == 1 ? sizeof(uint64_t) : 1); j++)
            assert(p[j] == 0);
    }
    API(_drop)(state);
    return 0;
}
