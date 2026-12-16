// @ref LLP 0046.041#trial — give Rust the hand schedule and the same
// private vector interface. Word alignment is sufficient in both arms.
#include <stdint.h>
#include <string.h>
typedef uint64_t Pair __attribute__((vector_size(16)));
typedef struct { Pair v[4]; } Carry;
extern Carry reference_sweep(const uint64_t *, const uint64_t *,
                             uint64_t *, uint64_t *, uint64_t, Carry);

static __attribute__((noinline)) Carry compiled(const uint64_t *defs, const uint64_t *uses,
        uint64_t *incoming, uint64_t *after, uint64_t rows, Carry state) {
    while (rows--) {
        defs -= 4;
        uses -= 4;
        incoming -= 4;
        after -= 4;
        for (unsigned j = 0; j < 2; ++j) {
            Pair k, u, old;
            memcpy(&k, defs + 2*j, 16);
            memcpy(&u, uses + 2*j, 16);
            memcpy(&old, after + 2*j, 16);
            Pair next = state.v[j] & ~k;
            state.v[j] = next | u;
            state.v[2+j] |= old ^ next;
            memcpy(after + 2*j, &next, 16);
            memcpy(incoming + 2*j, &state.v[j], 16);
        }
    }
    return state;
}

void apply_run(const uint64_t *defs, const uint64_t *uses, uint64_t *incoming,
               uint64_t *after, uint64_t rows, uint64_t *words, uint32_t hand) {
    Carry s;
    memcpy(&s, words, 64);
    s = hand ? reference_sweep(defs, uses, incoming, after, rows, s)
             : compiled(defs, uses, incoming, after, rows, s);
    memcpy(words, &s, 64);
}
