// @ref LLP 0049.016.009#decision-test — include the checked public entry.
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { const uint32_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
typedef Pair (*Entry)(Slice, Slice);
typedef struct { const char *name; Entry call; int weighted; } Arm;

#define EACH(X) \
    X(ochre_value_plain,0) X(ochre_value_score,1) \
    X(basic_value_plain,0) X(basic_value_score,1) \
    X(fixed_value_plain,0) X(fixed_value_score,1) \
    X(fused_value_score,1) X(short_value_score,1) \
    X(sable_plain,0) X(sable_score,1) X(sable_tuned,1) \
    X(m1_plain,0) X(m1_score,1) X(m1_tuned,1) \
    X(coral_plain,0) X(coral_score,1) X(coral_tuned,1)
#define DECL(F,W) extern Pair F(Slice,Slice);
#define ARM(F,W) {#F,F,W},
EACH(DECL)
static const Arm entries[] = {EACH(ARM) {"repeat",ochre_value_score,1}};
enum { N=sizeof entries/sizeof entries[0], CAP=3*32768+128 };
static _Alignas(64) uint32_t a[CAP], b[CAP], saved_a[CAP], saved_b[CAP];
static int cases;

static void fill(uint64_t seed) {
    for (int i=0; i<CAP; i++) {
        seed = seed*6364136223846793005ULL+1;
        a[i] = seed>>32;
        seed = seed*6364136223846793005ULL+1;
        b[i] = seed>>32;
    }
}

static void save(void) {
    memcpy(saved_a,a,sizeof a);
    memcpy(saved_b,b,sizeof b);
}
static void unchanged(void) {
    assert(!memcmp(saved_a,a,sizeof a));
    assert(!memcmp(saved_b,b,sizeof b));
}

// Accumulate exactly before projecting to 64 bits. No call to plain.
static void check(Slice x, Slice y, uint64_t want[2]) {
    int invalid = x.len!=y.len || x.len%3;
    __uint128_t total=0, score=0;
    if (!invalid) {
        for (uint32_t i=0; i<x.len; i++) {
            __uint128_t term = (__uint128_t)x.ptr[i]*y.ptr[i];
            total += term;
            score += i<3 ? 4*term : term;
        }
    }
    want[0]=total;
    want[1]=score;
    for (int i=0;i<N;i++) {
        Arm arm=entries[i];
        Pair p=arm.call(x,y);
        if (p.status!=(invalid ? 4u:0u) || p.value!=want[arm.weighted]) {
            fprintf(stderr,"%s failed case %d lengths %u/%u got %" PRIu64 " / %" PRIu64 "\n",
                    arm.name,cases,x.len,y.len,p.status,p.value);
            abort();
        }
    }
    cases++;
}

static void edges(void) {
    uint64_t want[2];
    check((Slice){NULL,0},(Slice){NULL,0},want);
    check((Slice){NULL,0},(Slice){b,3},want);
    check((Slice){a,3},(Slice){NULL,0},want);
    for (int batch=0; batch<2; batch++) {
        if (batch==0) fill(17);
        else { memset(a,255,sizeof a); memset(b,255,sizeof b); }
        save();
        for (unsigned n=0;n<=1050;n++) {
            check((Slice){a,n},(Slice){b,n},want);
            check((Slice){a+1,n},(Slice){b+3,n},want);
            check((Slice){a,n},(Slice){a,n},want);
            check((Slice){a+1,n},(Slice){a,n},want);
            check((Slice){a,n},(Slice){b,n+3},want);
            check((Slice){a,n+3},(Slice){b,n},want);
        }
        for (unsigned n=32768*3-15;n<=32768*3+15;n++)
            check((Slice){a+3,n},(Slice){b+6,n},want);
        unchanged();
    }
    printf("%d cases\n",cases);
}

__attribute__((noinline))
static double time_arm(Entry call, Slice x, Slice y, uint64_t want, unsigned reps) {
    uint64_t bad=0,total=0;
    uint64_t start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for (unsigned i=0;i<reps;i++) {
        Pair p=call(x,y);
        bad |= p.status;
        total += p.value;
    }
    uint64_t elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
    assert(!bad && total==want*reps);
    return (double)elapsed/reps;
}

int main(int argc, char **argv) {
    if (argc==1) { edges(); return 0; }
    unsigned trial=(unsigned)atoi(argv[1]);
    fill(trial+901);
    save();
    unsigned sizes[]={1,2,3,5,6,11,16,17,18,341,4096,32768};
    enum { S=sizeof sizes/sizeof sizes[0] };
    for (unsigned j=0;j<S;j++) {
        unsigned n=sizes[(trial+j)%S];
        uint64_t want[2];
        Slice x={a+trial%2,3*n}, y={b+((trial/2)%2),3*n};
        check(x,y,want);
        for (unsigned k=0;k<N;k++) {
            unsigned i=(trial/2+k)%N;
            Arm arm=entries[(trial%2)?N-1-i:i];
            time_arm(arm.call,x,y,want[arm.weighted],32);
            double ns=time_arm(arm.call,x,y,want[arm.weighted],4194304/(12*n));
            printf("%u,%s,%.6f\n",n,arm.name,ns);
            unchanged();
        }
    }
    return 0;
}
