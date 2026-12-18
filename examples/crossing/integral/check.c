// @ref LLP 0049.014#decision-before-measurement — check storage and queries separately.
#define _DARWIN_C_SOURCE
#include "controls.h"
#include <sys/mman.h>

enum { CAP = 4*8192+32 };
static _Alignas(64) U src[CAP], prev[CAP], store[CAP], before[CAP], prior[CAP], want[CAP];
static U cases;
static U seed = 337;

static void init(U mode) {
    for (U i = 0; i < CAP; ++i) {
        src[i] = mode == 1 ? UINT32_MAX : mode == 2 ? 0 : random_word(&seed);
        prev[i] = mode == 1 ? UINT32_MAX-i : random_word(&seed);
    }
    memcpy(before,src,sizeof src);
    memcpy(prior,prev,sizeof prev);
}
static void unchanged(void) {
    assert(!memcmp(src,before,sizeof src) && !memcmp(prev,prior,sizeof prev));
}

static void row(const Arm *a, U n, U mode, U alias) {
    U shift = 1+n%4, ok = 2;
    Read r = {src+shift,n};
    Read p = {alias == 0 ? prev+1 : alias == 1 ? src+shift : src+2,4*n};
    Write d = {store+shift,4*n};
    memset(store,0xa5^mode,sizeof store);
    memcpy(want,store,sizeof store);
    prefix(n,r.ptr,p.ptr,want+shift);
    assert(!a->row(r,p,d,&ok) && ok==1);
    assert(!memcmp(store,want,sizeof store));
    unchanged();
    ++cases;
}

static void queries(const Arm *a, U w, U h, U shift) {
    Read table = {store+shift,4*w*h};
    for (U j = 0; j < QUERIES; ++j) {
        U x = random_word(&seed)%(w+1), y = random_word(&seed)%(h+1);
        Box b = {x,y,x+random_word(&seed)%(w-x+1),y+random_word(&seed)%(h-y+1),j%4};
        if (j<4) b = (Box){0,0,w,h,j};
        if (j>=4 && j<8) b = (Box){w-1,h-1,w,h,j-4};
        assert(ask(a->query,w,h,table,b) == sum(before+shift,w,b));
        ++cases;
    }
}

static void frame(const Arm *a,U w,U h,U mode) {
    U n = w*h, shift = 1+n%4, ok = 2;
    Read image = {src+shift,n};
    Write t = {store+shift,4*n};
    memset(store,0x78+mode,sizeof store);
    memcpy(want,store,sizeof store);
    oracle(w,h,image.ptr,want+shift);
    assert(!a->build(w,h,image,t,&ok) && ok==1);
    unchanged();
    assert(!memcmp(store,want,sizeof store));
    memset(src,0x57,sizeof src);
    queries(a,w,h,shift);
    assert(!memcmp(store,want,sizeof store));
    memcpy(src,before,sizeof src);
    ++cases;
}

static void shapes(const Arm *a) {
    U dims[][2] = {{0,0},{0,1},{1,0},{65536,65536},{0x80000001,2},
                   {UINT32_MAX,UINT32_MAX},{0x40000000,1},{1,0x40000001},{1,4},{2,2}};
    for (U i = 0; i < sizeof(dims)/sizeof(*dims); ++i) {
        U w = dims[i][0], h = dims[i][1];
        for (U k = 0; k < 6; ++k) {
            U n = k==0 ? 0 : k==1 ? 4 : k==2 || k==4 ? 2 : 1;
            U m = k==0 ? 0 : k==1 ? 15 : k==2 ? 16 : k==3 ? 5 : k==4 ? 8 : 4;
            U ok = 2;
            Read r = {src,n};
            Write t = {store+1,m};
            assert(!a->build(w,h,r,t,&ok) && !ok);
            assert(!memcmp(store,want,sizeof store));
            if ((Wide)w*h!=4 || m!=16)
                assert(ask(a->query,w,h,(Read){store+1,m},(Box){0})==UINT64_MAX);
            ++cases;
        }
    }
    for (U mask=1; mask<8; ++mask) {
        U ok = 2;
        Read r = {src,3+(mask&1)}, p = {prev,12+((mask>>1)&1)};
        Write t = {store+1,12+((mask>>2)&1)};
        assert(!a->row(r,p,t,&ok) && !ok);
        assert(!memcmp(store,want,sizeof store));
        ++cases;
    }
    Read t = {prev,24};
    Box bad[] = {{2,0,1,0,0},{0,2,1,1,1},{0,0,4,1,0},{0,0,3,3,0},{1,1,1,1,4},
                 {0,0,UINT32_MAX,1,0},{0,0,1,UINT32_MAX,0},{0,0,1,1,UINT32_MAX}};
    for (U i=0; i<sizeof(bad)/sizeof(*bad); ++i) {
        assert(ask(a->query,3,2,t,bad[i])==UINT64_MAX);
        ++cases;
    }
    unchanged();
}

