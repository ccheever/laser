// @ref LLP 0049.014#decision-before-measurement — same ABI and table layout.
#include "opal/native/area.h"
#include "jade/native/area.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef uint32_t U;
typedef uint64_t Wide;
typedef LaserSliceU32 Read;
typedef LaserMutSliceU32 Write;
typedef U Extend(Read, Read, Write, U *);
typedef U Build(U, U, Read, Write, U *);
typedef U Query(U, U, Read, U, U, U, U, U, Wide *);
extern Extend natural_extend, tuned_extend;
extern Build natural_construct, tuned_construct;
extern Query natural_query, tuned_query;

extern void ComputeCumulativeSumRow_NEON(const uint8_t *, int32_t *, const int32_t *, int);

U expert_extend(Read row, Read prev, Write dst, U *ok) {
    *ok = dst.len == prev.len && 4ULL * row.len == dst.len;
    if (*ok && row.len)
        ComputeCumulativeSumRow_NEON((const uint8_t *)row.ptr, (int32_t *)dst.ptr,
                                     (const int32_t *)prev.ptr, row.len);
    return 0;
}

U expert_construct(U w, U h, Read image, Write table, U *ok) {
    Wide n = (Wide)w*h;
    *ok = w && h && n <= 0x3fffffff && image.len == n && table.len == 4*n;
    if (!*ok) return 0;
    // Follow ARGBComputeCumulativeSum. Read the zero-initialized first row
    // before overwriting it. Later rows read only the previous row.
    int32_t *above = (int32_t *)table.ptr;
    memset(above, 0, 4*w*sizeof(U));
    for (U y = 0; y < h; ++y) {
        int32_t *next = (int32_t *)(table.ptr + 4*w*y);
        ComputeCumulativeSumRow_NEON((const uint8_t *)(image.ptr + w*y), next, above, w);
        above = next;
    }
    return 0;
}

typedef struct {
    const char *name;
    Extend *row;
    Build *build;
    Query *query;
} Arm;

static const Arm arms[] = {
    {"opal", opal_extend, opal_construct, opal_query},
    {"jade", jade_extend, jade_construct, jade_query},
    {"natural", natural_extend, natural_construct, natural_query},
    {"tuned", tuned_extend, tuned_construct, tuned_query},
    {"expert", expert_extend, expert_construct, tuned_query},
    {"repeat", opal_extend, opal_construct, opal_query},
    {"raw", NULL, NULL, NULL},
    {"raw_repeat", NULL, NULL, NULL}
};

enum { CHECKED = 5, QUERIES = 64 };
typedef struct { U x0,y0,x1,y1,c; } Box;
static Wide ask(Query *f, U w, U h, Read t, Box r) {
    Wide out = 0x123456789abcdef0ULL;
    assert(f(w,h,t,r.x0,r.y0,r.x1,r.y1,r.c,&out) == 0);
    return out;
}

static U random_word(U *state) {
    *state = *state * 1664525 + 1013904223;
    return *state ^ (*state >> 16);
}

static U byte(U pixel, U c) { return (pixel >> (8*c)) & 255; }

static Wide sum(const U *image, U w, Box b) {
    Wide total = 0;
    for (U y = b.y0; y < b.y1; ++y)
        for (U x = b.x0; x < b.x1; ++x)
            total += byte(image[y*w+x],b.c);
    return (U)total;
}

static void oracle(U w, U h, const U *image, U *table) {
    for (U y = 0; y < h; ++y)
        for (U x = 0; x < w; ++x)
            for (U c = 0; c < 4; ++c) {
                U j = 4*(y*w+x)+c;
                U a = y ? table[j-4*w] : 0;
                U b = x ? table[j-4] : 0;
                U d = x && y ? table[j-4*w-4] : 0;
                table[j] = a+b-d+byte(image[y*w+x],c);
            }
}

static void prefix(U w, const U *pixels, const U *prev, U *dst) {
    for (U c = 0; c < 4; ++c) {
        Wide count = 0;
        for (U x = 0; x < w; ++x) {
            count += byte(pixels[x], c);
            dst[4*x+c] = (U)(count + prev[4*x+c]);
        }
    }
}
