#include <assert.h>
#include <string.h>
#include "test_targets.h"

int main(void) {
    FxTarget rows[3], before[3];
    memset(rows, 0xa5, sizeof rows);
    memcpy(before, rows, sizeof rows);
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_targets_borrow((LaserMutRows_FxTarget){rows, 1}, &answer) == 4);
    assert(!memcmp(rows, before, sizeof rows));
    assert(laser_fx_targets_borrow((LaserMutRows_FxTarget){rows, 2}, &answer) == 0 && !answer);
    assert(!memcmp(rows+2, before+2, sizeof(FxTarget)));
    answer = UINT32_MAX;
    assert(laser_fx_targets_read((SlabView_FxTarget){rows, 2}, &answer) == 0 && !answer);
    memcpy(before, rows, sizeof rows);
    LaserMutRows_FxTarget view = {rows, 2};
    assert(laser_fx_targets_contract(view, 0, 0, 3, 4, &answer) == 0 && answer == 6);
    assert(laser_fx_targets_contract(view, 0, 1, 1, UINT32_MAX - 1, &answer) == 0 && answer == UINT32_MAX);
    assert(laser_fx_targets_contract(view, 0, 1, 0, 0, &answer) == 4);
    assert(laser_fx_targets_contract(view, 0, 1, 1, UINT32_MAX, &answer) == 4);
    for (unsigned op=1; op<=3; ++op)
        assert(laser_fx_targets_contract(view, op, 2, 0, 0, &answer) == 4);
    int32_t size;
    assert(laser_fx_targets_lookup((SlabView_FxTarget){rows, 2}, 2, &size) == 4);
    assert(!memcmp(rows, before, sizeof rows));
}
