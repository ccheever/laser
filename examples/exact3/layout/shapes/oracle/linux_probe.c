// Link with platform.o when the Linux Rust standard library is cross-target only.
// The output is the same little-endian stream as platform.rs main on x86-64.
#include <stdint.h>
#include <stdio.h>
extern uint64_t platform(unsigned long);
int main(void) {
    for (unsigned long i = 0; i < 3000042; i++) {
        uint64_t word = platform(i);
        if (!fwrite(&word, sizeof word, 1, stdout)) return 1;
    }
    return fflush(stdout) != 0;
}
