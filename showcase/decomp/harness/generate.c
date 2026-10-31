// [inferred] Offline block generator, linked to the archive-verified reference library.
#include "lz4.h"
#include "lz4hc.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void word(FILE *f, uint32_t x) {
  unsigned char b[4] = {x, x >> 8, x >> 16, x >> 24};
  if (fwrite(b, 1, 4, f) != 4) abort();
}
int main(int argc, char **argv) {
  if (argc != 5) return 2;
  FILE *in = fopen(argv[1], "rb"), *out = fopen(argv[2], "wb");
  if (!in || !out || fseek(in, 0, SEEK_END)) return 3;
  long size = ftell(in);
  if (size < 0 || size > 1073741824 || fseek(in, 0, SEEK_SET)) return 4;
  int block = atoi(argv[3]);
  if (block == 0) block = size > 0 ? (int)size : 1;
  if (block < 1 || block > 1073741824) return 5;
  char *raw = malloc(block), *compressed = malloc(LZ4_compressBound(block));
  if (!raw || !compressed) return 6;
  fwrite("L4S0", 1, 4, out);
  word(out, size ? (size + block - 1) / block : 1);
  long remaining = size;
  do {
    int n = remaining < block ? (int)remaining : block;
    if (fread(raw, 1, n, in) != (size_t)n) return 7;
    int c = strcmp(argv[4], "hc9") == 0
      ? LZ4_compress_HC(raw, compressed, n, LZ4_compressBound(n), 9)
      : LZ4_compress_default(raw, compressed, n, LZ4_compressBound(n));
    if (c <= 0) return 8;
    word(out, c); word(out, n);
    if (fwrite(compressed, 1, c, out) != (size_t)c) return 9;
    remaining -= n;
  } while (remaining);
  free(raw); free(compressed);
  return fclose(in) || fclose(out);
}
