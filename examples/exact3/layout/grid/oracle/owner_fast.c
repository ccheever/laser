// One recorded owner round before the complete session comparison.
// The generated C and the session symbols are local to this fault.
#include <stdlib.h>
#include "owner.c"

int main(void) {
    void *state = calloc(1, HOST(size)(1));
    if (!state) return 1;
    HOST(begin)(state, 1);
    if (HOST(create)(state, 0)) return 2;
#ifdef CHECK_NAMES
    // The first valid input and lookup from oracle/owner.rs.
    const uint8_t text[] = "[x] 1fr", key[] = "x";
    uint64_t words[2] = {0};
    if (SPLIT(state, 0, (LaserSliceU8){text, 7}, false, 0) != 3) return 3;
    if (QUERY(state, 0, 0, (LaserSliceU8){key, 1}, (LaserSliceU8){key, 0},
              0, 0, 0, false, (LaserMutSliceU64){words, 2}) != 1) return 4;
    if (words[0] != 4294967297ULL || words[1]) return 5;
#else
    // Repeated key from oracle/baseline_probe.rs, including a smaller value.
    int64_t word = 1;
    if (INSERT(state, 0, 0, 0) != 1 || INSERT(state, 0, 0, -1) != 1) return 3;
    if (LOOKUP(state, 0, 0, (LaserMutSliceI64){&word, 1}) != 2 || word) return 4;
    if (LOOKUP(state, 0, 4096, (LaserMutSliceI64){&word, 1})) return 5;
#endif
    if (HOST(destroy)(state, 0)) return 6;
    HOST(clear)(state);
    free(state);
    return 0;
}
