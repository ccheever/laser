// What WebAssembly has no C library for: memory, and what clang calls by name. js_wasm.h needs it for JavaScript, and wasm/bare.h without.
// Memory: blocks of 2^k bytes, each with a head of 16. Whoever gives one back puts it on the list for its k. The end moves up when there is none, but only over pages that are ours: whoever calls a module without JavaScript may ask for
// pages as well, and puts there what it lends us.
extern u8 __heap_base[], __heap_end[];
#ifndef JS_OURS                                             // where our first pages end
#define JS_OURS (u64)(uintptr_t)__heap_end
#endif
typedef struct JsFree { struct JsFree *next; u32 k; } JsFree;
JS_ONE JsFree *js_free_of_[32];
JS_ONE u64 js_end_, js_ours_;
#ifndef JS_FAR
JS_ONE __attribute__((cold, noinline)) u32 js_grow_(u64 size) {      // it begins with nothing done, so a stack that runs out here leaves nothing half done
    if (!js_end_) js_end_ = ((u64)(uintptr_t)__heap_base + 15) & ~15ull, js_ours_ = JS_OURS;
    u64 have = (u64)__builtin_wasm_memory_size(0) << 16, end = js_end_ + size;
    if (end <= js_ours_) return 1;
    if (have != js_ours_) {                                 // somebody else has asked for the pages in between. What is left of ours goes on the lists
        for (u32 k = 31; k >= 5; k--) for (JsFree *f; js_end_ + (1ull << k) + 16 <= js_ours_; js_end_ += (1ull << k) + 16) f = (JsFree *)(uintptr_t)js_end_, f->k = k, f->next = js_free_of_[k], js_free_of_[k] = f;
        js_end_ = js_ours_ = have, end = have + size;
    }
    if (end > 0xffff0000u) return 0;
    u64 want = (end - have + 65535) >> 16, more = have >> 18, left = 0xffff - (have >> 16);     // a bit more than asked for, because each time JavaScript has to look for its arrays again
    if (more > left) more = left;                           // the last page stays away: what ends with it would end at 0
    if (more < want || __builtin_wasm_memory_grow(0, more) == ~0ul) { if (__builtin_wasm_memory_grow(0, more = want) == ~0ul) return 0; }
    return js_ours_ = have + (more << 16), 1;
}
#else
JS_ONE u32 js_grow_(u64 size);
#endif
#define JS_ROW static inline __attribute__((always_inline))  // so no stack can run out half way through
JS_ROW JsFree *js_more_(u64 bytes) {
    u32 k = bytes <= 32 ? 5 : 64 - (u32)__builtin_clzll(bytes - 1);
    if (k > 31) return 0;
    JsFree *f = js_free_of_[k];
    if (f) return js_free_of_[k] = f->next, f;
    if (js_end_ + (1ull << k) + 16 > js_ours_ && !js_grow_((1ull << k) + 16)) return 0;
    f = (JsFree *)(uintptr_t)js_end_;
    js_end_ += (1ull << k) + 16, f->k = k;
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
// Of a product with a power of two it makes a shift.
#define JS_BOTH(high, low) (__int128)((unsigned __int128)(u64)(high) << 64 | (u64)(low))
__int128 __ashlti3(__int128 a, int n) { u64 l = (u64)a, h = (u64)(a >> 64); return n & 64 ? JS_BOTH(l << (n & 63), 0) : n ? JS_BOTH(h << n | l >> (64 - n), l << n) : a; }
__int128 __lshrti3(__int128 a, int n) { u64 l = (u64)a, h = (u64)(a >> 64); return n & 64 ? JS_BOTH(0, h >> (n & 63)) : n ? JS_BOTH(h >> n, h << (64 - n) | l >> n) : a; }
__int128 __ashrti3(__int128 a, int n) { u64 l = (u64)a, h = (u64)(a >> 64); return n & 64 ? JS_BOTH((i64)h >> 63, (i64)h >> (n & 63)) : n ? JS_BOTH((i64)h >> n, h << (64 - n) | l >> n) : a; }
#endif
