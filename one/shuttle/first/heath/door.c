// What C sees. SPEC.md hands over lengths as uint32_t, and then a caller may leave anything in the upper half of the register.
// Laser's `pub` functions take a size_t instead, look at the whole register, and stop above 2,147,483,647. So these three lines
// cut the lengths to 32 bits and go on. verify.sh looks into the finished library if that is all they do.
#include "shuttle.h" // build.sh lets Laser write it: what shuttle.lsr takes for its three functions

_Static_assert(sizeof(Printer) == 96 && _Alignof(Printer) == 1, "SPEC.md supplies 96 bytes at any address");

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return shuttle_set((Printer *)s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return shuttle_pull((Printer *)s, p, n, q, cap); }
int32_t ds_dip(uint8_t *s, uint16_t mask) { return shuttle_dip((Printer *)s, mask); }
