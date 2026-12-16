// Count requested bytes separately from the timing runs. The private
// header preserves malloc alignment and is excluded from the totals.
#include <stddef.h>
#include <stdlib.h>
#include <stdint.h>
extern void prep_resize(size_t, size_t);
typedef union { max_align_t alignment; size_t size; } PrepSize;
static void *prep_realloc(void *ptr, size_t size) {
    if (size > SIZE_MAX - sizeof(PrepSize)) return NULL;
    PrepSize *p = ptr ? ((PrepSize *)ptr)-1 : NULL;
    size_t previous = p ? p->size : 0;
    PrepSize *next = realloc(p, sizeof(PrepSize)+size);
    if (!next) return NULL;
    next->size = size;
    prep_resize(previous, size);
    return next+1;
}
static void prep_free(void *ptr) {
    if (!ptr) return;
    PrepSize *p = ((PrepSize *)ptr)-1;
    prep_resize(p->size, 0);
    free(p);
}
#define malloc(n) prep_realloc(NULL,n)
#define realloc(p,n) prep_realloc(p,n)
#define free(p) prep_free(p)
