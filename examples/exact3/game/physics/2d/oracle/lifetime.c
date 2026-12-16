// Instrument only the test copy of the generated native runtime.
#include <stdlib.h>
#include <stdint.h>
static uint64_t live, peak, allocations;
static void *acquire(size_t n) {
    void *p=malloc(n);
    if (p) {
        allocations++;
        if (++live>peak) peak=live;
    }
    return p;
}
static void release(void *p) {
    if (p) {
        if (live==0) abort();
        --live;
    }
    free(p);
}
static void *resize(void *p, size_t n) {
    if (!p) return acquire(n);
    if (!n) {release(p); return NULL;}
    return realloc(p,n);
}
uint64_t outstanding(void) {return live;}
uint64_t high_water(void) {return peak;}
uint64_t acquired(void) {return allocations;}
#define malloc acquire
#define free release
#define realloc resize
#include "p2.c"
