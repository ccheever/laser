// @ref LLP 0049.015.001#revision — exercise the guards left in native code.
#include "native/records.h"
#include <assert.h>
#include <stdint.h>

int main(void) {
    const uint32_t last = UINT32_MAX / 3;
    uint32_t out = 0, data[6] = {0};
    LaserSliceU32 all = {data, 6};
    assert(!test_decode(all, 2, &out) && out == 6);
    assert(!test_decode(all, 0, &out) && out == 0);
    assert(test_decode(all, 3, &out) == LASER_TRAP_BOUNDS);
    assert(test_decode(all, last + 1, &out) == LASER_TRAP_OVERFLOW);
    assert(!test_direct(last, UINT32_MAX, &out) && out == UINT32_MAX);
    assert(test_direct(0, 0, &out) == LASER_TRAP_CONTRACT);
    assert(test_direct(2, 5, &out) == LASER_TRAP_CONTRACT);
    assert(!test_unrestricted(last, &out) && out == last);
    assert(test_unrestricted(last + 1, &out) == LASER_TRAP_CONTRACT);
    assert(!test_bounded(last, &out) && out == last);
    assert(!test_bounded(last + 1, &out) && out == 0);
    assert(test_wrap_entry(last + 1, &out) == LASER_TRAP_OVERFLOW);
    assert(test_wrap_entry(1, &out) == LASER_TRAP_CONTRACT);
    assert(!test_joined(1, 0, &out) && out == 3);
    assert(test_joined(1, 1, &out) == LASER_TRAP_CONTRACT);
    assert(test_stale(1, &out) == LASER_TRAP_CONTRACT);
    assert(test_wrapped(last + 1, &out) == LASER_TRAP_CONTRACT);
}
