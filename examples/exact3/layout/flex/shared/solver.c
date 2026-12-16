#include <assert.h>
#include "test_solver.h"
int main(void) {
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_guard_solver(5, 0, &answer) == 4);
    assert(laser_fx_guard_solver(2, 3, &answer) == 4);
    assert(answer == UINT32_MAX);
    assert(laser_fx_guard_solver(4, 2, &answer) == 0 && answer == 1);
    assert(laser_fx_check_solver(&answer) == 0 && !answer);
    assert(laser_fx_guard_init(2, 1, &answer) == 4);
    assert(laser_fx_guard_init(1, 3, &answer) == 4);
    assert(laser_fx_guard_init(1, 2, &answer) == 0 && answer == 4);
    bool value = true;
    assert(laser_fx_guard_paths(9, 2, &value) == 4);
    assert(laser_fx_guard_paths(10, 1, &value) == 4);
    assert(laser_fx_guard_paths(10, 2, &value) == 0 && !value);
}
