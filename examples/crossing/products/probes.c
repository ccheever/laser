// @ref LLP 0049.017.007#revision — exercise leaf guards independently
// of the traversal. Every slice ends exactly at the end of a readable page.
#include "probes.h"
#include <assert.h>
#include <sys/mman.h>
#include <unistd.h>

static uint8_t *end;
static LaserSliceU32 words(unsigned n) {
    return (LaserSliceU32){(const uint32_t *)(end - n*4), n};
}

int main(void) {
    size_t page = (size_t)getpagesize();
    uint8_t *base = mmap(NULL, 2*page, PROT_NONE, MAP_PRIVATE|MAP_ANON, -1, 0);
    assert(base != MAP_FAILED && page >= 128);
    assert(!mprotect(base, page, PROT_READ|PROT_WRITE));
    end = base + page;
    for (size_t i=0; i<page; i++) base[i] = (uint8_t)(i*37+123);
    assert(!mprotect(base, page, PROT_READ));
    uint64_t out = 77;
    for (unsigned n=0; n<16; n++) {
        assert(laser_acc(words(n), words(16), &out) == LASER_TRAP_BOUNDS);
        assert(laser_acc(words(16), words(n), &out) == LASER_TRAP_BOUNDS);
        assert(out == 77);
    }
    for (unsigned i=16; i<=17; i++) {
        uint64_t sum = 0;
        for (unsigned j=0; j<16; j++)
            sum += (uint64_t)words(i).ptr[j] * words(16).ptr[j];
        assert(!laser_acc(words(i), words(16), &out) && out == sum);
    }
    assert(!laser_twice(words(4), &out) && out == 2ull*words(4).ptr[0]);
    for (unsigned i=0; i<=4; i++)
        for (unsigned j=0; j<=2; j++)
            for (unsigned k=0; k<=16; k++) {
                LaserSliceU64 b = {(const uint64_t *)(end-j*8), j};
                LaserSliceU8 c = {end-k,k};
                out = 77;
                unsigned status = laser_mixed(words(i), b, c, &out);
                if (i==4 && j==2 && k==16) {
                    uint64_t high = 0;
                    for (int t=15; t>=8; t--) high = high*256+c.ptr[t];
                    uint64_t want = (uint64_t)words(4).ptr[0]*(uint32_t)b.ptr[0]+high;
                    assert(!status && out == want);
                } else assert(status == LASER_TRAP_BOUNDS && out == 77);
            }
    uint32_t x32[4] = {0x81234567,1,2,3};
    uint64_t x64[2] = {0x98765432abcdef01ull,4};
    uint8_t x8[16] = {[8]=5, [15]=128};
    LaserSliceU32 a = {x32,4};
    LaserSliceU64 b = {x64,2};
    LaserSliceU8 c = {x8,16};
    assert(!laser_mixed(a,b,c,&out));
    assert(out == (uint64_t)x32[0]*(uint32_t)x64[0] + 0x8000000000000005ull);
    // A shifted u32 prefix overlaps the high bytes of the other views.
    a = words(17);
    b = (LaserSliceU64){(const uint64_t *)(end-64),8};
    c = (LaserSliceU8){end-60,60};
    assert(a.ptr[0] != (uint32_t)b.ptr[0]);
    assert(!laser_mixed(a,b,c,&out));
    uint64_t high = 0;
    for (int t=15; t>=8; t--) high = high*256+c.ptr[t];
    assert(out == (uint64_t)a.ptr[0]*(uint32_t)b.ptr[0] + high);
    assert(!munmap(base, 2*page));

    // The second product observes the original high half of the tied input.
    const uint64_t values[] = {0, 1, 2+(3ull<<32), 5+(7ull<<32), 1ull<<63, UINT64_MAX};
    for (int i=0; i<6; i++) for (int j=0; j<6; j++) {
        uint64_t x=values[i], y=values[j];
        uint64_t lo=(x&UINT32_MAX)*(y&UINT32_MAX), hi=(x>>32)*(y>>32);
        assert(!laser_low(x,y,&out) && out == lo);
        assert(!laser_high(x,y,&out) && out == hi);
        assert(!laser_left(UINT64_MAX,x,y,&out) && out == UINT64_MAX+lo);
        assert(!laser_right(UINT64_MAX,x,y,&out) && out == x+hi);
    }
}
