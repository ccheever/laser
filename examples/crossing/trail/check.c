// @ref LLP 0046.048#trail-rehearsal — check complete persistent state.
#include "api.h"
#ifndef MAPS
#define MAPS 0,0,0,0
#endif
#ifndef MASKS
#define MASKS 0,0,0,0
#endif
static const U reverse[]={MAPS}, mask[]={MASKS};
static U input[MAX+16],saved[MAX+16],slots[MAX+17],want[MAX+17],live[MAX];
static U rng=321203;
static U next(void) { rng=1664525*rng+1013904223; return rng; }
static U at(U a,U c,U i) { return reverse[a] ? c-1-i:i; }
static U cost(U n) {
    U s=0;
    for (U i=0;i<n;i++) s+=1+live[i]%256;
    return s;
}
static void same(U id,U c,U len,U n,U test) {
    if (memcmp(slots,want,(c+16)*4) || memcmp(input,saved,(len+16)*4)) {
        fprintf(stderr,"storage mismatch: %s capacity %u length %u used %u visit %u\n",
                arms[id].name,c,len,n,test);
        exit(2);
    }
}
static U step(U id,U c,U n,U len,U offset,U test) {
    U o=1+offset%12, d=1+(offset/12)%12;
    U *to=want+d;
    const Arm *a=&arms[id];
    U k=n,used=0;
    int valid=n<=c && c<=MAX;
    if (valid) {
        while (used<len) {
            U v=saved[o+used];
            if (k>0 && live[k-1]==v) --k;
            else {
                if (k==c) break;
                live[k]=v;
                to[at(id,c,k++)]=v^mask[id];
            }
            ++used;
        }
    }
    W expected=valid ? (((W)used<<32)+k) : UINT64_MAX;
    W output[3]={17,~expected,19};
    Read r={len ? input+o:NULL,len};
    Edit t={c ? slots+d:NULL,c};
    U status=a->feed(r,t,n,&output[1]);
    if (status || output[0]!=17 || output[1]!=expected || output[2]!=19) {
        fprintf(stderr,"feed mismatch: %s capacity %u length %u used %u visit %u expected %llu got %llu\n",
                a->name,c,len,n,test,(unsigned long long)expected,(unsigned long long)output[1]);
        exit(3);
    }
    same(id,c,len,n,test);
    U fare=valid?cost(k):UINT32_MAX, result[3]={23,~fare,29};
    assert(!a->fare((Read){t.ptr,c},k,&result[1]));
    assert(result[0]==23 && result[1]==fare && result[2]==29);
    same(id,c,len,n,test);
    return k;
}
static void exercise(U id,U c,U n,U len,U test) {
    U off=test%144,o=1+off%12,d=1+off/12;
    for (U i=0;i<c+16;i++) slots[i]=want[i]=next();
    if (n<=c && c<=MAX) {
        for (U i=0;i<n;i++) {
            U v=(test%7==0) ? UINT32_MAX:next()%9;
            live[i]=v;
            slots[d+at(id,c,i)]=want[d+at(id,c,i)]=v^mask[id];
        }
    }
    for (U turn=0;turn<4;turn++) {
        for (U i=0;i<len+16;i++) saved[i]=next();
        for (U i=0;i<len;i++) {
            U x=next();
            if (test%3==0) saved[o+i]=x>>29;
            else if (i && (x>>30)==0) saved[o+i]=saved[o+i-1];
        }
        if (n && n<=c && c<=MAX && len && turn%2==0) saved[o]=live[n-1];
        memcpy(input,saved,(len+16)*4);
        n=step(id,c,n,len,off,test);
        if (turn==1 && n<=c && c<=MAX) n/=2;
    }
}

void check(void) {
    for (U id=0;id<4;id++) {
        rng=321203;
        U test=0;
        for (U c=0;c<9;c++) for (U n=0;n<=c+1;n++) for (U len=0;len<12;len++)
            exercise(id,c,n,len,test++);
        for (U i=0;i<500;i++) {
            U c=next()%4097,n=next()%(c+1),len=next()%5100;
            exercise(id,c,n,len,test++);
        }
        exercise(id,5,UINT32_MAX,4,test++);
        exercise(id,MAX+1,0,1,test++);
        exercise(id,MAX,MAX,17,test++);
        exercise(id,MAX,0,MAX,test++);
        printf("%s %u visits ok\n", arms[id].name,test*4);
    }
}
