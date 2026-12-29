// Not in the language: the best that an arena could do for many.c, to see whether one is worth it. It passes for the `malloc` of lists.h, as js.py does.
// the last piece grows where it stands, nothing is given back one by one, and the end of a request sets one number back.
#include <stdlib.h>
#include <string.h>
static _Thread_local char *ar_base, *ar_at, *ar_end, *ar_last;
static inline void *ar_again(void *p, unsigned long long bytes) {
    if (!ar_base) ar_base = ar_at = malloc(1ull << 30), ar_end = ar_base + (1ull << 30);
    bytes = (bytes + 15) & ~15ull;
    if (p && p == ar_last && ar_last + bytes <= ar_end) { ar_at = ar_last + bytes; return p; }
    char *q = ar_at; if (q + bytes > ar_end) return 0;
    if (p) { unsigned long long most = (unsigned long long)(q - (char *)p); memcpy(q, p, bytes < most ? bytes : most); }
    ar_last = q; ar_at = q + bytes; return q;
}
__attribute__((visibility("default"))) void arena_reset(void) { ar_at = ar_base; ar_last = 0; }
#define AGAIN(p, bytes) ar_again(p, bytes)
#define GIVE_BACK(p) ((void)(p))
