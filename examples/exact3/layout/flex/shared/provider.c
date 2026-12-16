#include <assert.h>
#include "test_provider.h"
int main(void) {
    uint32_t answer = UINT32_MAX;
    assert(laser_fx_check_provider(&answer) == 0 && !answer);
}
