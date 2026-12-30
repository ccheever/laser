#include <stdint.h>
#include <string.h>
#include <stdbool.h>
typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8; typedef uint16_t u16;
#define P __attribute__((packed))
typedef struct P { u8 a, b, c, d; } B4; typedef struct P { u16 a, b, c; } H3; typedef struct P { u32 a, b, c; } V3; typedef struct P { u32 a, b, c, d; } V4; typedef struct P { u8 a, b; u16 c; u32 d; } M4; typedef struct P { u16 a, b; } H2;
static inline bool f_B4(const B4 *a, const B4 *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c) & (a->d == b->d); }
static inline bool f_H3(const H3 *a, const H3 *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c); }
static inline bool f_V3(const V3 *a, const V3 *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c); }
static inline bool f_V4(const V4 *a, const V4 *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c) & (a->d == b->d); }
static inline bool f_M4(const M4 *a, const M4 *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c) & (a->d == b->d); }
static inline bool f_H2(const H2 *a, const H2 *b) { return (a->a == b->a) & (a->b == b->b); }
#define WORDS(T, U) static inline bool w_##T(const T *a, const T *b) { U x, y; memcpy(&x, a, sizeof x); memcpy(&y, b, sizeof y); return x == y; }
WORDS(B4, u32) WORDS(M4, u64) WORDS(H2, u32)
static inline bool w_V4(const V4 *a, const V4 *b) { u64 x[2], y[2]; memcpy(x, a, 16); memcpy(y, b, 16); return (x[0] == y[0]) & (x[1] == y[1]); }
static inline bool w_V3(const V3 *a, const V3 *b) { u64 x, y; u32 z, w; memcpy(&x, a, 8); memcpy(&y, b, 8); memcpy(&z, &a->c, 4); memcpy(&w, &b->c, 4); return (x == y) & (z == w); }
static inline bool w_H3(const H3 *a, const H3 *b) { u32 x, y; u16 z, w; memcpy(&x, a, 4); memcpy(&y, b, 4); memcpy(&z, &a->c, 2); memcpy(&w, &b->c, 2); return (x == y) & (z == w); }
#define ALL(X) X(B4) X(H3) X(V3) X(V4) X(M4) X(H2)
#define M(T) static inline bool m_##T(const T *a, const T *b) { return !memcmp(a, b, sizeof(T)); }
ALL(M)
#define LOOPS(T, e) u32 count_##e##_##T(const T *xs, u32 n, const T *key) { T k = *key; u32 c = 0; for (u32 i = 0; i < n; i++) { T x = xs[i]; c += e##_##T(&x, &k); } return c; } \
 u32 find_##e##_##T(const T *xs, u32 n, const T *key) { T k = *key; for (u32 i = 0; i < n; i++) { T x = xs[i]; if (e##_##T(&x, &k)) return i; } return n; } \
 u32 same_##e##_##T(const T *xs, u32 n) { u32 c = 0; for (u32 i = 1; i < n; i++) { T x = xs[i-1], y = xs[i]; c += e##_##T(&x, &y); } return c; } \
 u32 made_##e##_##T(const T *xs, u32 n, const T *key) { u32 c = 0; T k = *key; for (u32 i = 0; i < n; i++) { T x = xs[i]; x.a ^= i; x.b += c; if (e##_##T(&x, &k)) c++; } return c; }
#define EACH(T) LOOPS(T, f) LOOPS(T, w) LOOPS(T, m)
ALL(EACH)
