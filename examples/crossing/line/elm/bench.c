// Driver only. Timing a call includes the actual C ABI and result handling.
#include "elm.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
typedef uint32_t U;
typedef uint64_t W;
typedef LaserSliceU32 Read;
typedef LaserMutSliceU32 Edit;
enum { CASES=32, MAX=4096 };
typedef struct {
    U in[MAX+8], buf[MAX+8];
    U cut,n,off,limit1,limit2,x[8];
} Case;
static Case corpus[CASES];
static U seed=3;
static U draw(void) {
    seed ^= seed<<13;
    seed ^= seed>>17;
    seed ^= seed<<5;
    return seed;
}
static void prepare(U n, U kind) {
    for (U i=0;i<CASES;i++) {
        Case *c=&corpus[i];
        c->n=n;
        c->cut=n/3+(i%3)-1;
        c->off=i&7;
        U sum=0, ends[MAX+1]={0};
        U stop=kind==0?n:kind==1?n-1-draw()%(1+n/16):c->cut+draw()%4;
        for (U j=0;j<n;j++) {
            U w=(draw()%5 ? 1+draw()%17 : 0);
            if(j==stop) w=1+draw()%17;
            c->in[c->off+j]=w;
            ends[j+1]=sum+=w;
        }
        c->limit1=ends[c->cut]+(i&1);
        c->limit2=ends[stop]+(kind==0 ? draw()%20:0);
        for(U k=0;k<8;k++) {
            U hi=k?stop:c->cut;
            U tie=ends[draw()%(hi+1)];
            U candidates[]={tie,draw()%(ends[hi]+1),tie+1,ends[hi],0,UINT32_MAX};
            U r=draw()%16;
            c->x[k]=candidates[r<12 ? r%3 : r==12?0:r-10];
        }
        W result;
        Edit dst={c->buf+c->off,n};
        assert(elm_fit((Read){c->in+c->off,c->cut},dst,0,c->limit1,&result)==0);
        assert(result==(((W)c->cut<<32)|ends[c->cut]));
        assert(elm_fit((Read){c->in+c->off+c->cut,n-c->cut},dst,c->cut,c->limit2,&result)==0);
        assert(result==(((W)stop<<32)|ends[stop]));
    }
}
static W run(U count,U mode) {
    W sum=0;
    for (U i=0;i<count;i++) {
        Case *c=&corpus[i&(CASES-1)];
        const U *src=c->in+c->off;
        Edit dst={c->buf+c->off,c->n};
        Read line={dst.ptr,dst.len};
        U used=c->cut, h;
        W r;
        if(mode!=2) {
            sum+=elm_fit((Read){src,c->cut},dst,0,c->limit1,&r);
            sum+=r;
            used=(U)(r>>32);
            if(mode==0) {
                sum+=elm_hit(line,used,c->x[0],&h);
                sum+=h;
            }
        }
        sum+=elm_fit((Read){src+c->cut,c->n-c->cut},dst,used,c->limit2,&r);
        sum+=r;
        if(mode==0) {
            used=(U)(r>>32);
            for (U j=1;j<8;j++) {
                sum+=elm_hit(line,used,c->x[j],&h);
                sum+=h;
            }
        }
    }
    return sum;
}
static W now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
int main(int argc,char **argv) {
    U rounds=argc>1?atoi(argv[1]):5;
    U factor=argc>2?atoi(argv[2]):1;
    U sizes[]={17,257,4096};
    for(U i=0;i<3;i++) for(U kind=0;kind<3;kind++) {
        U size=sizes[i];
        prepare(size,kind);
        for(U mode=0;mode<3;mode++) {
            U count=factor*(i==0?16384:i==1?8192:1024);
            run(128,mode);
            for(U t=0;t<rounds;t++) {
                W start=now();
                W check=run(count,mode);
                W elapsed=now()-start;
                printf("%u,%u,%u,%u,%u,%llu,%llu\n",size,kind,mode,t,count,elapsed,check);
            }
        }
    }
}
