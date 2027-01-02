// The end of a program with nothing under it: what clang calls by name, and where a check goes that fails.
#define BARE_ __attribute__((used, noinline, minsize, no_builtin))
BARE_ void *memcpy(void *a, const void *b, size_t n) { u8 *x = a; const u8 *y = b; while (n--) *x++ = *y++; return a; }
#undef memset
BARE_ void *memset(void *a, int c, size_t n) { u8 *x = a; while (n--) *x++ = (u8)c; return a; }
BARE_ void *memmove(void *a, const void *b, size_t n) {
    u8 *x = a; const u8 *y = b;
    if (x < y) while (n--) *x++ = *y++; else while (n--) x[n] = y[n];
    return a;
}
BARE_ int memcmp(const void *a, const void *b, size_t n) { const u8 *x = a, *y = b; for (; n; n--, x++, y++) if (*x != *y) return *x - *y; return 0; }

// The program says it, with a function of its own. If that one fails too, there is nobody left to tell. No interrupt comes from here on: what it was to do is no longer whole.
static __attribute__((minsize, noinline)) void bare_add_(u8 *to, u32 *n, const char *x) { while (*x && *n < 200) to[(*n)++] = (u8)*x++; }
__attribute__((cold, minsize)) _Noreturn void bare_stop_(const char *what, const char *file, u32 line) {
    static u32 again; u8 say[212]; u32 n = 0; char digits[12]; int k = 11;
    __asm__ volatile("msr daifset, #15");
    if (!again++) {
        bare_add_(say, &n, "stopped: "), bare_add_(say, &n, what), bare_add_(say, &n, ", "), bare_add_(say, &n, file), bare_add_(say, &n, ":");
        for (digits[k] = 0; line || k == 11; line /= 10) digits[--k] = (char)('0' + line % 10);
        bare_add_(say, &n, digits + k);
        door_stopped(say, n);
    }
    for (;;) __asm__ volatile("wfe");
}
