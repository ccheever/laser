// Fixed first-stage probes against the native owner's generated symbols.
// The Rust runner checks all other methods on surviving mutations.
#include <assert.h>
#include <stdint.h>
#include <stdlib.h>

extern size_t owner_size(uint32_t);
extern size_t owner_align(void);
extern void owner_begin(void *, uint32_t);
extern void owner_clear(void *);
extern uint32_t owner_create(void *, uint32_t);
extern uint64_t owner_initial(void *, uint32_t);
extern uint64_t owner_refusal(void *, uint32_t, uint32_t, uint32_t);

int main(void) {
    void *state = calloc(1, owner_size(3));
    assert(state && (uintptr_t)state % owner_align() == 0);
    owner_begin(state, 3);
    for (uint32_t i = 0; i < 3; ++i) {
        assert(owner_create(state, i) == 0);
        assert(owner_initial(state, i) == 1);
        assert(owner_refusal(state, i, i == 1, i == 2) == 1);
    }
    owner_clear(state);
    free(state);
    return 0;
}
