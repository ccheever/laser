#include "mut.h"
#include <stdio.h>

int main(void) {
    static uint64_t data[1 << 20];
    uint32_t n = 0;
    unsigned long long word;
    while (scanf("%llu", &word) == 1) {
        if (n == sizeof(data) / sizeof(*data)) return 2;
        data[n++] = word;
    }
    bool ok = false;
    LaserSliceU8 bytes = {(uint8_t *)data, n * 8};
    return !feof(stdin) || !n || laser_rg_packet(bytes, &ok) || !ok;
}