static void corners(const Arm *a) {
    // All valid rectangles in an arbitrary, potentially nonmonotone table.
    Read t = {prev,4*3*2};
    for (U x=0;x<=3;x++) for (U y=0;y<=2;y++)
        for (U X=x;X<=3;X++) for (U Y=y;Y<=2;Y++) for (U c=0;c<4;c++) {
            U result = 0;
            for (U j=y;j<Y;j++) for (U i=x;i<X;i++) {
                U k = (3*j+i)*4+c;
                result += prev[k] - (i?prev[k-4]:0) - (j?prev[k-12]:0) + (i&&j?prev[k-16]:0);
            }
            assert(ask(a->query,3,2,t,(Box){x,y,X,Y,c})==result);
            ++cases;
        }
    unchanged();
}

// Back even UINT32_MAX words with valid, lazily zeroed storage.
static void oversize(void) {
    const size_t bytes = (1ULL<<32)*sizeof(U);
    U *in = mmap(NULL,bytes,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
    U *out = mmap(NULL,bytes,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
    assert(in!=MAP_FAILED && out!=MAP_FAILED);
    U widths[] = {0x40000000,0x40000001,UINT32_MAX};
    for (U i=0;i<CHECKED;i++) {
        for (U j=0;j<3;j++) {
            U n=widths[j], words=4*n, ok=2;
            U last = words ? words-1 : 1;
            out[0]=17;
            out[last]=19;
            assert(!arms[i].row((Read){in,n},(Read){in,words},(Write){out,words},&ok));
            assert(!ok && out[0]==17 && out[last]==19);
        }
    }
    assert(!munmap(in,bytes) && !munmap(out,bytes));
    puts("All arms rejected wrapped row lengths");
}

static void saturated(void);

int main(void) {
    for (U arm=0;arm<CHECKED;arm++) {
        const Arm *a = &arms[arm];
        seed = 337;
        cases = 0;
        for (U mode=0;mode<3;mode++) {
            init(mode);
            for (U n=0;n<=129;n++) for (U alias=0;alias<3;alias++) row(a,n,mode,alias);
            for (U n=255;n<258;n++) row(a,n,mode,0);
            row(a,1920,mode,2);
            row(a,8192,mode,0);
            for (U w=1;w<=20;w++) for (U h=1;h<=9;h++) frame(a,w,h,mode);
            frame(a,17,19,mode);
            frame(a,257,29,mode);
            frame(a,1,8192,mode);
            frame(a,8192,1,mode);
            shapes(a);
            corners(a);
        }
        printf("%s %u checks\n",a->name,cases);
    }
    oversize();
    saturated();
}

static void saturated(void) {
    // 16843009 * 255 = 2^32-1. Cross the carry on vector bodies and tails.
    U w = 16843016;
    U *image = malloc(sizeof(U)*w);
    U *zero = calloc(4*w,sizeof(U));
    U *out = malloc(4*w*sizeof(U));
    assert(image && zero && out);
    memset(image,255,sizeof(U)*w);
    for (U i=0; i<CHECKED; ++i) {
        const Arm *a = &arms[i];
        for (U n=16843009; n<=w; ++n) {
            U ok = 2;
            Write t = {out,4*n};
            Read pixels = {image,n};
            memset(out,0xaa,16*n);
            assert(!a->row(pixels,(Read){zero,4*n},t,&ok) && ok==1);
            for (U j=0; j<4*n; ++j) assert(out[j]==(U)(255ULL*(1+j/4)));
            memset(out,0x55,16*n);
            assert(!a->build(n,1,pixels,t,&ok) && ok==1);
            for (U j=0; j<4*n; ++j) assert(out[j]==(U)(255ULL*(1+j/4)));
            for (U c=0; c<4; ++c) {
                Read r = {out,4*n};
                assert(ask(a->query,n,1,r,(Box){0,0,n,1,c})==(U)(255ULL*n));
                assert(ask(a->query,n,1,r,(Box){n-3,0,n,1,c})==765);
            }
        }
        for (U j=0;j<w;++j) assert(image[j]==UINT32_MAX);
        for (U j=0;j<4*w;++j) assert(!zero[j]);
    }
    free(out);
    free(zero);
    free(image);
    puts("All arms matched at widths 16843009 through 16843016");
}
