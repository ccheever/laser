// The C functions of SPEC.md. The door that Laser makes takes a `size_t` where SPEC.md has a `uint32_t`, and the upper half of
// such a register may hold anything. So these three lines hand on the same pointers and numbers, with zeros in the upper half.
// `core.c` is what Laser made of shuttle.lsr. verify.sh refuses any other line in here.
#define ds_set core_set
#define ds_pull core_pull
#define ds_dip core_dip
#include "core.c"
#undef ds_set
#undef ds_pull
#undef ds_dip
#pragma GCC visibility push(default)
int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return core_set((void *)s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return core_pull((void *)s, p, n, q, cap); }
int32_t ds_dip(uint8_t *s, uint16_t mask) { return core_dip((void *)s, mask); }
