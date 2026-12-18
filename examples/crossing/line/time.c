// @ref LLP 0049.019#before-dispatch — cold logical line each iteration.
// Storage can be reused by setting used to zero. No free conversion.
#define _DARWIN_C_SOURCE
#include "api.h"
#include <time.h>
static _Alignas(64) U src[4120],dst[4120];
static U ends[4097];
typedef struct {
    Read a,b;
    Edit line;
    U width,limit,points[8],n,reps;
    W first,second,hits;
} Task;
static U below(U x,U n) {
    U k=0;
    while(k<n && ends[k+1]<=x) ++k;
    return k;
}
static Task prepare(U shape,U trial,U seed) {
    U n=((U[]){17,257,4096})[shape], start=n/3;
    U *p=src+(trial/3)%4, *d=dst+(trial/6+trial%2)%4;
    for(U i=0;i<n;i++) {
        seed=seed*1664525u+1013904223u;
        p[i]=i%7 ? (seed>>26):0;
        ends[i+1]=ends[i]+p[i];
        d[i]=seed;
    }
    U stop=trial%3==0 ? n:trial%3==1 ? n-3:start+2;
    U limit=ends[stop];
    while(stop<n && ends[stop+1]<=limit) ++stop;
    Task t={{p,start},{p+start,n-start},{d,n},ends[start],limit,
            {ends[start]/2,0,limit,limit/3,ends[stop/2],limit*3/4,limit+1,seed%(limit+1)},
            n,((U[]){4096,768,64})[shape],((W)start<<32)|ends[start],((W)stop<<32)|limit,0};
    for(U i=0;i<8;i++) t.hits+=below(t.points[i],i?stop:start);
    return t;
}

__attribute__((noinline))
static W measure(const Arm *a,Task t,U full,U reps) {
    Read line={t.line.ptr,t.n};
    W sum=0,v=0;
    U errors=0,r=0;
    W begin=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for(U i=0;i<reps;i++) {
        errors|=a->fit(t.a,t.line,0,t.width,&v);
        sum+=v;
        U k=(U)(v>>32);
        if(full) {
            errors|=a->hit(line,k,t.points[0],&r);
            sum+=r;
        }
        errors|=a->fit(t.b,t.line,k,t.limit,&v);
        sum+=v;
        if(full) for(U q=1;q<8;q++) {
            errors|=a->hit(line,(U)(v>>32),t.points[q],&r);
            sum+=r;
        }
    }
    W elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-begin;
    assert(!errors && sum==reps*(t.first+t.second+(full?t.hits:0)));
    return elapsed;
}

int main(int argc,char **argv) {
    if(argc==1) { check(); return 0; }
    assert(argc==3);
    U trial=atoi(argv[1]),seed=(U)strtoul(argv[2],NULL,10);
    for(U i=0;i<6;i++) {
        U test=(i+trial)%6, shape=test/2, full=test%2;
        Task t=prepare(shape,trial,seed);
        if(!full && shape==0) t.reps*=2;
        for(U a=0;a<6;a++) measure(&arms[a],t,full,4);
        for(U pass=0;pass<2;pass++) {
            for(U j=0;j<6;j++) {
                U id=((pass ? 5-j:j)+trial+trial/6)%6;
                U reps=t.reps+(id==5?t.reps/4:0);
                W dt=measure(&arms[id],t,full,reps);
                printf("%u,%u,%u,%s,%u,%llu\n",t.n,full,pass,arms[id].name,t.reps,(unsigned long long)dt);
            }
        }
    }
}
