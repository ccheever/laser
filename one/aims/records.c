#include <stdint.h>
#include <string.h>
#include <stdbool.h>
#include <stddef.h>
typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8; typedef uint16_t u16;
#define P __attribute__((packed))
typedef struct P { u32 n; } One; typedef struct P { u32 a, b; } Half; typedef struct P { u64 a, b; } Two; typedef struct P { u8 k; u32 n; } Odd; typedef struct P { u16 a, b; u32 c; } Three;
typedef struct P { u64 n; } W;
#define FIELDS1(T) static inline bool f_##T(const T *a, const T *b) { return a->n == b->n; }
FIELDS1(One) FIELDS1(W)
static inline bool f_Half(const Half *a, const Half *b) { return (a->a == b->a) & (a->b == b->b); }
static inline bool f_Two(const Two *a, const Two *b) { return (a->a == b->a) & (a->b == b->b); }
static inline bool f_Odd(const Odd *a, const Odd *b) { return (a->k == b->k) & (a->n == b->n); }
static inline bool f_Three(const Three *a, const Three *b) { return (a->a == b->a) & (a->b == b->b) & (a->c == b->c); }
#define WORDS(T, U) static inline bool w_##T(const T *a, const T *b) { U x, y; memcpy(&x, a, sizeof x); memcpy(&y, b, sizeof y); return x == y; }
WORDS(One, u32) WORDS(W, u64) WORDS(Half, u64) WORDS(Three, u64)
static inline bool w_Two(const Two *a, const Two *b) { u64 x[2], y[2]; memcpy(x, a, 16); memcpy(y, b, 16); return (x[0] == y[0]) & (x[1] == y[1]); }
static inline bool w_Odd(const Odd *a, const Odd *b) { return f_Odd(a, b); }
#define ALL(X) X(One) X(W) X(Half) X(Two) X(Odd) X(Three)
#define M(T) static inline bool m_##T(const T *a, const T *b) { return !memcmp(a, b, sizeof(T)); }
ALL(M)
#define LOOPS(T, e) u32 count_##e##_##T(const T *xs, u32 n, const T *key) { T k = *key; u32 c = 0; for (u32 i = 0; i < n; i++) { T x = xs[i]; c += e##_##T(&x, &k); } return c; } \
 u32 find_##e##_##T(const T *xs, u32 n, const T *key) { T k = *key; for (u32 i = 0; i < n; i++) { T x = xs[i]; if (e##_##T(&x, &k)) return i; } return n; } \
 u32 same_##e##_##T(const T *xs, u32 n) { u32 c = 0; for (u32 i = 1; i < n; i++) { T x = xs[i-1], y = xs[i]; c += e##_##T(&x, &y); } return c; }
#define EACH(T) LOOPS(T, f) LOOPS(T, w) LOOPS(T, m)
ALL(EACH)
u32 count_plain_One(const u32 *xs, u32 n, const u32 *key) { u32 k = *key, c = 0; for (u32 i = 0; i < n; i++) c += xs[i] == k; return c; }
u32 count_plain_W(const u64 *xs, u32 n, const u64 *key) { u64 k = *key; u32 c = 0; for (u32 i = 0; i < n; i++) c += xs[i] == k; return c; }
