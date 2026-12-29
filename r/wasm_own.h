// What WebAssembly has no C library for: memory, and what clang calls by name. js_wasm.h needs it for JavaScript, and wasm/bare.h without.
// Memory: blocks of 2^k bytes, each with a head of 16. Whoever gives one back puts it on the list for its k. The end moves up when there is none.
extern u8 __heap_base[];
typedef struct JsFree { struct JsFree *next; u32 k; } JsFree;
JS_ONE JsFree *js_free_of_[32];
JS_ONE u64 js_end_;
#define JS_ROW static inline __attribute__((always_inline))  // so no stack can run out half way through
JS_ROW JsFree *js_more_(u64 bytes) {
    u32 k = bytes <= 32 ? 5 : 64 - (u32)__builtin_clzll(bytes - 1);
    if (k > 31) return 0;
    JsFree *f = js_free_of_[k];
    if (f) return js_free_of_[k] = f->next, f;
    if (!js_end_) js_end_ = ((u64)(uintptr_t)__heap_base + 15) & ~15ull;
    u64 end = js_end_ + (1ull << k) + 16, have = (u64)__builtin_wasm_memory_size(0) << 16;
    if (end > 0xffff0000u) return 0;
    if (end > have) {                                       // a bit more than asked for, because each time JavaScript has to look for its arrays again
        u64 want = (end - have + 65535) >> 16, more = have >> 18;
        if (more < want || __builtin_wasm_memory_grow(0, more) == ~0ul) if (__builtin_wasm_memory_grow(0, want) == ~0ul) return 0;
    }
    f = (JsFree *)(uintptr_t)js_end_;
    js_end_ = end, f->k = k;
    return f;
}
JS_ROW void js_back_(JsFree *f) { f->next = js_free_of_[f->k], js_free_of_[f->k] = f; }
JS_ROW void *js_realloc_(void *p, u64 bytes) {
    JsFree *was = p ? (JsFree *)p - 2 : 0;
    if (was && bytes <= 1ull << was->k) return p;
    JsFree *f = js_more_(bytes);
    if (!f) return 0;
    if (was) memcpy(f + 2, p, 1ull << was->k), js_back_(was);
    return f + 2;
}

#ifndef JS_FAR
// Clang writes these down as calls. It has instructions for copying and filling.
#define JS_AS_IS __attribute__((no_builtin("memcmp", "bcmp")))     // or it could take the loop for a call to the same function
JS_AS_IS int memcmp(const void *a, const void *b, size_t n) {
    const u8 *x = a, *y = b;
    for (; n >= 8; n -= 8, x += 8, y += 8) if (*(const u64_ *)x != *(const u64_ *)y) break;
    for (; n; n--, x++, y++) if (*x != *y) return *x - *y;
    return 0;
}
JS_AS_IS int bcmp(const void *a, const void *b, size_t n) { return memcmp(a, b, n); }
__int128 __multi3(__int128 a, __int128 b) {
    u64 al = (u64)a, bl = (u64)b, a0 = (u32)al, a1 = al >> 32, b0 = (u32)bl, b1 = bl >> 32;
    u64 low = a0 * b0, m = a1 * b0 + (low >> 32), n = a0 * b1 + (u32)m;
    u64 high = a1 * b1 + (m >> 32) + (n >> 32) + al * (u64)(b >> 64) + (u64)(a >> 64) * bl;
    return (__int128)((unsigned __int128)high << 64 | (n << 32 | (u32)low));
}
#endif
