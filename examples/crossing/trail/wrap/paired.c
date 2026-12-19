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
#if defined(COMPARE_VECTOR) || defined(COMPARE_BATCH)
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

// @ref LLP 0049.017.011#carrying-state-through-blocks
#ifdef COMPARE_WIDE
enum { COUNT=8 };
extern Settle four_settle,retained_settle;
extern Feed four_feed,retained_feed;
#define MORE_NAMES ",four,retained,order"
#include <stdlib.h>
#include <string.h>
#else
enum { COUNT=6 };
#define MORE_NAMES ""
#endif
#ifdef COMPARE_BATCH
extern Settle matched_settle;
#define OTHER_RUST matched_settle
// @ref LLP 0049.017.011#restoring-room-after-a-pop
#ifdef COMPARE_REOPEN
#include "../reopen/tasks.h"
#define OTHER_NAME "renew"
#elif defined(COMPARE_STEP)
#define OTHER_NAME "step"
#else
#define OTHER_NAME "matched"
#endif
#else
#define OTHER_RUST scalar_settle
#define OTHER_NAME "scalar"
#endif
static Settle *const impl[COUNT]={
    elm_settle,k_settle,CONTROL,assembly,OTHER_RUST,tuned_settle,
#ifdef COMPARE_WIDE
    four_settle,retained_settle,
#endif
};

