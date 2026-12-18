// @ref LLP 0049.016#decision-before-measurement — the public stream.
#define _DARWIN_C_SOURCE
#include "api.h"
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

enum { PUSH, STREAM, FULL, CLEAR, KINDS };
static const char *const kinds[]={"push","stream","full","clear"};
static const U capacity[]={512,4096,65536}, length[]={96,480,16384};
static const U period[]={16,128,4}; // capacity / gcd(capacity, length)
static _Alignas(64) U audio[SPACE], saved[SPACE], memory[SPACE];
static U limits[128], queries[128][8], end_state[MAX_CAP], rng;
static U word(void) {
    rng=1664525u*rng+1013904223u;
    return rng^(rng>>16);
}

typedef struct {
    U c,n,steps,start,offset;
    Wide first,repeat;
    U destination;
} Job;

static Wide simulate(Job j) {
    U p=j.start;
    Wide sum=0;
    for (U i=0;i<j.steps;++i) {
        for (U k=0;k<j.n;++k) {
            int64_t x=audio[j.offset+i*j.n+k];
            if (x>INT32_MAX) x-=INT64_C(4294967296);
            int64_t l=limits[i];
            end_state[p]=(U)(x>l ? l : x< -l ? -l : x);
            if (++p==j.c) p=0;
        }
        for (U q=0;q<8;++q) sum+=end_state[(p+j.c-1-queries[i][q])%j.c];
    }
    assert(p==j.start);
    return sum;
}

static Job prepare(U shape,U trial) {
    Job j={capacity[shape],length[shape],period[shape],0,4*(trial%4),0,0,4*(trial%4)};
#ifdef CROSS
    j.offset=4*((trial/2)%4);
    j.destination=4*((trial/8)%4);
#endif
    j.start=trial%2 ? j.c-32 : 0;
    assert(j.n*j.steps<=MAX_CAP && j.n*j.steps%j.c==0);
    rng=125+trial*17+shape;
    for (U i=0;i<j.steps;++i) {
        limits[i]=i%7==0 ? MAX_LIMIT : word()%(MAX_LIMIT+1);
        for (U k=0;k<j.n;++k) {
            U x=word();
            audio[j.offset+i*j.n+k]=k%4 ? (x&0x1ffffff)-MAX_LIMIT : x;
        }
        queries[i][0]=0;
        queries[i][1]=j.c-1;
        queries[i][2]=j.n;
        for (U q=3;q<8;++q) queries[i][q]=word()%j.c;
    }
    memcpy(saved,audio,sizeof audio);
    memset(end_state,0,j.c*sizeof(U));
    j.first=simulate(j);
    j.repeat=simulate(j);
    return j;
}

static void verify(const Arm *a,Read h,U p,int clear) {
    assert(!memcmp(audio,saved,sizeof saved));
    for (U age=0;age<h.len;++age) {
        Wide got=UINT64_MAX;
        U v=clear ? 0 : end_state[(p+h.len-1-age)%h.len];
        assert(!a->peek(h,p,age,&got) && got==v);
    }
}

__attribute__((noinline))
static double measure(const Arm *a,Job j,U kind,Wide *duration,U reps,int warm) {
    Write writable={memory+j.destination,j.c};
    Read h={writable.ptr,j.c};
    U failure=0,out=UINT32_MAX,p=j.start;
    assert(!a->clear(writable,&out) && out==0);
    U calls=kind==CLEAR ? 1 : j.steps;
    Wide sum=0,got=0;
    Wide start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for (U r=0;r<reps;++r) {
        if (kind==FULL || kind==CLEAR) {
            failure|=a->clear(writable,&out);
            failure|=out;
            if (kind==CLEAR) continue;
        }
        for (U i=0;i<j.steps;++i) {
            Read src={audio+j.offset+i*j.n,j.n};
            failure|=a->push(src,writable,p,limits[i],&p);
            if (kind!=PUSH) for (U q=0;q<8;++q) {
                failure|=a->peek(h,p,queries[i][q],&got);
                sum+=got;
            }
        }
        failure|=p^j.start;
    }
    Wide elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
    Wide expect=kind==FULL ? reps*j.first : kind==STREAM ? j.first+(reps-1)*j.repeat : 0;
    assert(!failure && sum==expect && elapsed>0);
    if (!warm) verify(a,h,p,kind==CLEAR);
    *duration=elapsed;
    return (double)elapsed/((Wide)reps*calls);
}

int main(int argc,char **argv) {
    if (argc==1) { check(); return 0; }
    assert(argc==2);
    U trial=(U)atoi(argv[1]);
    for (U t=0;t<3*KINDS;++t) {
        U round=(t+trial)%(3*KINDS),kind=round%KINDS;
#ifdef CLEAR_POLICY
        if (kind!=FULL && kind!=CLEAR) continue;
#endif
        Job j=prepare(round/KINDS,trial);
        for (U pass=0;pass<2;++pass) for (U i=0;i<COUNT;++i) {
            U rotation=trial/4;
#ifdef CROSS
            rotation=trial;
#endif
            const Arm *a=arms+((rotation+(pass?COUNT-1-i:i))%COUNT);
            U reps=1+524288u/(kind==CLEAR ? j.c : j.n*j.steps);
            Wide elapsed=0;
#ifdef CROSS
            // The calibration pass is separate. Every measured arm,
            // link and pass now does identical work per phase and size.
            static const U fixed[KINDS][3]={
                {23552,512,512}, {10240,448,480},
                {10240,448,480}, {278528,40960,1408}
            };
            measure(a,j,kind,&elapsed,reps,1);
            reps=fixed[kind][round/KINDS];
            double ns=measure(a,j,kind,&elapsed,reps,0);
            printf("%u,%u,%s,%u,%u,%s,%.6f,%u,%u,%llu,%u\n",
                   j.c,j.n,kinds[kind],j.start,pass,a->name,ns,
                   j.offset,j.destination,(unsigned long long)elapsed,reps);
#else
            double ns=measure(a,j,kind,&elapsed,reps,0);
            printf("%u,%u,%s,%u,%u,%s,%.6f\n",
                    j.c,j.n,kinds[kind],j.start,pass,a->name,ns);
#endif
        }
    }
}
