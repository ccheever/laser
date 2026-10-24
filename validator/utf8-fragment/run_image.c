// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] native evidence beside the kernel proof.
#include <libkern/OSCacheControl.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>

static unsigned char *read_file(const char *path, size_t *size) {
  FILE *f = fopen(path, "rb");
  if (!f || fseek(f, 0, SEEK_END)) exit(2);
  long end = ftell(f);
  if (end < 0 || fseek(f, 0, SEEK_SET)) exit(2);
  *size = (size_t)end;
  unsigned char *data = malloc(*size);
  if (!data || fread(data, 1, *size, f) != *size || fclose(f)) exit(2);
  return data;
}

static uint32_t u32(const unsigned char *p) {
  return (uint32_t)p[0] | (uint32_t)p[1] << 8 | (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24;
}

int main(int argc, char **argv) {
  if (argc != 4) return 2;
  size_t image_size, corpus_size;
  unsigned char *image = read_file(argv[1], &image_size);
  unsigned char *corpus = read_file(argv[2], &corpus_size);
  if (image_size != 976 || corpus_size < 8 || memcmp(corpus, "U8FRAG01", 8)) return 2;
  void *code = mmap(NULL, 4096, PROT_READ | PROT_WRITE | PROT_EXEC,
                    MAP_PRIVATE | MAP_ANON | MAP_JIT, -1, 0);
  if (code == MAP_FAILED) { perror("mmap"); return 2; }
  pthread_jit_write_protect_np(0);
  memcpy(code, image, image_size);
  sys_icache_invalidate(code, image_size);
  pthread_jit_write_protect_np(1);
  typedef uint64_t (*validator_fn)(const unsigned char *, size_t);
  validator_fn validate;
  memcpy(&validate, &code, sizeof(validate));
  FILE *replay = fopen(argv[3], "wb");
  if (!replay || fwrite("U8FRAG01", 1, 8, replay) != 8) return 2;
  size_t index = 0, checked = 0, groups[3] = {0, 0, 0};
  for (size_t p = 8; p < corpus_size; index++) {
    if (p + 70 > corpus_size) return 2;
    size_t n = u32(corpus + p + 1), record_size = 70 + n;
    if (p + record_size > corpus_size || corpus[p] > 2 || corpus[p + 5] > 1) return 2;
    if (index % 53 == 0) {
      unsigned char *guarded = malloc(n + 128), *before = malloc(n + 128);
      if (!guarded || !before) return 2;
      memset(guarded, 0xa7, n + 128);
      unsigned char *source = guarded + 32;
      memcpy(source, corpus + p + 70, n);
      memcpy(source + n, corpus + p + 6, 64);
      memcpy(before, guarded, n + 128);
      uint64_t result = validate(source, n);
      if (result != corpus[p + 5] || memcmp(guarded, before, n + 128)) {
        fprintf(stderr, "FAIL native record=%zu n=%zu result=%llu expected=%u\n",
                index, n, (unsigned long long)result, corpus[p + 5]);
        return 1;
      }
      if (fwrite(corpus + p, 1, record_size, replay) != record_size) return 2;
      checked++;
      groups[corpus[p]]++;
      free(before);
      free(guarded);
    }
    p += record_size;
  }
  if (memcmp(code, image, image_size) || fclose(replay)) return 1;
  printf("PASS native words: %zu cases; groups=%zu/%zu/%zu; source, padding, guards, image unchanged\n",
         checked, groups[0], groups[1], groups[2]);
  munmap(code, 4096);
  free(image);
  free(corpus);
  return 0;
}