// One indirect call per visit for every candidate, with both output
// words consumed. Start empty and reuse the exact same initialized storage.
__attribute__((noinline))
static W integrated(U arm,const Task *t,U reps) {
    Settle *fn=impl[arm];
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

// @ref LLP 0049.017.011#replacing-the-writer
typedef W Measure(U,const Task *,U);
#ifdef COMPARE_BATCH
static void check_visits(const Task *t);
#endif

static void trials(Measure *run) {
#ifdef COMPARE_WIDE
    // One permutation per task. Sanitizer runs use the identity.
    const char *orders=getenv("TRAIL_ORDER");
    assert(!orders || strlen(orders)==24*12*COUNT);
#else
    static const U order[COUNT]={0,1,5,2,4,3};
#endif
#ifdef COMPARE_REOPEN
    const char *extra=getenv("TRAIL_RECOVERY");
    assert(!extra || !strcmp(extra,"1"));
    if(extra) fputs("tight_",stdout);
#endif
    puts("round,size,family,reps,linked,portable," CONTROL_NAME ",gold," OTHER_NAME ",tuned" MORE_NAMES);
    for(U turn=0;turn<24;turn++) {
        for(U block=0;block<12;block++) {
            U task=(block+turn)%12;
            U seed=7261+turn*113+task;
#ifdef COMPARE_REOPEN
            Task t=(extra?tight_task:prepare)(task/4,task%4,seed,seed%64);
#else
            Task t=prepare(task/4,task%4,seed,seed%64);
#endif
#ifdef COMPARE_BATCH
            // The frozen generator uses the append input for the initial
            // cell too. Start with different contents on every fresh run.
            for(U j=0;j<t.trail.len;j++) t.trail.ptr[j]=~t.trail.ptr[j];
            check_visits(&t);
#endif
            // Check the whole allocation on a fresh two-visit run.
            U initial[4096],expected[4096];
            size_t bytes=t.trail.len*sizeof(U);
            memcpy(initial,t.trail.ptr,bytes);
            for(U j=0;j<COUNT;j++) {
                memcpy(t.trail.ptr,initial,bytes);
                run(j,&t,1);
                if (!j) memcpy(expected,t.trail.ptr,bytes);
                else assert(!memcmp(t.trail.ptr,expected,bytes));
            }
            W times[COUNT];
            U reps=4*t.reps;
#ifdef COMPARE_WIDE
            const char *order=orders ? orders+(turn*12+task)*COUNT : "01234567";
            U seen=0;
#endif
            for(U j=0;j<COUNT;j++) {
#ifdef COMPARE_WIDE
                U arm=order[j]-'0';
                assert(arm<COUNT && !(seen & (1u<<arm)));
                seen|=1u<<arm;
#else
                U arm=(order[j]+turn+task)%COUNT;
#endif
                run(arm,&t,3);
                times[arm]=run(arm,&t,reps);
            }
            printf("%u,%u,%u,%u",turn,t.size,task%4,reps);
            for(U j=0;j<COUNT;j++) printf(",%llu",(unsigned long long)times[j]);
#ifdef COMPARE_WIDE
            printf(",%.*s",COUNT,order);
#endif
            putchar('\n');
        }
    }
}

void paired(void) { trials(integrated); }

#ifdef COMPARE_BATCH
extern Feed elm_refill,base_feed,base_refill,matched_feed;

static U portable(Read r,Edit t,U used,W *y) {
    return k_feed((LaserSliceU32){r.ptr,r.len},(LaserMutSliceU32){t.ptr,t.len},used,y);
}

static Feed *const calls[2][COUNT]={
    {elm_feed,portable,base_feed,gold_feed,matched_feed,gale_feed,
#ifdef COMPARE_WIDE
        four_feed,retained_feed,
#endif
    },
    {elm_refill,portable,base_refill,gold_feed,matched_feed,gale_feed,
#ifdef COMPARE_WIDE
        four_feed,retained_feed,
#endif
    }
};

extern Receipt oracle(Read,Edit,U);

// Check each intermediate state too, including writes erased on visit two.
static void check_visits(const Task *t) {
    U initial[4096],cells[4096],saved[4096];
    size_t bytes=t->trail.len*sizeof(U);
    memcpy(initial,t->trail.ptr,bytes);
    memcpy(cells,initial,bytes);
    memcpy(saved,initial,bytes);
    U used=0;
    for(U pass=0;pass<2;pass++) {
        Read input=t->chunk[pass];
        Receipt expected=oracle(input,(Edit){cells,t->trail.len},used);
        assert(expected.packet==t->expected[pass] && expected.price==t->fare[pass]);
        LaserSliceU32 r={input.ptr,input.len};
        LaserMutSliceU32 b={t->trail.ptr,t->trail.len};
        for(U arm=0;arm<COUNT;arm++) {
            W out=~expected.packet;
            memcpy(b.ptr,initial,bytes);
            assert(!calls[pass][arm](input,t->trail,used,&out));
            assert(out==expected.packet && !memcmp(b.ptr,cells,bytes));
            W value=((W)expected.price<<32)|(U)expected.packet;
            out=~value;
            memcpy(b.ptr,initial,bytes);
            assert(!impl[arm](r,b,used,pass,&out));
            assert(out==value && !memcmp(b.ptr,cells,bytes));
        }
        used=(U)expected.packet;
        if(!pass) memcpy(initial,cells,bytes);
    }
    memcpy(t->trail.ptr,saved,bytes);
}

__attribute__((noinline))
static W isolated(U arm,const Task *t,U reps) {
    Feed *a=calls[0][arm],*b=calls[1][arm];
    U status=0;
    W x=0,y=0,sx=0,sy=0;
    W begin=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for(U i=0;i<reps;i++) {
        status|=a(t->chunk[0],t->trail,0,&x);
        status|=b(t->chunk[1],t->trail,(U)x,&y);
        sx+=x; sy+=y;
    }
    W ns=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-begin;
    assert(!status && sx==reps*t->expected[0] && sy==reps*t->expected[1]);
    return ns;
}

void writers(void) { trials(isolated); }
#endif

// @ref LLP 0049.017.011#forwarding-facts-through-edits
#ifdef CHECK_SPLITS
// Exercise the actual second call with the cells left by the first.
// Includes empty chunks, even splits, tight space and repeated zeroes.
void splits(void) {
    static const U states[][2]={{8,0},{10,2},{6,2},{5,5}};
    U cases=0;
    for(U code=0;code<6561;code++) {
        U input[8],digits=code;
        for(U i=0;i<8;i++,digits/=3) input[i]=digits%3;
        for(U split=0;split<=8;split++) for(U k=0;k<4;k++) {
            U cap=states[k][0],used=states[k][1];
            U cells[12],buffer[COUNT][12],raw[COUNT][12];
            for(U i=0;i<12;i++) cells[i]=i>0 && i<=used ? i%3 : 0xabcdef00+i;
            for(U j=0;j<COUNT;j++) memcpy(buffer[j],cells,sizeof cells);
            memcpy(raw,buffer,sizeof raw);
            // Submit the second chunk at the specified split even if
            // the first visit stopped early for lack of space.
            for(U second=0;second<2;second++) {
                Read r={input+(second?split:0),second?8-split:split};
                Receipt expected=oracle(r,(Edit){cells+1,cap},used);
                W result=((W)expected.price<<32)|(U)expected.packet;
                for(U j=0;j<COUNT;j++) {
                    W packet=~expected.packet;
                    Edit storage={raw[j]+1,cap};
                    assert(!calls[second][j](r,storage,used,&packet));
                    assert(packet==expected.packet && !memcmp(raw[j],cells,sizeof cells));
                    LaserSliceU32 src={r.ptr,r.len};
                    LaserMutSliceU32 dst={buffer[j]+1,cap};
                    W out=~result;
                    assert(!impl[j](src,dst,used,second,&out));
                    assert(out==result && !memcmp(buffer[j],cells,sizeof cells));
                }
                used=(U)expected.packet;
            }
            cases++;
        }
    }
    assert(cases==236196);
    printf("%u two-visit split cases per arm in each mode, %u arms\n",cases,COUNT);
}
#endif
