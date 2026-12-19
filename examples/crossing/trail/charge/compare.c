// Check both retained and vacated cells, including a shorter second loan.
// Count and input may change between visits. The storage is never reset.
#include "api.h"
#include "trial.h"
#include <stddef.h>
typedef U Charge(Read, Edit, U, Receipt *);
extern Charge elm_charge;
extern U dirty_charge(Read, Edit, U, Receipt *, Charge *);
_Static_assert(sizeof(Receipt)==16 && offsetof(Receipt,price)==8 && _Alignof(Receipt)==8,"layout");

static U rng=249;
static U draw(void) { return rng=1664525*rng+1013904223; }
// Include one intentionally over-capacity view and margins at both ends.
// @ref LLP 0049.017.011#provider-substitution
#ifdef SWITCH_WRITER
extern Charge elm_revisit;
enum { ARMS=8 };
static U replaced[ARMS][4], calls[ARMS][4];
#else
enum { ARMS=6 };
#endif
enum { LIMIT=MAX+1, PAD=16 };
static U original[MAX+PAD], input[MAX+PAD], values[LIMIT+PAD], storage[ARMS][LIMIT+PAD];
static U visits=0;
#ifdef CHECK_SETTLE
// @ref LLP 0049.017.011#checking-the-k-caller
static U account[LIMIT+PAD];
#ifdef CHECK_OUTER
// @ref LLP 0049.017.011#following-the-outer-call
static U outer[LIMIT+PAD];
extern U scalar_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern U tuned_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern void paired(void);
#ifdef COMPARE_BATCH
extern U matched_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern Feed matched_feed;
// @ref LLP 0049.017.011#carrying-state-through-blocks
#ifdef COMPARE_WIDE
extern U four_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern U retained_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern Feed four_feed,retained_feed;
#endif
static Feed *const rust_writers[]={
    matched_feed,
#ifdef COMPARE_WIDE
    four_feed,retained_feed,
#endif
};
enum { WRITERS=sizeof rust_writers/sizeof rust_writers[0] };
static U isolated[WRITERS][LIMIT+PAD];
#endif
typedef U RustClient(LaserSliceU32,LaserMutSliceU32,U,U,W *);
static RustClient *const clients[]={
    scalar_settle,tuned_settle,
#ifdef COMPARE_BATCH
    matched_settle,
#endif
#ifdef COMPARE_WIDE
    four_settle,retained_settle,
#endif
};
enum { RUST_ARMS=sizeof clients/sizeof clients[0] };
static U rust[RUST_ARMS][LIMIT+PAD];
extern U elm_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
extern U dirty_settle(LaserSliceU32,LaserMutSliceU32,U,U,W *);
#endif
#endif

static Receipt reference(Read r,Edit t,U n) {
    if(t.len>MAX || n>t.len) return (Receipt){UINT64_MAX,UINT32_MAX};
    U k=0,price=0;
    for(;k<r.len;k++) {
        if(n && r.ptr[k]==t.ptr[n-1]) n--;
        else if(n<t.len) t.ptr[n++]=r.ptr[k];
        else break;
    }
    for(U i=0;i<n;i++) price+=1+(t.ptr[i]&255);
    return (Receipt){((W)k<<32)|n,price};
}

#ifdef COMPARE_BATCH
Receipt oracle(Read r,Edit t,U n) { return reference(r,t,n); }
#endif

