#include "probe.h"
#include <stdio.h>

int main(void) {
    uint32_t n, count = 0;
    while (fread(&n, sizeof(n), 1, stdin)) {
        uint8_t packet[65536];
        if (n > sizeof(packet) || fread(packet, 1, n, stdin) != n) return 2;
        bool ok = false;
        uint32_t status = laser_cp_display_probe((LaserSliceU8){packet, n}, &ok);
        if (status || !ok) {
            fprintf(stderr, "packet %u rejected (status %u)\n", count, status);
            return 1;
        }
        count++;
    }
    printf("%u/%u passed\n", count, count);
    return ferror(stdin) || !count;
}
