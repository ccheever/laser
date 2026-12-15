// Included only in a second build of the compiler's emitted C. No file
// operations under the worker lock. Flush the process mask at exit.
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
static _Atomic uint64_t ew_mask;

static void ew_flush(void) {
    const char *root = getenv("EW_CALLS");
    if (!root) return;
    int n = snprintf(NULL, 0, "%s/%ld", root, (long)getpid());
    if (n < 0) abort();
    char *path = malloc((size_t)n + 1);
    if (!path) abort();
    snprintf(path, (size_t)n + 1, "%s/%ld", root, (long)getpid());
    FILE *out = fopen(path, "a");
    free(path);
    if (!out) abort();
    if (fprintf(out, "%llu\n", (unsigned long long)atomic_load(&ew_mask)) < 0) abort();
    if (fclose(out)) abort();
}

static void ew_enter(uint64_t id) {
    if (id >= 64) abort();
    if (!atomic_fetch_or_explicit(&ew_mask, UINT64_C(1) << id, memory_order_relaxed)) {
        if (atexit(ew_flush)) abort();
    }
}
