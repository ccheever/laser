// @ref LLP 0046.048#trail-rehearsal — supplemental ABI check outside timing.
#include "api.h"
extern U dirty_feed(Read,Edit,U,W *,Feed *);
extern U dirty_fare(Read,U,U *,Fare *);

int main(void) {
    const U input[]={8,9,10,10,7,4},back[]={7,9};
    for (U id=0;id<4;id++) {
        const Arm a=arms[id];
        U cells[]={5,0,0,0,6};
        Edit e={cells+1,3};
        Read r={cells+1,3};
        W out=0;
        U value=3;
        assert(!dirty_feed((Read){NULL,0},(Edit){NULL,0},0,&out,a.feed) && out==0);
        assert(!dirty_fare((Read){NULL,0},0,&value,a.fare) && value==0);
        assert(!dirty_feed((Read){input,6},e,0,&out,a.feed) && out==((5ULL<<32)|3));
        assert(!dirty_fare(r,3,&value,a.fare) && value==27);
        assert(!dirty_feed((Read){back,2},e,3,&out,a.feed) && out==((2ULL<<32)|1));
        assert(!dirty_fare(r,1,&value,a.fare) && value==9);
        assert(!dirty_feed((Read){input,6},e,4,&out,a.feed) && out==UINT64_MAX);
        assert(!dirty_fare(r,4,&value,a.fare) && value==UINT32_MAX);
        assert(cells[0]==5 && cells[4]==6);
        printf("%s upper ok\n",a.name);
    }
}
