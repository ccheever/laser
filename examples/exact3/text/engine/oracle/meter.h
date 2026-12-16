// Included only in the untimed build of the generated owner. The aligned
// header is instrumentation and is excluded from requested-byte counts.
#include <stdlib.h>
#include <stdint.h>
#include <stddef.h>
extern void te_track_alloc(size_t, size_t);
extern void te_track_free(size_t, size_t);
typedef union { max_align_t align; size_t n; } TeHeader;

static void *te_measured_malloc(size_t n) {
    if (n > SIZE_MAX - sizeof(TeHeader)) return NULL;
    TeHeader *p = malloc(sizeof(TeHeader) + n);
    if (!p) return NULL;
    p->n = n;
    te_track_alloc(n, TE_OWNER);
    return p + 1;
}
static void te_measured_free(void *ptr) {
    if (!ptr) return;
    TeHeader *p = (TeHeader *)ptr - 1;
    te_track_free(p->n, TE_OWNER);
    free(p);
}
static void *te_measured_realloc(void *ptr, size_t n) {
    if (!ptr) return te_measured_malloc(n);
    if (n > SIZE_MAX - sizeof(TeHeader)) return NULL;
    TeHeader *p = (TeHeader *)ptr - 1;
    size_t old = p->n;
    p = realloc(p, sizeof(TeHeader) + n);
    if (!p) return NULL;
    te_track_free(old, TE_OWNER);
    te_track_alloc(n, TE_OWNER);
    p->n = n;
    return p + 1;
}
#define malloc te_measured_malloc
#define free te_measured_free
#define realloc te_measured_realloc
