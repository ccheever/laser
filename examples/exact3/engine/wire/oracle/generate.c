#include "generator.h"
#include <stdio.h>
#include <stdlib.h>

// The ABI has u32 lengths even when size_t is wider.
static uint32_t bounded(uint64_t n) {
  return n > UINT32_MAX ? UINT32_MAX : (uint32_t)n;
}

static int emit(const uint8_t *table, uint32_t n) {
  uint32_t words = bounded(16 * ((uint64_t)n + 2));
  uint32_t *events = malloc(sizeof *events * words);
  uint8_t *text = malloc(n);
  uint64_t *order = malloc(sizeof *order * n);
  uint32_t capacity = bounded(65536 + (uint64_t)n * 16);
  uint8_t *out = malloc(capacity);
  int status = 1;
  if (!events || !text || !order || !out) goto done;

  for (uint32_t mode = 0; mode < 2; mode++) {
    uint32_t count;
    for (;;) {
      status = 2;
      if (laser_wire_generate_with((LaserSliceU8){table, n}, mode,
            (LaserMutSliceU32){events, words}, (LaserMutSliceU8){text, n},
            (LaserMutSliceU64){order, n}, (LaserMutSliceU8){out, capacity},
            &count)) goto done;
      if (count) break;
      // Zero publishes no bytes. Retry with more space up to the ABI limit.
      if (capacity == UINT32_MAX) goto done;
      capacity = bounded((uint64_t)capacity * 2);
      uint8_t *next = realloc(out, capacity);
      if (!next) goto done;
      out = next;
    }
    FILE *f = fopen(mode ? "wire.mjs" : "schema.lsrk", "wb");
    status = 3;
    if (!f) goto done;
    size_t written = fwrite(out, 1, count, f);
    if (fclose(f) || written != count) goto done;
  }
  status = 0;
done:
  free(out);
  free(order);
  free(text);
  free(events);
  return status;
}

int main(void) {
  uint32_t used = 0, capacity = 16384;
  uint8_t *table = malloc(capacity);
  if (!table) return 1;
  int status = 1;
  for (;;) {
    used += fread(table + used, 1, capacity - used, stdin);
    if (ferror(stdin)) break;
    int c = fgetc(stdin);
    if (c == EOF) {
      if (!ferror(stdin) && used) status = emit(table, used);
      break;
    }
    if (used == UINT32_MAX) break;
    if (used == capacity) {
      capacity = bounded((uint64_t)capacity * 2);
      uint8_t *next = realloc(table, capacity);
      if (!next) break;
      table = next;
    }
    table[used++] = (uint8_t)c;
  }
  free(table);
  return status;
}
