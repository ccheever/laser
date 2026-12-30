// The C interface of SPEC.md. Laser takes each length as a size_t in a whole register, but whoever calls with a uint32_t
// may leave anything in the upper half of it. So these lines take the uint32_t, and do nothing else.
#include "shuttle.h" // written by Laser: how its functions are called

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n);
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap);
int32_t ds_dip(uint8_t *s, uint16_t mask);

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return dye_set(s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return dye_pull(s, p, n, q, cap); }
int32_t ds_dip(uint8_t *s, uint16_t mask) { return dye_dip(s, mask); }
