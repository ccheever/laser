#include <stdint.h>
#include <stdbool.h>
typedef uint32_t u32; typedef int64_t i64; typedef uint64_t u64;
static bool fill(i64 *m, u32 n, i64 from, i64 to, i64 x) { if (from < 0 || to < from || to > (i64)n) return false; for (i64 i = from; i < to; i++) m[i] = x; return true; }
__attribute__((flatten)) i64 machine(const u32 *code, u32 n, i64 *m, u32 size) {
    i64 r[256] = {0}; u32 at = 0;
    while (at < n) {
        u32 w = code[at], a = w >> 8 & 255, b = w >> 16 & 255, c = w >> 24, go = at + 1 + ((int32_t)w >> 24);
        at++;
        switch (w & 255) {
        case 0: return r[a];
        case 1: r[a] = w >> 16; break;
        case 2: r[a] = r[b]; break;
        case 3: r[a] = (i64)((u64)r[b] + (u64)r[c]); break;
        case 4: r[a] = (i64)((u64)r[b] - (u64)r[c]); break;
        case 5: r[a] = (i64)((u64)r[b] * (u64)r[c]); break;
        case 6: if (r[c] <= 0) return -2; r[a] = r[b] % r[c]; break;
        case 7: r[a] = r[b] >> (c & 63); break;
        case 8: if (r[a] < r[b]) { __asm__ volatile(""); at = go; } break;
        case 9: if (r[a] == r[b]) { __asm__ volatile(""); at = go; } break;
        case 10: at = w >> 16; break;
        case 11: if ((u64)r[b] >= size) return -3; r[a] = m[r[b]]; break;
        case 12: if ((u64)r[b] >= size) return -3; m[r[b]] = r[a]; break;
        case 13: if (!fill(m, size, r[a], r[b], r[c])) return -3; break;
        default: return -4;
        }
    }
    return -1;
}
