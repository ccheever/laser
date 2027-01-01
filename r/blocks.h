// What the C from `blocks/Blocks/Print.lean` stands on: vectors, and where the first lane is that is set.
typedef unsigned __int128 u128;
#define RARE(x) __builtin_expect(!!(x), 0)
#define LANES(n, w) typedef u##w L##n##_##w __attribute__((vector_size(n * w / 8))); typedef i##w S##n##_##w __attribute__((vector_size(n * w / 8))); \
    typedef L##n##_##w L##n##_##w##_ __attribute__((aligned(1), may_alias));
#define WIDTHS(n) LANES(n, 8) LANES(n, 16) LANES(n, 32) LANES(n, 64)
WIDTHS(2) WIDTHS(4) WIDTHS(8) WIDTHS(16) WIDTHS(32) WIDTHS(64)
// The number of the first lane that is not 0, or how many lanes there are. Up to 8 bytes are one word, and of 16 bytes 4 bits each are. With
// more it first asks if there is any, in the same words as `any`, so that C does nothing else where there is none.
#define FIRST8(n, w) static inline u32 first##n##_##w(L##n##_##w x) { u64 m = 0; memcpy(&m, &x, n * w / 8); return m ? (u32)__builtin_ctzll(m) / w : n; }
#define FIRST16(n, w) static inline u32 first##n##_##w(L##n##_##w x) { L8_16 y; L##n##_##w z = (L##n##_##w)(x != 0); u64 m; memcpy(&y, &z, 16); L8_8 s = __builtin_convertvector(y >> 4, L8_8); \
    memcpy(&m, &s, 8); return m ? (u32)__builtin_ctzll(m) / (64 / n) : n; }
#define FIRST(n, half, w) static inline u32 first##n##_##w(L##n##_##w x) { if (!__builtin_reduce_max(ASKED_(x))) return n; \
    struct { L##half##_##w a, b; } h; memcpy(&h, &x, sizeof h); \
    return __builtin_reduce_max(ASKED_(h.a)) ? first##half##_##w(h.a) : half + first##half##_##w(h.b); }
FIRST8(2, 8) FIRST8(4, 8) FIRST8(8, 8) FIRST8(2, 16) FIRST8(4, 16) FIRST8(2, 32) FIRST16(16, 8) FIRST16(8, 16) FIRST16(4, 32) FIRST16(2, 64)
FIRST(32, 16, 8) FIRST(64, 32, 8) FIRST(16, 8, 16) FIRST(32, 16, 16) FIRST(64, 32, 16)
// Sums and products of 64 bits, where some Clangs may lose half of a word: see `whole_` in rt.h.
#define WHOLE64(n, name, op) static INLINE L##n##_64 name##n##_64(L##n##_64 x, L##n##_64 y) { WHOLE_LANES(x) WHOLE_LANES(y) return ADDED_(x op y); }
#define SUMS64(n) WHOLE64(n, add, +) WHOLE64(n, sub, -) static INLINE L##n##_64 mul##n##_64(L##n##_64 x, L##n##_64 y) { WHOLE_LANES(x) WHOLE_LANES(y) TIMES_(L2_64, x, y) return x; } \
    static INLINE u64 sum##n##_64(L##n##_64 x) { WHOLE_LANES(x) return __builtin_reduce_add(ASKED_(x)); }
SUMS64(2) SUMS64(4) SUMS64(8) SUMS64(16) SUMS64(32) SUMS64(64)
// Other products, `r` lanes in a register.
#define TIMES(n, w, r) static INLINE L##n##_##w mul##n##_##w(L##n##_##w x, L##n##_##w y) { TIMES_(L##r##_##w, x, y) return x; }
TIMES(2, 8, 2) TIMES(4, 8, 4) TIMES(8, 8, 8) TIMES(16, 8, 16) TIMES(32, 8, 16) TIMES(64, 8, 16) TIMES(2, 16, 2) TIMES(4, 16, 4) TIMES(8, 16, 8) TIMES(16, 16, 8) TIMES(32, 16, 8) TIMES(64, 16, 8)
TIMES(2, 32, 2) TIMES(4, 32, 4) TIMES(8, 32, 4) TIMES(16, 32, 4) TIMES(32, 32, 4) TIMES(64, 32, 4)
#define PICK_(m, a, b) ({ __auto_type m_ = ONE_OF_(m); (m_ & (a)) | (~m_ & (b)); })
FIRST(8, 4, 32) FIRST(16, 8, 32) FIRST(32, 16, 32) FIRST(64, 32, 32) FIRST(4, 2, 64) FIRST(8, 4, 64) FIRST(16, 8, 64) FIRST(32, 16, 64) FIRST(64, 32, 64)
