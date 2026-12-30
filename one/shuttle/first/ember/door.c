// Two of the three C functions of SPEC.md. ds_dip comes from shuttle.lsr as it is.
//
// Laser takes a length as a size_t and looks at all 64 bits of its register. SPEC.md has a uint32_t there, and in the C ABI
// of Arm64 nobody promises what the upper half of that register holds. So C clears it here, by turning one into the other.
#include "doors.h" // Laser writes it from shuttle.lsr

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) {
    return set_door(s, p, n);
}

int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) {
    return pull_door(s, p, n, q, cap);
}
