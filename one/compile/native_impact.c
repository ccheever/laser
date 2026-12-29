/* Public harness only: call the unchanged local number formatter through its ABI.
   No application source or generated instructions are embedded. */
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <time.h>
#include <sys/resource.h>

typedef uint32_t (*Format)(double, uint8_t *);
static uint64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) exit(2);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
int main(int argc, char **argv) {
    struct rlimit no_core = {0, 0};
    if (setrlimit(RLIMIT_CORE, &no_core)) return 2;
    if (argc != 5) return 2;
    Format funcs[4];
    for (int i = 0; i < 4; ++i) {
        void *handle = dlopen(argv[i + 1], RTLD_NOW | RTLD_LOCAL);
        if (!handle || !(funcs[i] = (Format)dlsym(handle, "s_num_text"))) return 3;
    }
    double inputs[] = {NAN, INFINITY, -INFINITY, 0., -0., 1., -1., 7., -7., 999999999999999., .125, -.125, 1e-10, -1e-10, 1e20, -1e20, 1e300, -1e300};
    unsigned count = 20000;
    uint64_t expected = 0;
    for (unsigned round = 0; round < 24; ++round) {
        for (unsigned j = 0; j < 4; ++j) {
            unsigned k = (round + j) % 4;
            uint64_t sum = 0, begin = now();
            for (unsigned i = 0; i < count; ++i) {
                uint8_t out[64];
                uint32_t n = funcs[k](inputs[i % 18], out);
                if (!n || n > 64) return 4;
                sum += n + out[0] + out[n - 1];
            }
            uint64_t elapsed = now() - begin;
            if (round == 0 && j == 0) expected = sum;
            if (sum != expected) return 5;
            printf("%u,%u,%llu,%llu\n", round, k, (unsigned long long)elapsed, (unsigned long long)sum);
        }
    }
}
