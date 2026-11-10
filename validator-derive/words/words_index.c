// [inferred] Runs the unverified index-only stage-1 words (`json_stage1_index`
// in showcase/json/proto/stage1.s) on cases written by `derive-diff --dump`:
// each case is a little-endian u32 length and its bytes. Prints one line per
// case: `-` for refusal, else the positions separated by commas. The source
// gets 64 readable padding bytes of 0xff, as the shared call boundary allows.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

size_t json_stage1_index(const uint8_t *, size_t, uint32_t *, uint64_t *);

int main(int argc, char **argv) {
  if (argc != 2) { fprintf(stderr, "usage: words-index CASES\n"); return 2; }
  FILE *f = fopen(argv[1], "rb");
  if (!f) { perror(argv[1]); return 2; }
  uint8_t header[4];
  while (fread(header, 1, 4, f) == 4) {
    size_t n = header[0] | header[1] << 8 | header[2] << 16 | (size_t)header[3] << 24;
    uint8_t *src = malloc(n + 64);
    uint32_t *index = malloc((n + 1) * sizeof *index);
    if (!src || !index || fread(src, 1, n, f) != n) { fprintf(stderr, "short read\n"); return 2; }
    memset(src + n, 0xff, 64);
    size_t count = json_stage1_index(src, n, index, NULL);
    if (count == SIZE_MAX) {
      puts("-");
    } else {
      if (index[count] != n) { fprintf(stderr, "sentinel mismatch\n"); return 1; }
      for (size_t i = 0; i < count; i++) printf(i ? ",%u" : "%u", index[i]);
      putchar('\n');
    }
    free(src);
    free(index);
  }
  return 0;
}
