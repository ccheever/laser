// @ref LLP 0049.015#decision-before-measurement — compare public results.
// The physical representation behind read belongs to each author.
#define _DARWIN_C_SOURCE
#include "fern/native/pyramid.h"
#include <assert.h>
#include <stddef.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

typedef uint32_t U;
typedef uint64_t Wide;
typedef LaserSliceU32 Read;
typedef LaserMutSliceU32 Write;
typedef U Build(U, U, Read, Write, U *);
typedef U Get(U, U, Read, U, U, U, Wide *);
extern Build natural_make, tuned_make;
extern Get natural_read, tuned_read;
typedef void Half(const uint8_t *, ptrdiff_t, uint8_t *, int);
extern Half ScaleARGBRowDown2Box_NEON, ScaleARGBRowDown2Box_C;

U expert_make(U w, U h, Read src, Write dst, U *ok) {
    Wide n = (Wide)w*h;
    *ok = w && h && !((w|h)&15) && n==src.len && n/256*85==dst.len;
    if (!*ok) return 0;
    const U *in = src.ptr;
    U *out = dst.ptr;
    for (U level=1; level<=4; ++level) {
        U cols=w/2, bulk=cols&~3u;
        const U *first=out;
        for (U y=0; y<h; y+=2) {
            const U *p=in+(size_t)y*w;
            if (bulk) ScaleARGBRowDown2Box_NEON((const uint8_t *)p,4*(ptrdiff_t)w,
                                                 (uint8_t *)out,(int)bulk);
            if (cols>bulk) ScaleARGBRowDown2Box_C((const uint8_t *)(p+2*bulk),4*(ptrdiff_t)w,
                                                  (uint8_t *)(out+bulk),(int)(cols-bulk));
            out+=cols;
        }
        in=first;
        w/=2;
        h/=2;
    }
    return 0;
}

typedef struct { const char *name; Build *make; Get *get; } Arm;
static const Arm arms[] = {
    {"fern",fern_make,fern_read}, {"natural",natural_make,natural_read},
    {"tuned",tuned_make,tuned_read}, {"expert",expert_make,tuned_read},
    {"repeat",fern_make,fern_read}
};

enum { N=1920*1088, M=N/256*85, CALLS=64, COUNT=sizeof arms/sizeof *arms };
static _Alignas(64) U input[N+16],saved[N+16],output[M+16],prior[M+16],reference[M];
static U state=17;
static U random_word(void) {
    state=1664525*state+1013904223;
    return state^(state>>16);
}

typedef struct { U l,x,y; } Point;
static Point points[CALLS];
static Wide expected[CALLS];

static U average(const U *src, U w) {
    U pixel=0;
    for (U bit=0; bit<32; bit+=8) {
        U sum=0;
        for (U y=0; y<2; ++y)
            for (U x=0; x<2; ++x) sum+=(src[y*w+x]>>bit)&255;
        pixel|=((sum+2)/4)<<bit;
    }
    return pixel;
}
static void oracle(U w, U h, const U *src) {
    U *dst=reference;
    for (U l=1; l<=4; ++l) {
        U *first=dst;
        for (U y=0; y<h; y+=2)
            for (U x=0; x<w; x+=2) *dst++=average(src+y*w+x,w);
        src=first;
        w/=2;
        h/=2;
    }
}
static U at(U w,U h,Point p) {
    U i=0;
    for (U l=1; l<p.l; ++l) i+=(w>>l)*(h>>l);
    return reference[i+(w>>p.l)*p.y+p.x];
}
static Wide get(const Arm *a,U w,U h,Read r,Point p) {
    Wide value=1ULL<<50;
    assert(!a->get(w,h,r,p.l,p.x,p.y,&value));
    return value;
}

