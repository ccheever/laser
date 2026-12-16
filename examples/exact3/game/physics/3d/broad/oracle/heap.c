// Test only. Examine actual allocator counters after each public call.
// The production binding links the compiler's unmodified static library.
#include "resident_abi/resident.c"
#include <assert.h>
#include <stdio.h>

static unsigned observations;
static void measure(STATE *s) {
    uint64_t out[] = {11,22,33};
    assert(ALLOCATIONS(s,0,(LaserMutSliceU64){out,2})==0);
    assert(out[0]==11 && out[1]==22 && out[2]==33);
    assert(ALLOCATIONS(s,0,(LaserMutSliceU64){out,3})==1);
    const LaserArena *nodes=&s->slots[0].f0, *moves=&s->slots[0].f1, *pairs=&s->slots[0].f2;
    assert(out[0]==(pairs->data ? (3ull*pairs->cap-2)*17 : 0));
    assert(out[1]==(moves->data ? moves->cap : 0));
    assert(out[2]==nodes->bytes_used+moves->bytes_used+pairs->bytes_used);
    observations++;
}

int main(void) {
    STATE *s=calloc(1,SIZE(1));
    assert(s);
    BEGIN(s,1);
    assert(CREATE(s,0)==0);
    measure(s);
    uint64_t row[25]={0};
    for (unsigned i=0;i<4097;i++) {
        for (unsigned k=0;k<3;k++) {
            assert(COPY_ROW(s,0,k,(LaserSliceU64){row,25})==1);
            measure(s);
        }
    }
    assert(DESTROY(s,0)==0);
    assert(CREATE(s,0)==0);
    measure(s);
    // Two identical shapes exceed the zero-pair bound. Start with
    // enough pair blocks to own heap storage even after the clear.
    for (unsigned i=0;i<2;i++)
        assert(CHANGE(s,0,i,true,false,false,0,0,0,0,1,1,1)==1);
    for (unsigned i=0;i<244;i++)
        assert(COPY_ROW(s,0,2,(LaserSliceU64){row,25})==1);
    assert(BEGIN_LIST(s,0,true,0,false,0)==1);
    measure(s);
    uint32_t ids[8];
    assert(BATCH(s,0,(LaserMutSliceU32){ids,8})==1);
    assert(s->slots[0].f2.len==0 && s->slots[0].f2.bytes_used>0);
    measure(s);
    assert(DESTROY(s,0)==0);
    free(s);
    printf("%u\n", observations);
}
