// @ref LLP 0049.019.007#carry-words-in-preserved-registers
// Integrated trial only. Call the exact direct entries after proofs.
// Every arm sees the same initialized buffers, slot and indirect call.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#ifdef NDEBUG
#error "paired needs assertions"
#endif

typedef uint32_t U;
typedef uint64_t W;
typedef struct { const U *ptr; U len; } Read;
typedef struct { U *ptr; U len; } Edit;
typedef struct { W packed; U rank, mark; } Result;
_Static_assert(sizeof(Result) == 16, "result ABI");
typedef U Place(Read,Edit,U,U,Result *,U);
extern Place old_place, spill_place, carry_place, fused_place, gale_place;
extern U rustneon_fit(Read,Edit,U,U,W *);
extern U rustneon_hit(Read,U,U,U *);

static U split(Read src, Edit dst, U used, U limit, Result *r, U x) {
    U status = rustneon_fit(src,dst,used,limit,&r->packed);
    if (status) return status;
    return rustneon_hit((Read){dst.ptr,dst.len},(U)(r->packed >> 32),x,&r->rank);
}

static Place *const arms[] = {old_place,spill_place,carry_place,split,fused_place,gale_place};
enum { N = 64, MAX = 512, ARMS = sizeof arms / sizeof arms[0] };
static U state = 113;
static U draw(void) {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    return state;
}

typedef struct {
    U input[MAX], out[MAX+2], n, used, limit, q;
    Result r;
} Row;
static Row rows[N];
static W now(void) {
    struct timespec t;
    assert(clock_gettime(CLOCK_MONOTONIC_RAW,&t) == 0);
    return (W)t.tv_sec*1000000000 + t.tv_nsec;
}

static void reset(Row *p) {
    memset(p->out,0x51,sizeof p->out);
    for (U i = 1; i <= p->used; ++i) p->out[i] = 2*i;
    p->r = (Result){UINT64_MAX,UINT32_MAX,1234567};
}

static U call(Place *f, Row *p) {
    return f((Read){p->input,p->n},(Edit){p->out+1,p->n},p->used,p->limit,&p->r,p->q);
}

static W prepare(U n, int limited, U used) {
    W sum = 0;
    for (U j = 0; j < N; ++j) {
        Row *p = rows+j;
        p->n = n;
        p->used = used;
        p->limit = limited ? draw()%(8*n+1) : UINT32_MAX;
        p->q = draw()%(10*n+1);
        for (U i = 0; i < n; ++i) p->input[i] = draw()%17;
        reset(p);
        Row expected = *p;
        U end = used, width = 2*used, rank = 0;
        while (rank < used && expected.out[rank+1] <= p->q) ++rank;
        while (end < n && width+p->input[end-used] <= p->limit) {
            width += p->input[end-used];
            expected.out[++end] = width;
            if (width <= p->q) ++rank;
        }
        expected.r.packed = ((W)end << 32) | width;
        expected.r.rank = rank;
        sum += expected.r.packed + rank;
        for (U i = 0; i < ARMS; ++i) {
            reset(p);
            assert(call(arms[i],p) == 0);
            assert(!memcmp(p->input,expected.input,sizeof p->input));
            assert(!memcmp(p->out,expected.out,sizeof p->out));
            assert(!memcmp(&p->r,&expected.r,sizeof p->r));
        }
    }
    return sum;
}

__attribute__((noinline))
static W measure(Place *f, U repeats, W expected) {
    U status = 0;
    W sum = 0;
    W start = now();
    for (U k = 0; k < repeats; ++k) {
        for (U j = 0; j < N; ++j) {
            Row *p = rows+j;
            status |= call(f,p);
            sum += p->r.packed + p->r.rank;
        }
    }
    W end = now();
    assert(status == 0 && sum == expected*repeats && end > start);
    return end-start;
}

int main(void) {
    const U sizes[] = {8,48,512,512,512};
    for (U w = 0; w < 5; ++w) {
        W expected = prepare(sizes[w],w == 3,w == 4 ? 128 : 0);
        U repeats = w < 2 ? 512 : 128;
        for (U i = 0; i < ARMS; ++i) measure(arms[i],repeats,expected);
        for (U pair = 0; pair < 48; ++pair) {
            U order[ARMS];
            for (U i = 0; i < ARMS; ++i) {
                U pos = draw()%(i+1);
                if (pos != i) order[i] = order[pos];
                order[pos] = i;
            }
            W times[ARMS];
            for (U i = 0; i < ARMS; ++i) {
                U arm = order[i];
                times[arm] = measure(arms[arm],repeats,expected);
            }
            printf("%u,%u,%u,",w,pair,repeats*N);
            for (U i = 0; i < ARMS; ++i) printf("%u",order[i]);
            for (U i = 0; i < ARMS; ++i) printf(",%llu",(unsigned long long)times[i]);
            puts("");
        }
    }
    return 0;
}