static void exercise(U c,U len,U used) {
    assert(c<=LIMIT && len<=MAX);
    const U left=1+draw()%12, start=1+draw()%12;
    for(U i=0;i<c+PAD;i++) values[i]=draw();
    if(used<=c && c<=MAX)
        for(U i=0;i<used;i++) values[left+i]=draw()%7;
    for(U a=0;a<ARMS;a++) memcpy(storage[a],values,(c+PAD)*sizeof(U));
#ifdef CHECK_SETTLE
    memcpy(account,values,(c+PAD)*sizeof(U));
#ifdef CHECK_OUTER
    memcpy(outer,values,(c+PAD)*sizeof(U));
    for(U i=0;i<RUST_ARMS;i++) memcpy(rust[i],values,(c+PAD)*sizeof(U));
#ifdef COMPARE_BATCH
    for(U i=0;i<WRITERS;i++) memcpy(isolated[i],values,(c+PAD)*sizeof(U));
#endif
#endif
#endif
    for(U turn=0;turn<4;turn++) {
        for(U i=0;i<len+PAD;i++) original[i]=draw();
        for(U i=0;i<len;i++) {
            if(turn==0) original[start+i]%=7;
            if(turn==1 && i%2) original[start+i]=original[start+i-1];
            if(turn==3 && i && draw()%3==0) original[start+i]=original[start+i-1];
        }
        if(used && used<=c && c<=MAX && len && turn%2==0) original[start]=values[left+used-1];
        memcpy(input,original,(len+PAD)*sizeof(U));
        Receipt target=reference((Read){len?original+start:NULL,len},
                                 (Edit){c?values+left:NULL,c},used);
        for(U a=0;a<ARMS;a++) {
            Read in={len?input+start:NULL,len};
            Edit trail={c?storage[a]+left:NULL,c};
            struct { W lo; Receipt r; W hi; } out={123,{~target.packet,~target.price},456};
            if(a==5) {
                LaserSliceU32 src={in.ptr,in.len};
                LaserMutSliceU32 dst={trail.ptr,trail.len};
                assert(!k_charge(src,dst,used,&out.r));
            } else if(a>=4) {
                Charge *call=elm_charge;
#ifdef SWITCH_WRITER
                // 4 stays original. 6 replaces just visit two. 7 always uses the new writer.
                if((a==6 && turn==1) || a==7) call=elm_revisit;
#endif
                if(turn%2) assert(!dirty_charge(in,trail,used,&out.r,call));
                else assert(!call(in,trail,used,&out.r));
#ifdef SWITCH_WRITER
                ++calls[a][turn];
                replaced[a][turn]+=call==elm_revisit;
#endif
            } else {
                assert(!arms[a].feed(in,trail,used,&out.r.packet));
                assert(!arms[a].fare((Read){trail.ptr,c},(U)out.r.packet,&out.r.price));
            }
            assert(out.lo==123 && out.hi==456);
            assert(out.r.packet==target.packet && out.r.price==target.price);
            assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
            assert(!memcmp(storage[a],values,(c+PAD)*sizeof(U)));
        }
#ifdef CHECK_SETTLE
        // The new K consumer returns a different projection of the receipt.
        const U flag[]={0,1,UINT32_MAX,0};
        LaserSliceU32 batch={len?input+start:NULL,len};
        LaserMutSliceU32 store={c?account+left:NULL,c};
        W expected=((W)target.price<<32)|(U)target.packet;
        struct { W lo,result,hi; } got={123,~expected,456};
        assert(!k_settle(batch,store,used,flag[turn],&got.result));
        assert(got.lo==123 && got.result==expected && got.hi==456);
        assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
        assert(!memcmp(account,values,(c+PAD)*sizeof(U)));
#ifdef CHECK_OUTER
        store=(LaserMutSliceU32){c?outer+left:NULL,c};
        got.result=~expected;
        assert(!(turn<2 ? dirty_settle : elm_settle)(batch,store,used,flag[turn],&got.result));
        assert(got.lo==123 && got.result==expected && got.hi==456);
        assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
        assert(!memcmp(outer,values,(c+PAD)*sizeof(U)));
#ifdef COMPARE_BATCH
        for(U i=0;i<WRITERS;i++) {
            got.result=~target.packet;
            Edit dst={c?isolated[i]+left:NULL,c};
            assert(!rust_writers[i]((Read){batch.ptr,len},dst,used,&got.result));
            assert(got.lo==123 && got.result==target.packet && got.hi==456);
            assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
            assert(!memcmp(isolated[i],values,(c+PAD)*sizeof(U)));
        }
#endif
        for(U i=0;i<RUST_ARMS;i++) {
            store=(LaserMutSliceU32){c?rust[i]+left:NULL,c};
            got.result=~expected;
            assert(!clients[i](batch,store,used,flag[turn],&got.result));
            assert(got.lo==123 && got.result==expected && got.hi==456);
            assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
            assert(!memcmp(rust[i],values,(c+PAD)*sizeof(U)));
        }
#endif
#endif
        ++visits;
        used=(U)target.packet;
        if(turn==1 && used<=c) used/=2;
    }
}
#ifdef SWITCH_WRITER
// Mirror both switched visits in Hot.lean, including the vacated slot.
static void hot(U again) {
    U xs[]={8,9,10,10,7,4}, buf[]={111,222,333};
    U ys[]={7,42,42,again?43:9,43,9}, n=again?6:4;
    Edit t={buf,3};
    Receipt r;
    assert(!elm_charge((Read){xs,6},t,0,&r));
    assert(r.packet==((W)5<<32|3) && r.price==27);
    assert(buf[0]==8 && buf[1]==9 && buf[2]==7);
    assert(!dirty_charge((Read){ys,n},t,(U)r.packet,&r,elm_revisit));
    assert(r.packet==((W)n<<32|1) && r.price==9);
    assert(buf[0]==8 && buf[1]==9 && buf[2]==(again?43:42));
}
// @ref LLP 0049.017.011#checking-the-consumer-once
// Run the prechecked five-visit application with the real host boundary.
static void sequence(void) {
    U xs[][6]={{8,9,10,10,7,4},{7,42,42,43,43,9},{8,8,8,1,1},{0},{5,6,6,7}};
    const U lengths[]={6,6,5,0,4}, consumed[]={5,6,5,0,4};
    const U live[]={3,1,0,0,2}, prices[]={27,9,0,0,14};
    const U final[][3]={{8,9,7},{8,9,43},{1,9,43},{1,9,43},{5,7,43}};
    Charge *callsites[]={elm_charge,elm_revisit,elm_charge,elm_revisit,elm_revisit};
    for(U arm=0;arm<5;arm++) {
        U buf[]={111,222,333};
        Receipt r={0,0};
        for(U i=0;i<5;i++) {
            Read src={xs[i],lengths[i]};
            Edit dst={buf,3};
            if(arm==4) assert(!dirty_charge(src,dst,(U)r.packet,&r,callsites[i]));
            else {
                assert(!arms[arm].feed(src,dst,(U)r.packet,&r.packet));
                assert(!arms[arm].fare((Read){buf,3},(U)r.packet,&r.price));
            }
            assert(r.price==prices[i] && r.packet==((W)consumed[i]<<32|live[i]));
            assert(!memcmp(buf,final[i],sizeof buf));
        }
    }
    puts("five visits passed for elm, rain, gale, gold and switched caller");
}
#endif
#ifdef CHECK_OUTER
int main(int argc,char **argv) {
    if(argc==2 && !strcmp(argv[1],"paired")) { paired(); return 0; }
#ifdef COMPARE_BATCH
    // @ref LLP 0049.017.011#replacing-the-writer
    extern void writers(void);
    if(argc==2 && !strcmp(argv[1],"writer")) { writers(); return 0; }
#endif
#ifdef COMPARE_VECTOR
    // @ref LLP 0049.017.011#replacing-the-reader
    extern void readers(int);
    if(argc==2 && !strcmp(argv[1],"reader")) { readers(1); return 0; }
    readers(0);
#endif
    assert(argc==1);
#ifdef CHECK_SPLITS
    extern void splits(void);
    splits();
#endif
#else
int main(void) {
#endif
    for(U c=0;c<=8;c++) for(U n=0;n<=c+1;n++)
        for(U len=0;len<12;len++) exercise(c,len,n);
    for(U t=0;t<500;t++) {
        U cap=draw()%4097;
        U len=draw()%5100;
        exercise(cap,len,draw()%(cap+1));
    }
    exercise(5,4,UINT32_MAX);
    exercise(MAX+1,1,0);
    exercise(MAX,17,MAX);
    exercise(MAX,MAX,0);
    assert(visits==4608);
#ifdef SWITCH_WRITER
    for(U turn=0;turn<4;turn++) {
        assert(calls[4][turn]==1152 && replaced[4][turn]==0);
        assert(calls[6][turn]==1152 && replaced[6][turn]==(turn==1?1152:0));
        assert(calls[7][turn]==1152 && replaced[7][turn]==1152);
    }
    hot(0);
    hot(1);
    sequence();
    printf("arm 6 replacements %u %u %u %u, mixed hot visits passed with 1 and 2 appends\n",
        replaced[6][0],replaced[6][1],replaced[6][2],replaced[6][3]);
#endif
#ifdef CHECK_SETTLE
    printf("%u additional K settle visits with flags 0, 1, UINT32_MAX, 0\n",visits);
#endif
#ifdef CHECK_OUTER
    printf("%u visits each, scalar and tuned inlined Rust\n",visits);
#ifdef COMPARE_BATCH
#ifdef COMPARE_STEP
    printf("%u visits each, isolated and integrated Rust consuming the third pop\n",visits);
#else
    printf("%u visits each, isolated and integrated matched two-input Rust\n",visits);
#endif
#ifdef COMPARE_WIDE
    printf("%u visits each, isolated and integrated four-input Rust and Gale with both cancellation writes\n",visits);
#endif
#endif
    printf("%u linked K settle visits, including dirty upper halves on flags 0 and 1\n",visits);
#endif
    printf("%u visits per arm, %u arms\n",visits,ARMS);
}
