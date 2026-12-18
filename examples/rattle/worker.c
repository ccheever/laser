// @ref LLP 0050.001.002#price-the-same-boundary
// Called only on an immutable typed Graph after Rust has established
// geometry (or built it) and checked sizes. Edits are separate vectors.
#include <stddef.h>
#include <stdint.h>

uint64_t worker(size_t n, const uint32_t *rows, const uint32_t *edges,
                const uint64_t *defs, const uint64_t *uses,
                uint64_t *restrict incoming, uint64_t *restrict after,
                uint64_t limit) {
  if (limit == UINT64_MAX)
    return UINT64_MAX;
  uint64_t used = 0;
  for (size_t j = 0; j < n; j++)
    used |= incoming[j] | after[j];
  if (used)
    return UINT64_MAX;

  for (uint64_t pass = 1; pass <= limit; pass++) {
    uint64_t changed = 0, dirty = 0, next[4] = {0};
    for (size_t end = n; end; end -= 4) {
      const size_t i = end - 4;
      const uint32_t a = rows[i], b = rows[i + 1];
      const uint32_t lo = rows[i + 2], hi = rows[i + 3];
      const int adjacent = a == end && b == UINT32_MAX && lo == hi;
      if (pass > 1 && adjacent && !dirty)
        continue;

      uint64_t v[4];
      for (size_t k = 0; k < 4; k++) {
        uint64_t x =
            adjacent ? next[k] : (a == UINT32_MAX ? 0 : incoming[a + k]);
        if (b != UINT32_MAX)
          x |= incoming[b + k];
        v[k] = x & ~defs[i + k];
      }
      for (size_t e = lo; e < hi; e += 2) {
        const uint32_t h = edges[e], r = edges[e + 1];
        for (size_t k = 0; k < 4; k++) {
          uint64_t x = incoming[h + k];
          if (r / 64 == k)
            x &= ~(UINT64_C(1) << (r % 64));
          v[k] |= x;
        }
      }
      dirty = 0;
      if (pass > 1)
        for (size_t k = 0; k < 4; k++)
          dirty |= v[k] ^ after[i + k];
      if (pass == 1 || dirty) {
        for (size_t k = 0; k < 4; k++) {
          next[k] = v[k] | uses[i + k];
          incoming[i + k] = next[k];
          after[i + k] = v[k];
          changed |= pass == 1 ? next[k] : dirty;
        }
      }
    }
    if (!changed)
      return pass;
  }
  return 0;
}
