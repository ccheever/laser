/* Single-owner test heap for vector.lsrk. Each replay has one local
 * arena and returns before the next replay starts. The runtime from
 * laser_rt.h supplies all Arena operations and layout decisions. */
#include "laser_rt.h"
_Alignas(16) static unsigned char heap[65536];
static size_t used;
static unsigned allocations, releases, growths;
static void *malloc(size_t n) {
    if (used || n==0) __builtin_trap();
    if (n>sizeof(heap)) return NULL;
    used=n;
    allocations++;
    return heap;
}
static void *realloc(void *p, size_t n) {
    if (!used || p!=heap || n<=used) __builtin_trap();
    if (n>sizeof(heap)) return NULL;
    used=n;
    growths++;
    return heap;
}
static void free(void *p) {
    if (!used || p!=heap) __builtin_trap();
    used=0;
    releases++;
}
__attribute__((export_name("base_heap_ok"))) int base_heap_ok(void) {
    return used==0 && allocations==releases;
}
__attribute__((export_name("base_heap_grew"))) int base_heap_grew(void) {
    return allocations>0 && growths>0;
}
