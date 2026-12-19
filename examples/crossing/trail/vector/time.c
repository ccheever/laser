// @ref LLP 0049.017.011#replacing-the-reader
#define _DARWIN_C_SOURCE
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "trial.h"

// Use the generated declaration directly for every reader entry.
typedef uint32_t U;
typedef uint64_t W;
typedef LaserSliceU32 Read;
typedef U Fare(Read,U,U *);
extern Fare elm_fare,base_fare,gold_fare,gale_fare;
extern U dirty_fare(Read,U,U *,Fare *);
enum { MAX = 1048576 };

enum { COUNT=5 };
static Fare *const readers_by_id[COUNT]={elm_fare,base_fare,k_fare,gold_fare,gale_fare};
static _Alignas(64) U data[MAX+32], copy[MAX+32];

static U reference(Read src,U n) {
    if(src.len>MAX || n>src.len) return UINT32_MAX;
    W sum=0;
    for(U i=0;i<n;i++) sum+=1+(src.ptr[i]%256);
    assert(sum<=UINT32_MAX);
    return (U)sum;
}

static U trials;

static void check_one(U length,U n,U offset) {
    Read src={length?data+offset:NULL,length};
    U want=reference(src,n);
    for(U j=0;j<COUNT;j++) {
        struct { U before,value,after; } out={987,~want,654};
        assert(!dirty_fare(src,n,&out.value,readers_by_id[j]));
        assert(out.before==987 && out.after==654 && out.value==want);
        assert(!memcmp(copy,data,(length+31)*sizeof(U)));
    }
    ++trials;
}

static void prepare(U length,U seed) {
    for(U j=0;j<length+32;j++) data[j]=seed=1664525*seed+1013904223;
    memcpy(copy,data,(length+32)*sizeof(U));
}

static void boundaries(void) {
    prepare(MAX,47);
    for(U n=0;n<=96;n++) for(U shift=0;shift<16;shift++) {
        check_one(n,n,shift);
        check_one(n+16,n,shift);
        check_one(n,n+1,shift);
    }
    check_one(MAX+1,MAX,1);
    check_one(MAX,UINT32_MAX,3);
    check_one(MAX,MAX-1,9);
    check_one(MAX,MAX,11);
    memset(data,255,sizeof(data));
    memcpy(copy,data,sizeof(data));
    check_one(MAX,MAX,0);
    printf("%u reader visits per arm including all word offsets modulo 64 and maximum fare\n",trials);
}

__attribute__((noinline))
static W measure(Fare *fn,Read src,U n,U want,U reps) {
    W sum=0;
    U status=0,x=0;
    W start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for(U j=0;j<reps;j++) {
        status|=fn(src,n,&x);
        sum+=x;
    }
    W elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
    assert(!status && sum==(W)want*reps && x==want);
    return elapsed;
}

void readers(int time) {
    if(!time) { boundaries(); return; }
    const U sizes[]={0,1,4,15,16,17,31,32,33,257,4096};
    const U count=sizeof(sizes)/sizeof(sizes[0]);
    puts("round,size,reps,linked,previous,portable,gold,tuned");
    for(U turn=0;turn<30;turn++) for(U block=0;block<count;block++) {
        U i=(block+turn)%count,n=sizes[i],seed=2351+turn*79+i;
        U reps=524288/(n+16);
        prepare(n,seed);
        Read src={n?data+seed%16:NULL,n};
        U want=reference(src,n);
        W times[COUNT];
        for(U j=0;j<COUNT;j++) {
            U arm=(turn+i+(turn<15?j:COUNT-j))%COUNT;
            measure(readers_by_id[arm],src,n,want,4);
            times[arm]=measure(readers_by_id[arm],src,n,want,reps);
        }
        printf("%u,%u,%u",turn,n,reps);
        for(U j=0;j<COUNT;j++) printf(",%llu",(unsigned long long)times[j]);
        putchar('\n');
    }
}
