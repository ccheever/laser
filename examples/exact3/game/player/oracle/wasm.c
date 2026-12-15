// Clang may lower overlapping aggregate copies to this libc primitive.
// Volatile byte accesses also prevent the loop becoming a recursive call.
void *memmove(void *dst, const void *src, __SIZE_TYPE__ n) {
    volatile unsigned char *d = dst;
    const volatile unsigned char *s = src;
    if ((__UINTPTR_TYPE__)d < (__UINTPTR_TYPE__)s) {
        for (__SIZE_TYPE__ i = 0; i < n; ++i) d[i] = s[i];
    } else if (d != s) {
        while (n != 0) { --n; d[n] = s[n]; }
    }
    return dst;
}
