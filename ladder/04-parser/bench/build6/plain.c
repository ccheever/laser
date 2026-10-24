/* Matched mutable byte-buffer loops; no Laser runtime or external library. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct { unsigned char *ptr; size_t len, cap; } Buffer;
static void grow(Buffer *b, size_t n) {
    size_t cap = b->cap ? b->cap * 2 : 4;
    if (cap < n) cap = n;
    void *ptr = realloc(b->ptr, cap);
    if (!ptr) exit(101);
    b->ptr = ptr;
    b->cap = cap;
}
int main(void) {
    Buffer b = {0};
    const char *mode = getenv("MODE");
    if (mode && strcmp(mode, "extend") == 0) {
        for (size_t i = 0; i < 1000000; i++) {
            if (20 > b.cap - b.len) grow(&b, b.len + 20);
            memcpy(b.ptr + b.len, "abcdefghijklmnopqrst", 20);
            b.len += 20;
        }
    } else {
        for (size_t i = 0; i < 20000000; i++) {
            if (b.len == b.cap) grow(&b, b.len + 1);
            b.ptr[b.len++] = 97;
        }
    }
    printf("%zu\n", b.len);
    free(b.ptr);
}
