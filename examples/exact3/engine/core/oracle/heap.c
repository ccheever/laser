// Link only into the single-threaded memory probe. Count the requested
// size, excluding allocator metadata and in-place reallocation transients.
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

void *__real_malloc(size_t);
void *__real_calloc(size_t,size_t);
void *__real_realloc(void *,size_t);
void __real_free(void *);

static struct { void *p; size_t n; } slots[1024];
static size_t live, peak, requests;
static int enabled;

void begin(void) {
    if (live || enabled) abort();
    peak = requests = 0;
    enabled = 1;
}

static void record(void *p, size_t n) {
    if (!p) abort();
    for (size_t i=0; i<1024; ++i) {
        if (slots[i].p) continue;
        slots[i].p=p;
        slots[i].n=n;
        live+=n;
        ++requests;
        if (live>peak) peak=live;
        return;
    }
    abort();
}

static void forget(void *p) {
    if (!p) return;
    for (size_t i=0; i<1024; ++i) {
        if (slots[i].p!=p) continue;
        live-=slots[i].n;
        slots[i].p=NULL;
        return;
    }
    abort();
}

void *__wrap_malloc(size_t n) {
    void *p=__real_malloc(n);
    if (enabled) record(p,n);
    return p;
}

void *__wrap_calloc(size_t count, size_t n) {
    void *p=__real_calloc(count,n);
    if (enabled) record(p,count*n);
    return p;
}

void *__wrap_realloc(void *old, size_t n) {
    if (enabled) forget(old);
    void *p=__real_realloc(old,n);
    if (enabled) record(p,n);
    return p;
}

void __wrap_free(void *p) {
    if (enabled) forget(p);
    __real_free(p);
}

void report(void) {
    enabled=0;
    printf("requests %zu peak %zu residual %zu\n",requests,peak,live);
    if (live || !requests) abort();
}
