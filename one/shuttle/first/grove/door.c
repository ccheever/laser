// The C boundary. SPEC.md gives a length as uint32_t, and then the upper half of its register may be anything.
// Laser's doors take size_t and look at all of it. C makes the one of the other here, and nothing else happens.
#include "shuttle.h" // `laser.py build` writes that from shuttle.lsr

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return laser_set(s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return laser_pull(s, p, n, q, cap); }
