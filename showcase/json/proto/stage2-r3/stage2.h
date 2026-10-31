// [inferred] Diagnostic decimal boundary; see STAGE2-R3.md for the span relation.
#ifndef JSON_STAGE2_R3_H
#define JSON_STAGE2_R3_H
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
struct json_r3_float {
  uint64_t significand;
  uint64_t span;                 // low32=start, high32=end (exclusive)
  int32_t exponent;              // saturated explicit exponent - fraction + omitted
  uint32_t target_flags;         // payload word index << 2 | truncated << 1 | sign
};
struct json_r3_leaf_call { size_t pos, limit, offset; };
struct json_r3_counts {
  size_t tape, strings, floats;
#ifdef JSON_R3_TRACE
  struct json_r3_leaf_call *trace;
  size_t calls;
#endif
};
#ifdef __cplusplus
extern "C" {
#endif
bool json_stage2_r3(const uint8_t *, size_t, const uint32_t *, size_t,
                   uint64_t *, uint8_t *, uint8_t *, struct json_r3_float *,
                   struct json_r3_counts *);
void json_r3_convert(const uint8_t *, const struct json_r3_float *, size_t, uint64_t *);
#ifdef __cplusplus
}
#endif
#endif
