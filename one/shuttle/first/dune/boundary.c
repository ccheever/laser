/* The C interface of SPEC.md, and nothing else. The functions that Laser makes for C take each length as
   a size_t. For a uint32_t C on Arm64 macOS uses the low half of a register and leaves open what is in
   the upper half, so each length is widened here. build.sh gives Laser's functions the names door_... */
#include <stdint.h>
#define ds_set door_set
#define ds_pull door_pull
#define ds_dip door_dip
#include "doors.h" /* written by Laser from shuttle.lsr, so Clang compares the two */
#undef ds_set
#undef ds_pull
#undef ds_dip
_Static_assert(sizeof(Printer) == 96 && _Alignof(Printer) == 1, "a printer is 96 bytes anywhere");

int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n) { return door_set((Printer *)s, p, n); }
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) { return door_pull((Printer *)s, p, n, q, cap); }
int32_t ds_dip(uint8_t *s, uint16_t mask) { return door_dip((Printer *)s, mask); }
