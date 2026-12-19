// @ref LLP 0046.048#trail-rehearsal — two updates, optionally two live consumers.
#define _DARWIN_C_SOURCE
#include "api.h"
#include <time.h>
static _Alignas(64) U src[4120], dst[4120];
typedef struct {
    Read chunk[2];
    Edit trail;
    W expected[2];
    U fare[2],size,reps;
} Task;

// Generate each family independently of candidate representations.
// Families 0,1,2 have slack. Family 3 fills and crosses capacity.
static Task prepare(U size,U family,U seed,U phase) {
    U n=((U[]){17,257,4096})[size], cut=n/3;
    U stack[4096], k=0, total=0, cap=family==3 ? n*3/4:n;
    U *p=src+phase%8, *d=dst+(phase/8)%8;
    Task t={{{p,cut},{p+cut,n-cut}},{d,cap},{0,0},{0,0},n,((U[]){3072,256,16})[size]};
    for(U i=0;i<n;i++) {
        seed=1664525*seed+1013904223;
        U v=seed;
        if (family==1 && (i&1)) v=p[i-1];
        if (family==2 && k && (seed>>28)<7) v=stack[k-1];
        if (family==3 && i==cap) v=p[i-1];
        p[i]=v; d[i]=seed;
        if (k && stack[k-1]==v) { --k; total-=1+(v&255); }
        else if (k<cap) { stack[k++]=v; total+=1+(v&255); }
        else { t.expected[1]=((W)(i-cut)<<32)|k; t.fare[1]=total; break; }
        if (i+1==cut || i+1==n) {
            U part=(i+1==n);
            t.expected[part]=((W)(part?n-cut:cut)<<32)|k;
            t.fare[part]=total;
        }
    }
    return t;
}

__attribute__((noinline))
static W measure(const Arm *a, const Task *t, U full, U reps) {
    Read trail={t->trail.ptr,t->trail.len};
    W sum=0, r=0;
    U bad=0, f=0;
    W begin=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for (U i=0;i<reps;i++) {
        bad|=a->feed(t->chunk[0],t->trail,0,&r);
        sum+=r;
        if (full) { bad|=a->fare(trail,(U)r,&f); sum+=f; }
        bad|=a->feed(t->chunk[1],t->trail,(U)r,&r);
        sum+=r;
        if (full) { bad|=a->fare(trail,(U)r,&f); sum+=f; }
    }
    W ns=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-begin;
    assert(!bad && sum==reps*(t->expected[0]+t->expected[1]+(full?t->fare[0]+t->fare[1]:0)));
    return ns;
}

int main(int argc,char **argv) {
    if (argc==1) { check(); return 0; }
    assert(argc==3);
    U t=atoi(argv[1]), seed=(U)strtoul(argv[2],NULL,10);
    for (U block=0;block<24;block++) {
        U id=(block+t)%24, size=id/8, family=(id/2)%4, full=id%2;
        Task task=prepare(size,family,seed+size*37+family,seed%64);
        for (U a=0;a<6;a++) measure(&arms[a],&task,full,3);
        for (U pass=0;pass<2;pass++) for (U j=0;j<6;j++) {
            U arm=(t+(pass?5-j:j))%6;
            U reps=task.reps+(arm==5 ? task.reps/4:0);
            W elapsed=measure(&arms[arm],&task,full,reps);
            printf("%u,%u,%u,%u,%s,%u,%llu\n",task.size,family,full,pass,arms[arm].name,
                   task.reps,(unsigned long long)elapsed);
        }
    }
}
