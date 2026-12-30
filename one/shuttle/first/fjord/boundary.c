// What C calls. The compiler of Laser gives a function that takes `p: u8[]` a size_t for the length, all 64 bits
// of it, and SPEC.md has a uint32_t, above which a caller may leave anything. So each of these lines hands on what
// it is given, and C makes a size_t of a uint32_t. verify.sh refuses anything else in this file.
#include "shuttle.h"
int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return shuttle_set(s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return shuttle_pull(s, p, n, q, cap); }
int32_t ds_dip(uint8_t *s, uint16_t mask) { return shuttle_dip(s, mask); }
