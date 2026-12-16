// LLVM emits memmove for overlapping record copies in plan/account.
// The freestanding wasm target has no libc.
void *memmove(void *dst, const void *src, __SIZE_TYPE__ n) {
    unsigned char *out = dst;
    const unsigned char *in = src;
    if ((__UINTPTR_TYPE__)out < (__UINTPTR_TYPE__)in) {
        for (__SIZE_TYPE__ i = 0; i < n; ++i) out[i] = in[i];
    } else {
        while (n > 0) {
            --n;
            out[n] = in[n];
        }
    }
    return dst;
}