static Wide reads;
static void frame(U w,U h,U offset,U mode) {
    U n=w*h, len=n/256*85;
    Read r={input+offset,n}, table={output+offset,len};
    Write out={output+offset,len};
    for (U i=0; i<n+16; ++i)
        input[i]=mode==1?UINT32_MAX:mode==2?0:mode==3?i%2:random_word();
    memcpy(saved,input,4*(n+16));
    oracle(w,h,r.ptr);
    for (U k=0; k<COUNT-1; ++k) {
        const Arm *a=arms+k;
        for (U p=0; p<2; ++p) {
            U ok=99;
            U fill=p?0xcccccccc:0x33333333;
            for (U i=0; i<len+16; ++i) output[i]=fill;
            assert(!a->make(w,h,r,out,&ok) && ok==1);
            for (U i=0; i<offset; ++i) assert(output[i]==fill);
            for (U i=offset+len; i<len+16; ++i) assert(output[i]==fill);
            assert(!memcmp(input,saved,4*(n+16)));
            if (p) assert(!memcmp(prior+offset,table.ptr,4*len));
            memcpy(prior,output,4*(len+16));
            memset(input,0x75,4*(n+16));
            // Observe every output, including saturated words. No retained source.
            for (U l=1; l<=4; ++l) {
                for (U y=0; y<h>>l; ++y) for (U x=0; x<w>>l; ++x) {
                    Point point={l,x,y};
                    assert(get(a,w,h,table,point)==at(w,h,point));
                    ++reads;
                }
                assert(get(a,w,h,table,(Point){l,w>>l,0})==UINT64_MAX);
                assert(get(a,w,h,table,(Point){l,0,h>>l})==UINT64_MAX);
            }
            assert(get(a,w,h,table,(Point){0,0,0})==UINT64_MAX);
            assert(get(a,w,h,table,(Point){5,0,0})==UINT64_MAX);
            assert(get(a,w,h,table,(Point){UINT32_MAX,0,0})==UINT64_MAX);
            assert(get(a,w,h,table,(Point){1,UINT32_MAX,0})==UINT64_MAX);
            assert(get(a,w,h,table,(Point){4,0,UINT32_MAX})==UINT64_MAX);
            assert(!memcmp(prior,output,4*(len+16)));
            memcpy(input,saved,4*(n+16));
        }
    }
}
static void invalid(void) {
    // The sixth case wraps the input product to a small, plausible length.
    U shapes[][4]={{0,16,0,0},{16,0,0,0},{17,16,272,85},{16,17,272,85},
        {65536,65536,0,0},{0x10000010,16,256,85},{0xfffffff0,0xfffffff0,256,85},
        {16,16,255,85},{16,16,257,85},{16,16,256,84},{16,16,256,86}};
    memset(output,0xa3,400);
    memcpy(prior,output,400);
    for (U k=0; k<COUNT-1; ++k) for (U j=0; j<sizeof shapes/sizeof *shapes; ++j) {
        U *s=shapes[j], ok=9;
        assert(!arms[k].make(s[0],s[1],(Read){input,s[2]},(Write){output,s[3]},&ok) && !ok);
        if (j!=7 && j!=8)
            assert(get(arms+k,s[0],s[1],(Read){output,s[3]},(Point){1,0,0})==UINT64_MAX);
        assert(!memcmp(prior,output,400));
    }
}

static void check(void) {
    invalid();
    U count=0;
    for (U j=1; j<=16; ++j) for (U k=1; k<=8; ++k) {
        frame(16*j,16*k,(j+k)%4,j%4);
        ++count;
    }
    for (U i=0; i<4; ++i) {
        frame(48,32,i,0);
        frame(640,384,i,0);
        frame(1920,1088,i,0);
        count+=3;
    }
    printf("%u frames, four implementations, two fills, %llu pixel comparisons\n",
        count,(unsigned long long)reads);
}

static Wide prepare(U w,U h,U shift) {
    for (U i=0; i<w*h; ++i) input[i+shift]=random_word();
    oracle(w,h,input+shift);
    Wide answer=0;
    for (U i=0; i<CALLS; ++i) {
        U l=i%4+1;
        points[i]=(Point){l,random_word()%(w>>l),random_word()%(h>>l)};
        answer+=(expected[i]=at(w,h,points[i]));
    }
    return answer;
}

__attribute__((noinline))
static double timed(const Arm *a,U w,U h,U shift,U reps,U count,Wide expect) {
    U n=w*h, len=n/256*85, ok=7, failed=0;
    Read r={input+shift,n}, table={output+shift,len};
    Write out={output+shift,len};
    assert(!a->make(w,h,r,out,&ok) && ok==1);
    for (U j=0; j<CALLS; ++j) assert(get(a,w,h,table,points[j])==expected[j]);
    // Both submissions chose contiguous, row-major levels.
    assert(!memcmp(reference,table.ptr,4*len));
    Wide sum=0, start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
    for (U i=0; i<reps; ++i) {
        failed |= a->make(w,h,r,out,&ok);
        failed |= ok^1;
        for (U j=0; j<count; ++j) {
            Point p=points[j];
            Wide value;
            failed |= a->get(w,h,table,p.l,p.x,p.y,&value);
            sum+=value;
        }
    }
    Wide elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
    assert(!failed && sum==(count?reps*expect:0) && !memcmp(reference,table.ptr,4*len));
    return (double)elapsed/reps;
}

int main(int argc,char **argv) {
    if (argc==1) {check();return 0;}
    assert(argc==2);
    U trial=(U)atoi(argv[1]), shift=trial%4;
    const U widths[]={48,640,1920}, heights[]={32,384,1088};
    state=23+trial;
    for (U q=0; q<6; ++q) {
        U t=(q+trial)%6, w=widths[t%3], h=heights[t%3], count=t<3?CALLS:0;
        U reps=2097152/(w*h);
        if (reps<3) reps=3;
        Wide answer=prepare(w,h,shift);
        for (U pass=0; pass<2; ++pass) {
            for (U pos=0; pos<COUNT; ++pos) {
                U index=(trial/4+(pass?COUNT-1-pos:pos))%COUNT;
                double ns=timed(arms+index,w,h,shift,reps,count,answer);
                printf("%u,%u,%u,%u,%s,%.6f\n",w,h,count,pass,arms[index].name,ns);
            }
        }
    }
    return 0;
}
