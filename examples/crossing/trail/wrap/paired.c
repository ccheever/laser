// @ref LLP 0049.017.011#following-the-outer-call
// prepare.h is the unmodified Trail task generator up to measure().
#include "prepare.h"
#include "trial.h"

typedef U Settle(LaserSliceU32, LaserMutSliceU32, U, U, W *);
extern Settle elm_settle, scalar_settle, tuned_settle;
extern U elm_charge(Read,Edit,U,Receipt *);
extern U elm_revisit(Read,Edit,U,Receipt *);

static U assembly(LaserSliceU32 r,LaserMutSliceU32 t,U used,U flag,W *y) {
    (void)flag;
    W packet;
    U price;
    U status=gold_feed((Read){r.ptr,r.len},(Edit){t.ptr,t.len},used,&packet);
    if (status) return status;
    status=gold_fare((Read){t.ptr,t.len},(U)packet,&price);
    if (!status) *y=((W)price<<32)|(U)packet;
    return status;
}

// @ref LLP 0049.017.011#replacing-the-reader
#ifdef COMPARE_VECTOR
extern Settle base_settle;
#define CONTROL base_settle
#define CONTROL_NAME "previous"
#else
#define CONTROL same_calls
#define CONTROL_NAME "clang"
static U same_calls(LaserSliceU32 r,LaserMutSliceU32 t,U used,U flag,W *y) {
    Receipt result;
    Read a={r.ptr,r.len};
    Edit b={t.ptr,t.len};
    U status=flag?elm_revisit(a,b,used,&result):elm_charge(a,b,used,&result);
    if (!status) *y=((W)result.price<<32)|(U)result.packet;
    return status;
}
#endif

enum { COUNT=6 };
static Settle *const impl[COUNT]={
    elm_settle,k_settle,CONTROL,assembly,scalar_settle,tuned_settle
};

// One indirect call per visit for every candidate, with both output
// words consumed. Start empty and reuse the exact same initialized storage.
__attribute__((noinline))
static W run(Settle *fn,const Task *t,U reps) {
    LaserSliceU32 a={t->chunk[0].ptr,t->chunk[0].len},b={t->chunk[1].ptr,t->chunk[1].len};
    LaserMutSliceU32 trail={t->trail.ptr,t->trail.len};
    U status=0;
    W x=0,y=0,sx=0,sy=0;
    W begin=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for(U i=0;i<reps;i++) {
        status|=fn(a,trail,0,0,&x);
        status|=fn(b,trail,(U)x,1,&y);
        sx+=x; sy+=y;
    }
    W ns=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-begin;
    assert(!status);
    assert(sx==reps*(((W)t->fare[0]<<32)|(U)t->expected[0]));
    assert(sy==reps*(((W)t->fare[1]<<32)|(U)t->expected[1]));
    return ns;
}

void paired(void) {
    static const U order[COUNT]={0,1,5,2,4,3};
    puts("round,size,family,reps,linked,portable," CONTROL_NAME ",gold,scalar,tuned");
    for(U turn=0;turn<24;turn++) {
        for(U block=0;block<12;block++) {
            U task=(block+turn)%12;
            U seed=7261+turn*113+task;
            Task t=prepare(task/4,task%4,seed,seed%64);
            // Check the whole allocation on a fresh two-visit run.
            U initial[4096],expected[4096];
            size_t bytes=t.trail.len*sizeof(U);
            memcpy(initial,t.trail.ptr,bytes);
            for(U j=0;j<COUNT;j++) {
                memcpy(t.trail.ptr,initial,bytes);
                run(impl[j],&t,1);
                if (!j) memcpy(expected,t.trail.ptr,bytes);
                else assert(!memcmp(t.trail.ptr,expected,bytes));
            }
            W times[COUNT];
            U reps=4*t.reps;
            for(U j=0;j<COUNT;j++) {
                U arm=(order[j]+turn+task)%COUNT;
                run(impl[arm],&t,3);
                times[arm]=run(impl[arm],&t,reps);
            }
            printf("%u,%u,%u,%u",turn,t.size,task%4,reps);
            for(U j=0;j<COUNT;j++) printf(",%llu",(unsigned long long)times[j]);
            putchar('\n');
        }
    }
}
