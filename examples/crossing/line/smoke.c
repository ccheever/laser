// @ref LLP 0049.019#before-dispatch — exercise the evaluator before any submission.
#include "api.h"
static U fit(Read a,Edit d,U n,U x,W *p) {
    *p=UINT64_MAX;
    if(n>d.len || d.len>MAX) return 0;
    W end=n ? d.ptr[n-1]:0;
    for(U i=0;i<a.len && n<d.len;i++) {
        W next=end+a.ptr[i];
        if(next>x) break;
        end=next;
        d.ptr[n++]=(U)end;
    }
    *p=((W)n<<32)|end;
    return 0;
}
static U hit(Read a,U n,U x,U *p) {
    *p=UINT32_MAX;
    if(n>a.len || a.len>MAX) return 0;
    U k=0;
    while(k<n) {
        U m=k+(n-k)/2;
#ifdef WRONG
        if(a.ptr[m]<x) k=m+1;
#else
        if(a.ptr[m]<=x) k=m+1;
#endif
        else n=m;
    }
    *p=k;
    return 0;
}
#define TRY(name) \
    U name##_fit(Read a,Edit d,U n,U x,W *p) {return fit(a,d,n,x,p);} \
    U name##_hit(Read a,U n,U x,U *p) {return hit(a,n,x,p);}
TRY(elm)
TRY(rain)
TRY(gale)
TRY(gold)
