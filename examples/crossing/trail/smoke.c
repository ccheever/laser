// Standalone calibration and an intentionally incorrect capacity control.
#include "api.h"
static U push(Read src, Edit dst, U n, W *out) {
    if (dst.len>MAX || n>dst.len) { *out=UINT64_MAX; return 0; }
    U i=0;
    for (; i<src.len; i++) {
#ifdef WRONG
        if (n==dst.len) break;
#endif
        if (n && dst.ptr[n-1]==src.ptr[i]) n--;
        else if (n<dst.len) dst.ptr[n++]=src.ptr[i];
        else break;
    }
    *out=((W)i<<32)|n;
    return 0;
}
static U sum(Read t, U n, U *out) {
    U s=n;
    if (n>t.len || t.len>MAX) s=UINT32_MAX;
    else for (U i=0; i<n; i++) s+=t.ptr[i]&255;
    *out=s;
    return 0;
}
#define MAKE(a) \
U a##_feed(Read s, Edit d, U n, W *out) { return push(s,d,n,out); } \
U a##_fare(Read t, U n, U *out) { return sum(t,n,out); }
MAKE(elm)
MAKE(rain)
MAKE(gale)
MAKE(gold)
