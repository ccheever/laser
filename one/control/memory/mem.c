// Upper bounds, in rounds of random order. Prints round, kernel, and the nanoseconds of the plain way, the plain way again, and the other one.
#include <arm_neon.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#ifdef __ARM_FEATURE_SME
#include <arm_sme.h>
#endif
typedef uint64_t u64; typedef uint32_t u32; typedef uint16_t u16; typedef uint8_t u8;
static u64 now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
#define NO __attribute__((noinline))
#define KEEP __asm__ volatile("" ::: "memory")
NO static float dot32(const float *a, const float *b, u32 n) { float32x4_t s[4] = {0}; for (u32 i = 0; i < n; i += 16) for (int k = 0; k < 4; k++) s[k] = vfmaq_f32(s[k], vld1q_f32(a + i + 4 * k), vld1q_f32(b + i + 4 * k)); return vaddvq_f32(s[0] + s[1] + s[2] + s[3]); }
NO static float dot16(const u16 *a, const float *b, u32 n) { float32x4_t s[4] = {0}; for (u32 i = 0; i < n; i += 16) for (int k = 0; k < 4; k++) s[k] = vfmaq_f32(s[k], vcvt_f32_f16(vreinterpret_f16_u16(vld1_u16(a + i + 4 * k))), vld1q_f32(b + i + 4 * k)); return vaddvq_f32(s[0] + s[1] + s[2] + s[3]); }
// What an author can write today: the same with whole numbers, on lanes, for all numbers that are neither infinite nor NaN.
NO static float dot16_by_hand(const u16 *a, const float *b, u32 n) { float32x4_t s[4] = {0}; const float32x4_t m = vreinterpretq_f32_u32(vdupq_n_u32(0x77800000));
    for (u32 i = 0; i < n; i += 16) for (int k = 0; k < 4; k++) { uint32x4_t h = vmovl_u16(vld1_u16(a + i + 4 * k)); float32x4_t x = vmulq_f32(vreinterpretq_f32_u32(vshlq_n_u32(vandq_u32(h, vdupq_n_u32(0x7fff)), 13)), m);
        x = vreinterpretq_f32_u32(vorrq_u32(vreinterpretq_u32_f32(x), vshlq_n_u32(vandq_u32(h, vdupq_n_u32(0x8000)), 16))); s[k] = vfmaq_f32(s[k], x, vld1q_f32(b + i + 4 * k)); } return vaddvq_f32(s[0] + s[1] + s[2] + s[3]); }
NO static float dotb16(const u16 *a, const float *b, u32 n) { float32x4_t s[4] = {0}; for (u32 i = 0; i < n; i += 16) for (int k = 0; k < 4; k++) s[k] = vfmaq_f32(s[k], vreinterpretq_f32_u32(vshll_n_u16(vld1_u16(a + i + 4 * k), 16)), vld1q_f32(b + i + 4 * k)); return vaddvq_f32(s[0] + s[1] + s[2] + s[3]); }
NO static u64 sum8(const u8 *p, u64 n) { uint64x2_t s = {0}; for (u64 i = 0; i < n; i += 16) s = vpadalq_u32(s, vpaddlq_u16(vpaddlq_u8(vld1q_u8(p + i)))); return s[0] + s[1]; }
NO static void scale(float *to, const float *a, u64 n) { for (u64 i = 0; i < n; i += 8) { float32x4_t x = vld1q_f32(a + i) * 1.5f, y = vld1q_f32(a + i + 4) * 1.5f; __asm__ volatile("stp %q0, %q1, [%2]" :: "w"(x), "w"(y), "r"(to + i) : "memory"); } }
NO static void scale_nt(float *to, const float *a, u64 n) { for (u64 i = 0; i < n; i += 8) { float32x4_t x = vld1q_f32(a + i) * 1.5f, y = vld1q_f32(a + i + 4) * 1.5f; __asm__ volatile("stnp %q0, %q1, [%2]" :: "w"(x), "w"(y), "r"(to + i) : "memory"); } }
typedef struct { u64 id; u32 price, qty; u64 at; float x, y; u32 group, flags; u64 name; } Row;       // 48 bytes
NO static u64 rows_sum(const Row *r, u32 n) { u64 s = 0; for (u32 i = 0; i < n; i++) s += r[i].price; return s; }
NO static u64 col_sum(const u32 *r, u32 n) { u64 s = 0; for (u32 i = 0; i < n; i++) s += r[i]; return s; }
#define M 256
NO static void mul(float *c, const float *a, const float *b) {      // 4 x 16 at a time, b as it lies
    for (int j = 0; j < M; j += 16) for (int i = 0; i < M; i += 4) { float32x4_t s[4][4]; for (int r = 0; r < 4; r++) for (int k = 0; k < 4; k++) s[r][k] = vdupq_n_f32(0);
        for (int l = 0; l < M; l++) { float32x4_t y[4]; for (int k = 0; k < 4; k++) y[k] = vld1q_f32(b + l * M + j + 4 * k);
            for (int r = 0; r < 4; r++) for (int k = 0; k < 4; k++) s[r][k] = vfmaq_n_f32(s[r][k], y[k], a[(i + r) * M + l]); }
        for (int r = 0; r < 4; r++) for (int k = 0; k < 4; k++) vst1q_f32(c + (i + r) * M + j + 4 * k, s[r][k]); } }
