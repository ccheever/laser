// @ref LLP 0049.014#decision-before-measurement — include construction,
// every status and 64 public query calls in the integrated measurement.
#include "controls.h"
enum { PIXELS = 1920*1080 };
static _Alignas(64) U src[PIXELS+8], prev[4*1920+8], dst[4*PIXELS+8], want[4*PIXELS+8];
static Box boxes[QUERIES];
static Wide totals[QUERIES];

// Rerun separately for component costs. Without PHASES these are
// constants and the original integrated workload stays intact.
#ifdef PHASES
static int phase;
#else
enum { phase = 0 };
#endif
static Wide now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }

static Wide prepare(U w, U h, U shift, U seed) {
    U n = w*(h?h:1);
    for (U i=0;i<n;i++) src[i+shift] = random_word(&seed);
    if (!h) {
        for (U i=0;i<4*w;i++) prev[i+shift] = random_word(&seed);
        prefix(w,src+shift,prev+shift,want);
        return 0;
    }
    oracle(w,h,src+shift,want);
    Wide sum64 = 0;
    for (U j=0;j<QUERIES;j++) {
        U x = random_word(&seed)%w, y = random_word(&seed)%h;
        boxes[j] = (Box){x,y,x+1+random_word(&seed)%(w-x),y+1+random_word(&seed)%(h-y),j%4};
        if (j < 4) boxes[j] = (Box){0,0,w,h,j};
        totals[j] = sum(src+shift,w,boxes[j]);
        sum64 += totals[j];
    }
    return sum64;
}

__attribute__((noinline))
static double run(const Arm *a, U w, U h, U shift, U reps, Wide answer) {
    U n = w*(h?h:1);
    Read in = {src+shift,n}, above = {prev+shift,4*w}, table = {dst+shift,4*n};
    Write out = {dst+shift,4*n};
    memset(out.ptr,0xa5,16*n);
    U good = 0;
    if (h) {
        assert(a->build(w,h,in,out,&good)==0 && good==1);
        for (U q=0;q<QUERIES;q++)
            assert(ask(a->query,w,h,table,boxes[q])==totals[q]);
    } else if (a->row) {
        assert(a->row(in,above,out,&good)==0 && good==1);
    } else {
        ComputeCumulativeSumRow_NEON((const uint8_t *)in.ptr,(int32_t *)out.ptr,
                                     (const int32_t *)above.ptr,w);
    }
    assert(!memcmp(out.ptr,want,16*n));
    Wide checksum = 0;
    U bad = 0;
    Wide start = now();
    if (h) {
        for (U i=0;i<reps;i++) {
            if (phase!=2) {
                bad |= a->build(w,h,in,out,&good);
                bad |= good^1;
            }
            if (phase==1) continue;
            for (U j=0;j<QUERIES;j++) {
                Box b = boxes[j];
                Wide value;
                bad |= a->query(w,h,table,b.x0,b.y0,b.x1,b.y1,b.c,&value);
                checksum += value;
            }
        }
    } else if (a->row) {
        for (U i=0;i<reps;i++) {
            bad |= a->row(in,above,out,&good);
            bad |= good^1;
        }
    } else {
        for (U i=0;i<reps;i++)
            ComputeCumulativeSumRow_NEON((const uint8_t *)in.ptr,(int32_t *)out.ptr,
                                         (const int32_t *)above.ptr,w);
    }
    Wide elapsed = now()-start;
    assert(!bad && checksum==(phase==1?0:reps*answer) && !memcmp(out.ptr,want,16*n));
    if (h) {
        for (U q=0;q<QUERIES;q++)
            assert(ask(a->query,w,h,table,boxes[q])==totals[q]);
        assert(!memcmp(out.ptr,want,16*n));
    }
    return (double)elapsed/reps;
}

int main(int argc,char **argv) {
#ifdef PHASES
    assert(argc==3);
    phase=atoi(argv[2]);
    assert(phase==1 || phase==2);
#else
    assert(argc==2);
#endif
    U trial = (U)atoi(argv[1]);
    const U widths[] = {17,256,1920}, heights[] = {19,128,1080};
    for (U k=0;k<6;k++) {
        U j=(k+trial)%6, w=widths[j%3], h=j<3 ? 0 : heights[j%3];
        if (phase==2 && !h) continue;
        // A full rotation at every input offset, mirrored on pass two.
        U count = h?6:8;
        if (trial>=4*count) continue;
        U shift=trial%4;
        Wide answer = prepare(w,h,shift,0x12345+trial);
        U reps = 4194304/(16*w*(h?h:1));
        if (reps<2) reps = 2;
        if (phase==1 && reps<8) reps = 8;
        if (phase==2) reps = 1024;
        for (U pass=0;pass<2;pass++) {
            for (U pos=0;pos<count;pos++) {
                U index = ((pass ? count-1-pos : pos)+trial/4)%count;
                double ns = run(&arms[index],w,h,shift,reps,answer);
                printf("%u,%u,%u,%s,%.6f\n",w,h,pass,arms[index].name,ns);
            }
        }
    }
}
