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
enum { LIMIT=MAX+1, PAD=16, ARMS=6 };
static U original[MAX+PAD], input[MAX+PAD], values[LIMIT+PAD], storage[ARMS][LIMIT+PAD];
static U visits=0;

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

static void exercise(U c,U len,U used) {
    assert(c<=LIMIT && len<=MAX);
    const U left=1+draw()%12, start=1+draw()%12;
    for(U i=0;i<c+PAD;i++) values[i]=draw();
    if(used<=c && c<=MAX)
        for(U i=0;i<used;i++) values[left+i]=draw()%7;
    for(U a=0;a<ARMS;a++) memcpy(storage[a],values,(c+PAD)*sizeof(U));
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
            } else if(a==4) {
                if(turn%2) assert(!dirty_charge(in,trail,used,&out.r,elm_charge));
                else assert(!elm_charge(in,trail,used,&out.r));
            } else {
                assert(!arms[a].feed(in,trail,used,&out.r.packet));
                assert(!arms[a].fare((Read){trail.ptr,c},(U)out.r.packet,&out.r.price));
            }
            assert(out.lo==123 && out.hi==456);
            assert(out.r.packet==target.packet && out.r.price==target.price);
            assert(!memcmp(input,original,(len+PAD)*sizeof(U)));
            assert(!memcmp(storage[a],values,(c+PAD)*sizeof(U)));
        }
        ++visits;
        used=(U)target.packet;
        if(turn==1 && used<=c) used/=2;
    }
}
int main(void) {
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
    printf("%u visits per arm, %u arms\n",visits,ARMS);
}
