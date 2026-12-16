// @ref LLP 0046.043#revision — independently assembled reference and
// a Clang vector control using the same private vector interface.
#include <stdint.h>
#include <string.h>
typedef uint64_t Pair __attribute__((vector_size(16)));
typedef struct { Pair v[4]; } Carry;
#define ARGS const uint64_t *defs, const uint64_t *uses, uint64_t *incoming, \
    uint64_t *after, const uint32_t *graph, uint64_t rows, \
    const uint64_t *base, uint64_t capacity

extern Carry reference_join(ARGS, Carry);

static __attribute__((noinline)) Carry compiled(ARGS, Carry state) {
    while (rows--) {
        defs -= 4;
        uses -= 4;
        incoming -= 4;
        after -= 4;
        graph -= 4;
        uint32_t t = graph[0] >> 2;
        if (graph[1] != UINT32_MAX && t < capacity) {
            Pair left, right;
            memcpy(&left, base + t*4, 16);
            memcpy(&right, base + t*4 + 2, 16);
            state.v[0] |= left;
            state.v[1] |= right;
        }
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

void apply_join(ARGS, uint64_t *words, uint32_t hand) {
    Carry s;
    memcpy(&s, words, 64);
    s = hand ? reference_join(defs, uses, incoming, after, graph, rows, base, capacity, s)
             : compiled(defs, uses, incoming, after, graph, rows, base, capacity, s);
    memcpy(words, &s, 64);
}
