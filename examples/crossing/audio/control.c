// @ref LLP 0049.016#decision-before-measurement — compile twice.
// Keep the segment split and validation identical between C controls.
#include "api.h"
#ifdef USE_EXPERT
#define NAME(f) expert_##f
extern void ff_vector_clip_int32_neon(int32_t *, const int32_t *, int32_t, int32_t, int);
#else
#define NAME(f) loop_##f
#endif

static int capacity(U c) { return c && !(c%32) && c<=MAX_CAP; }

U NAME(clear)(Write h, U *out) {
    if (capacity(h.len)) {
        memset(h.ptr,0,h.len*sizeof(U));
        *out=0;
    } else *out=UINT32_MAX;
    return 0;
}

static inline void part(U *restrict dst, const U *restrict src, U n, U limit) {
    // Signed and unsigned 32-bit integers have corresponding representations here.
    int32_t hi=(int32_t)limit, lo=-hi;
#ifdef USE_EXPERT
    ff_vector_clip_int32_neon((int32_t *)dst,(const int32_t *)src,lo,hi,(int)n);
#else
    for (U i=0; i<n; ++i) {
        int32_t x=(int32_t)src[i];
        dst[i]=(U)(x<lo ? lo : x>hi ? hi : x);
    }
#endif
}

U NAME(push)(Read s, Write h, U p, U limit, U *out) {
    U c=h.len,n=s.len;
    if (!capacity(c) || !n || n>c || p>=c || ((p|n)&31) || limit>MAX_LIMIT) {
        *out=UINT32_MAX;
        return 0;
    }
    U first=n<c-p ? n : c-p;
    part(h.ptr+p,s.ptr,first,limit);
    if (n>first) part(h.ptr,s.ptr+first,n-first,limit);
    *out=p+n<c ? p+n : p+n-c;
    return 0;
}

U NAME(peek)(Read h, U p, U age, Wide *out) {
    U c=h.len;
    if (!capacity(c) || p>=c || p%32 || age>=c) *out=UINT64_MAX;
    else *out=h.ptr[(p>age ? p : p+c)-1-age];
    return 0;
}
