#include <stdint.h>
extern void probe(uint64_t (*)(int32_t, uint64_t, uint64_t));

static uint64_t answer(int32_t slot, uint64_t k, uint64_t stock) {
    return slot == ENTRY ? stock : k;
}

int main(void) {
    probe(answer);
    return 0;
}
