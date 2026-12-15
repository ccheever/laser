// A bounded native driver for replaying the same terminal and effect fixtures
// against each copy built by kmutate. Inputs are native-endian test records.
#include "fault.h"
#include "checks.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void read_bytes(void *dst, size_t n) {
    if (fread(dst, 1, n, stdin) != n) exit(2);
}
static uint32_t word(void) {
    uint32_t n;
    read_bytes(&n, sizeof n);
    return n;
}
static LaserSliceU8 bytes(uint8_t *p) {
    uint32_t n = word();
    if (n > 1048576) exit(2);
    read_bytes(p, n);
    return (LaserSliceU8){p,n};
}
int main(void) {
    static uint8_t input[1048576], expected[1048576], output[8192];
    uint64_t state[12], result;
    bool ok = false;
    if (private_checks()) return 1;
    for (uint32_t n=word(); n; n--) {
        LaserSliceU8 packet = bytes(input);
        read_bytes(state, sizeof state);
        uint32_t tag = word();
        LaserSliceU8 answer = bytes(expected);
        if (laser_mcp_step(packet,(LaserSliceU64){state,12},(LaserMutSliceU8){output,sizeof output},&result)
            || result != ((uint64_t)tag<<32 | answer.len) || answer.len>sizeof output
            || memcmp(output,expected,answer.len)) return 1;
    }
    for (uint32_t n=word(); n; n--) {
        uint32_t kind = word();
        LaserSliceU8 s = bytes(input);
        LaserSliceU8 answer = bytes(expected);
        if (!kind) {
            read_bytes(state,sizeof state);
            if (laser_mcp_replay(s,(LaserSliceU64){state,12},answer,&ok) || !ok) return 1;
        } else if (kind==1) {
            if (laser_mcp_rejected(s,answer,&ok) || !ok) return 1;
        } else if (laser_mcp_rendered(kind-1,answer,&ok) || !ok) return 1;
    }
    for (uint32_t n=word(); n; n--) {
        uint64_t v;
        uint32_t got, listing=word();
        read_bytes(&v,sizeof v);
        if (laser_mcp_limit(listing,v,&got) || got!=word()) return 1;
    }
    return fgetc(stdin)==EOF ? 0 : 2;
}
