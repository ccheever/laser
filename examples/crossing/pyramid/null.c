// Supplemental ABI rejection check on the same submitted libraries.
// Leave the frozen trial's driver and timed links unchanged.
#define main primary
#include "driver.c"
#undef main

int main(void) {
    for (U k=0; k<COUNT-1; ++k) {
        U ok=7;
        const Arm *a=arms+k;
        Read empty={NULL,0};
        Write none={NULL,0};
        assert(!a->make(0,16,empty,none,&ok) && !ok);
        assert(!a->make(16,16,empty,(Write){output,85},&ok) && !ok);
        assert(!a->make(16,16,(Read){input,256},none,&ok) && !ok);
        assert(get(a,16,16,empty,(Point){1,0,0})==UINT64_MAX);
    }
    return 0;
}
