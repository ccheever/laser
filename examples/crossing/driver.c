// Test the same ordinary function and register requests without modifying callers.
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>

typedef uint32_t N;
typedef uint64_t W;

#ifdef BRAID
extern W braid(W *, N);
int main(void) {
    W x[260], y[260];
    N n, count = 0;
    while (fread(&n, 4, 1, stdin) == 1) {
        W answer;
        memset(x, 0xab, sizeof x);
        memcpy(y, x, sizeof x);
        if (n > 257 || fread(&answer, 8, 1, stdin) != 1 ||
            fread(x + 1, 8, n, stdin) != n || fread(y + 1, 8, n, stdin) != n) abort();
        if (braid(x + 1, n) != answer || memcmp(x, y, sizeof x)) {
            fprintf(stderr, "bad braid %u\n", count);
            return 1;
        }
        count++;
    }
    return count != 3288;
}
#else
#include "k.h"
typedef W Solver(const N *,N,const N *,N,const W *,N,const W *,N,W *,N,W *,N,W);
enum { SIZE = 4100, ARMS = 5 };
extern Solver rust_solve, expert_solve;
#ifdef JOINED
// @ref LLP 0049.001#revision — every arm gets the same contiguous outputs.
static W solve(const N *g, N gn, const N *e, N en, const W *d, N dn, const W *u, N un,
               W *x, N xn, W *y, N yn, W limit) {
    W answer;
    (void)y;
    if (laser_joined((LaserSliceU32){g,gn}, (LaserSliceU32){e,en},
                     (LaserSliceU64){d,dn}, (LaserSliceU64){u,un},
                     (LaserMutSliceU64){x,xn+yn}, xn, limit, &answer)
        != LASER_OK) abort();
    return answer;
}
enum { CAPACITY = 2*SIZE };
#else
extern Solver solve;
enum { CAPACITY = SIZE };
#endif

static W ordinary(const N *g, N gn, const N *e, N en, const W *d, N dn, const W *u, N un,
                  W *x, N xn, W *y, N yn, W limit) {
    W answer;
    if (laser_solve((LaserSliceU32){g,gn}, (LaserSliceU32){e,en},
                    (LaserSliceU64){d,dn}, (LaserSliceU64){u,un},
                    (LaserMutSliceU64){x,xn}, (LaserMutSliceU64){y,yn}, limit, &answer)
        != LASER_OK) abort();
    return answer;
}

typedef union { W w[CAPACITY+2]; N n[2*CAPACITY+4]; } Column;
typedef struct {
    N len[6], app;
    W limit, answer;
    Column before[6], after[6];
} Trial;
static Trial *batch;
static Solver *const arm[ARMS] = {ordinary, rust_solve, expert_solve, ordinary, solve};


static W *second(const Trial *t, Column *c) {
#ifdef JOINED
    return c[4].w+1+t->len[4];
#else
    (void)t;
    return c[5].w+1;
#endif
}

static W call(const Trial *t, int p, Column *c) {
    const N *n = t->len;
    return arm[p](c[0].n+2,n[0],c[1].n+2,n[1],c[2].w+1,n[2],c[3].w+1,n[3],
                  c[4].w+1,n[4],second(t,c),n[5],t->limit);
}

static void read_exact(void *p, size_t n) {
    if (fread(p, 1, n, stdin) != n) abort();
}

static void load(void) {
    unsigned selected = 0;
    Column scratch[6];
    Trial trial;
    for (int i=0;i<765;i++) {
        Trial *t = &trial;
        read_exact(&t->app, 4);
        read_exact(&t->limit, 8);
        read_exact(&t->answer, 8);
        for (int j=0;j<6;j++) {
            read_exact(&t->len[j],4);
            if (t->len[j]>SIZE) abort();
            size_t bytes = t->len[j]*(j<2 ? 4 : 8);
            memset(&t->before[j],0xa0+j,sizeof(Column));
            t->after[j] = t->before[j];
            read_exact(t->before[j].w+1,bytes);
            read_exact(t->after[j].w+1,bytes);
        }
#ifdef JOINED
        // Preserve the whole of column 5 as an additional untouched guard.
        memcpy(second(t,t->before), t->before[5].w+1, 8*t->len[5]);
        memcpy(second(t,t->after), t->after[5].w+1, 8*t->len[5]);
        t->after[5]=t->before[5];
#endif
        for (int p=0;p<ARMS;p++) {
            memcpy(scratch,t->before,sizeof scratch);
            W got = call(t,p,scratch);
            if (got!=t->answer || memcmp(scratch,t->after,sizeof scratch)) {
                fprintf(stderr,"case %d arm %d got %llu expected %llu\n",
                        i+1,p,(unsigned long long)got,(unsigned long long)t->answer);
                exit(1);
            }
        }
        if (t->app) {
            if (selected>=113 || t->app!=(selected<66 ? 1u : 2u)) abort();
            batch[selected++] = *t;
        }
    }
    if (selected!=113 || getchar()!=EOF) abort();
}

static W now(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC_RAW,&ts)) abort();
    return (W)ts.tv_sec*1000000000u+ts.tv_nsec;
}

// Every timed call starts at zero and retains the validation and public ABI.
// The caller compares all results on every arm before timing and again after.
static W measure(int start, int end, int p) {
    W sum = 0, want = 0;
    for (int i=start;i<end;i++) want+=batch[i].answer;
    W begin = now();
    for (int rep=0;rep<12;rep++) {
        for (int i=start;i<end;i++) {
            Trial *t=&batch[i];
            memset(t->before[4].w+1,0,8*t->len[4]);
            memset(second(t,t->before),0,8*t->len[5]);
            sum+=call(t,p,t->before);
        }
    }
    W elapsed = now()-begin;
    if (sum!=12*want) abort();
    for (int i=start;i<end;i++)
        if (memcmp(batch[i].before,batch[i].after,sizeof batch[i].after)) abort();
    return elapsed;
}

int main(int argc,char **argv) {
    batch=calloc(113,sizeof *batch);
    if (!batch) abort();
    load();
    if (argc==1) {
        free(batch);
        return 0;
    }
    int seed=atoi(argv[1]);
    for (int app=0;app<2;app++) {
        W times[ARMS]={0};
        for (int r=0;r<=ARMS;r++) {
            for (int j=0;j<ARMS;j++) {
                int p=(seed+r+(seed%2 ? ARMS-1-j : j))%ARMS;
                W elapsed=measure(app?66:0,app?113:66,p);
                if (r) times[p]+=elapsed;
            }
        }
        printf("%s",app?"Dashboard":"Mini");
        for (int p=0;p<ARMS;p++) printf(",%llu",(unsigned long long)times[p]);
        puts("");
    }
    free(batch);
    return 0;
}
#endif