#ifdef __ARM_FEATURE_SME
// Rows of `a` lie across, and a tile wants them down: so they are turned around first, outside of the other mode.
__arm_new("za") __arm_locally_streaming NO static void mul_tiles(float *c, const float *t, const float *b) {
    u64 w = svcntsw(); svbool_t p = svptrue_b32(); svcount_t p4 = svptrue_c32();
    for (int i = 0; i < M; i += w) for (int j = 0; j < M; j += 4 * w) { svzero_za();
        for (int l = 0; l < M; l++) { svfloat32_t x = svld1_f32(p, t + i * M + l * w); svfloat32x4_t y = svld1_f32_x4(p4, b + l * M + j);
            svmopa_za32_f32_m(0, p, p, x, svget4_f32(y, 0)); svmopa_za32_f32_m(1, p, p, x, svget4_f32(y, 1)); svmopa_za32_f32_m(2, p, p, x, svget4_f32(y, 2)); svmopa_za32_f32_m(3, p, p, x, svget4_f32(y, 3)); }
        for (u64 r = 0; r < w; r++) { float *to = c + (i + r) * M + j; svst1_hor_za32(0, r, p, to); svst1_hor_za32(1, r, p, to + w); svst1_hor_za32(2, r, p, to + 2 * w); svst1_hor_za32(3, r, p, to + 3 * w); } }
}
NO static void mul_sme(float *c, const float *a, const float *b) {
    static float t[M * M] __attribute__((aligned(16384))); enum { W = 16 };
    for (int i = 0; i < M; i += W) for (int l = 0; l < M; l++) for (int r = 0; r < W; r++) t[i * M + l * W + r] = a[(i + r) * M + l];
    mul_tiles(c, t, b);
}
#endif
static volatile double sink;
int main(int c, char **v) {
    int rounds = atoi(v[1]); u64 rng = 88172645463325252;
    enum { D = 768, V = 40000 }; float *big = malloc(D * V * 4ul), *q = malloc(D * 4); u16 *half = malloc(D * V * 2ul), *brain = malloc(D * V * 2ul);
    for (u64 i = 0; i < D * V; i++) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; float16_t h = (float16_t)((int)(rng % 2001) - 1000) / 1000; big[i] = h; memcpy(half + i, &h, 2); u32 b; memcpy(&b, big + i, 4); brain[i] = b >> 16; } for (int i = 0; i < D; i++) q[i] = big[i];
    u8 *raw = aligned_alloc(16384, 1 << 16); memset(raw, 3, 1 << 16); enum { NT = 32 << 20 }; float *src = calloc(NT, 4), *dst = calloc(NT, 4); for (u64 i = 0; i < NT; i++) src[i] = i, dst[i] = 0;
    enum { R = 4000000 }; Row *rows = calloc(R, sizeof *rows); u32 *price = malloc(R * 4ul); for (u32 i = 0; i < R; i++) price[i] = rows[i].price = i * 2654435761u;
    float *A = aligned_alloc(16384, M * M * 4), *B = aligned_alloc(16384, M * M * 4), *C = aligned_alloc(16384, M * M * 4), *E = aligned_alloc(16384, M * M * 4); for (int i = 0; i < M * M; i++) A[i] = i % 7, B[i] = i % 5;
    mul(C, A, B);
#ifdef __ARM_FEATURE_SME
    mul_sme(E, A, B); if (memcmp(C, E, M * M * 4)) return puts("SME gives something else"), 1;
#endif
    static const char *names[] = {"half_small", "half_large", "half_by_hand", "brain_hand", "align64_l1", "stnp", "columns", "matrix_sme"};
    for (int k = -2; k < rounds; k++) for (int w = 0; w < 8; w++) {
        u64 t[3]; int o[3] = {0, 1, 2}; for (int i = 2; i > 0; i--) { rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; int j = rng % (i + 1), s = o[i]; o[i] = o[j]; o[j] = s; }
        for (int i = 0; i < 3; i++) { int other = o[i] == 2; double s = 0; u64 a = now();
            switch (w) {
            case 0: for (int r = 0; r < 200; r++) for (int j = 0; j < 40; j++) { KEEP; s += other ? dot16(half + j * D, q, D) : dot32(big + j * D, q, D); } break;          // in the cache
            case 1: for (int j = 0; j < V; j++) s += other ? dot16(half + j * D, q, D) : dot32(big + j * D, q, D); break;                                          // 118 MB against 59
            case 2: for (int j = 0; j < V; j++) s += other ? dot16(half + j * D, q, D) : dot16_by_hand(half + j * D, q, D); break;
            case 3: for (int j = 0; j < V; j++) s += other ? dotb16(brain + j * D, q, D) : dot32(big + j * D, q, D); break;
            case 4: for (int r = 0; r < 2000; r++) { KEEP; s += sum8(raw + (other ? 0 : 16), 32768); } break;
            case 5: (other ? scale_nt : scale)(dst, src, NT); break;
            case 6: for (int r = 0; r < 4; r++) s += other ? col_sum(price, R) : rows_sum(rows, R); break;
            case 7:
#ifdef __ARM_FEATURE_SME
                for (int r = 0; r < 8; r++) (other ? mul_sme : mul)(C, A, B);
#endif
                break; }
            t[o[i]] = now() - a + 1; sink += s; }
        if (k >= 0) printf("%d %s %llu %llu %llu\n", k, names[w], t[0], t[1], t[2]);
    }
}
