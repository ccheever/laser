// @ref LLP 0046.044#a-bounded-hardware-trial
// This file is a template for a single private test process on Darwin Arm64.
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint64_t bounds[64][2], reg[48][2], remaining;
} Frame;
_Static_assert(offsetof(Frame,reg)==1024 && offsetof(Frame,remaining)==1792, "frame");
_Static_assert(NARGS<=64, "argument slots");
_Static_assert(sizeof(void*)==8 && sizeof(unsigned)==4, "arm64");
static Frame frame;
static uint64_t arg[64], line, ordinal, total, peak, charged;
static unsigned char *storage[64];
extern uint64_t laser_trial(Frame *,uint64_t,uint64_t *);
extern const unsigned trial_begin[],trial_end[];

static void fail(const char *why) {
    if (ordinal) fprintf(stderr,"call %llu, ",(unsigned long long)ordinal);
    fprintf(stderr,"hardware case %llu: %s\n",(unsigned long long)line,why);
    exit(1);
}
static void take(void *dst,size_t n) {
    if (fread(dst,1,n,stdin)!=n) fail("incomplete input");
}
static uint64_t number(void) {
    uint64_t n;
    take(&n,8);
    return n;
}
static void equal(const void *actual,size_t n,const char *where) {
    const unsigned char *p=actual;
    unsigned char block[4096];
    for (size_t i=0;i<n;) {
        size_t k=n-i<sizeof block ? n-i : sizeof block;
        take(block,k);
        if (memcmp(block,p+i,k)) {
            for (size_t j=0;j<k;++j) if(block[j]!=p[i+j]) {
                fprintf(stderr,"different byte %zu in %s\n",i+j,where);
                break;
            }
            fail("different hardware result");
        }
        i+=k;
    }
}
static void scalar(int i,size_t width) {
    arg[i]=number();
    if (width==4 && arg[i]>UINT32_MAX) fail("invalid scalar");
}
static void view(int i,size_t width) {
    uint64_t n=arg[i]=number();
    if (n%width || n/width>UINT32_MAX) fail("invalid view length");
    storage[i]=malloc(n+32);
    if (!storage[i]) fail("allocation");
    memset(storage[i],0x76,16);
    memset(storage[i]+16+n,0x76,16);
    unsigned char *p=storage[i]+16;
    take(p,n);
    frame.bounds[i][0]=(uintptr_t)p;
    frame.bounds[i][1]=(uintptr_t)(p+n);
}
static uint64_t lesser(uint64_t a,uint64_t b) { return a<b ? a : b; }
static uint64_t poison(uint64_t x) { return UINT64_C(0xa55a5aa500000000)|x; }
static uint64_t at(int i,uint64_t j,uint64_t width) {
    if (j>arg[i]/width) fail("invalid entry cursor");
    return frame.bounds[i][0]+j*width;
}
static uint64_t groups(uint64_t a,uint64_t b,uint64_t d) {
    if (a>b || (b-a)%d) fail("invalid groups");
    return (b-a)/d;
}

#ifdef DIRECT
static void linked_site(void);
#endif
static void linked(void) {
#ifdef DIRECT
    linked_site();
#endif
    if ((uintptr_t)trial_begin!=(uintptr_t)&laser_trial ||
        (uintptr_t)trial_end-(uintptr_t)trial_begin!=sizeof required) fail("linked extent");
    for (size_t i=0;i<sizeof required/4;++i) {
        if (trial_begin[i]!=required[i]) {
            fprintf(stderr,"linked word %zu: got %08x expected %08x\n",i,trial_begin[i],required[i]);
            fail("linked listing");
        }
    }
}
/* ENTRY */
static void bind_frame(void) {
    /* BIND */
}
/* REGISTERS */
#ifdef CALLER
extern uint64_t laser_probe(Frame *,uint64_t,uint64_t *);
#define TEST_BODY laser_probe
#else
#define TEST_BODY laser_trial
#endif
#ifdef DIRECT
static void invoke(uint64_t n,const uint64_t *v,const void *const *p) {
#else
static void invoke(uint64_t n) {
#endif
        if (!n || n>LIMIT) fail("invalid allowance");
        bind_frame();
#ifdef EXACT_BODY
        int key=entry();
        if (key>=0) {
            fprintf(stderr,"streaming budget %d, ",key);
            fail("entry refused");
        }
        // @ref LLP 0046.044.003#limit-revision — independent cross-check.
        if (demand<(__int128)n || demand>STATIC_LIMIT) fail("inconsistent static step bound");
        if (demand>STATIC_LIMIT-charged) fail("cumulative streaming budget");
        charged+=(uint64_t)demand;
        if (peak<charged) peak=charged;
        // The fixture contains the guarded trace. This separate run
        // neither collects one nor claims to have observed a path.
        for (size_t i=0;i<n;++i) (void)number();
#ifdef DIRECT
        /* SAVE */=physical(v,p,1);
#else
        if (TEST_BODY(&frame,0,NULL)) fail("exact trial status");
#endif
#else
        uint64_t *trace=calloc(n,sizeof *trace);
        if (!trace) fail("trace allocation");
        uint64_t status=TEST_BODY(&frame,n,trace);
        if (status==1) fail("hardware allowance exhausted");
        if (status) fail("hardware cursor or memory check");
        if (frame.remaining) fail("hardware returned early");
        for (size_t i=0;i<n;i++) {
            uint64_t want=number();
            if (trace[i]!=want) {
                fprintf(stderr,"step %zu got +%llu cursor %llu, expected +%llu cursor %llu\n",
                        i,(trace[i]&65535)*4ULL,trace[i]>>16,(want&65535)*4ULL,want>>16);
                fail("path or address");
            }
        }
        free(trace);
#endif
        /* OUTPUT */
        total+=n;
}
/* STANDALONE */
int main(void) {
    linked();
    uint64_t count=number();
    if (!count) fail("empty trial");
    for (line=1;line<=count;++line) {
        uint64_t n=number();
        charged=0;
        memset(&frame,0,sizeof frame);
        /* LOAD */
        invoke(n);
        for (int i=0;i<NARGS;i++) {
            if (storage[i]) {
                for (size_t j=0;j<16;j++)
                    if (storage[i][j]!=0x76 || storage[i][16+arg[i]+j]!=0x76) fail("view boundary");
                equal(storage[i]+16,arg[i],"view");
                free(storage[i]);
                storage[i]=NULL;
            }
        }
    }
    if (getchar()!=EOF || ferror(stdin)) fail("unexpected trailing bytes or read failure");
    printf("%llu %llu %llu\n",(unsigned long long)count,(unsigned long long)total,
           (unsigned long long)peak);
    return 0;
}
