// R has no fractions, so these work on their bits: LLP 0065.002.008.
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
static double of(uint64_t x) { double d; memcpy(&d, &x, 8); return d; }
static uint64_t bits(double d) { uint64_t x; memcpy(&x, &d, 8); return d == d ? x : 0x7ff8000000000000u; }
uint64_t plus(uint64_t a, uint64_t b) { return bits(of(a) + of(b)); }
uint64_t minus(uint64_t a, uint64_t b) { return bits(of(a) - of(b)); }
uint64_t product(uint64_t a, uint64_t b) { return bits(of(a) * of(b)); }
bool below(uint64_t a, uint64_t b) { return of(a) < of(b); }
uint64_t number(int32_t x) { return bits(x); }
