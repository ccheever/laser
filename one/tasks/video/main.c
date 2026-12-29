#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#define play DOOR(play)
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }
int main(int c, char **v) {
    static T_Video x; u32 size = atoi(v[1]), most = atoi(v[2]); double t = now(); u64 sum = play(&x, 2, size, most); t = now() - t;
    printf("size %u: %.2f us a frame, sum %llu\n", size, t / most * 1e6, sum); return 0;
}
