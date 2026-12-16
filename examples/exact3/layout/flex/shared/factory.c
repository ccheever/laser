#include <assert.h>
#include "test_factory.h"
int main(void) {
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_check_factory(&answer) == 0 && !answer);
    uint32_t words[6] = {92,92,92,92,92,92};
    LaserMutSliceU32 walk = {words, 4};
    bool ok = false;
    assert(laser_fx_factory_guard(1, walk, &ok) == 4);
    walk.len = 5;
    assert(laser_fx_factory_guard(2, walk, &ok) == 4);
    for (unsigned i=0; i<6; ++i) assert(words[i] == 92);
    for (unsigned mode=0; mode<=1; ++mode) {
        assert(laser_fx_factory_guard(mode, walk, &ok) == 0 && ok);
        assert(words[0] == 1-mode && words[1] == 1 && words[2] == 17 && words[3] == 4);
        assert(words[4] == (mode ? 0 : UINT32_MAX) && words[5] == 92);
    }
}
