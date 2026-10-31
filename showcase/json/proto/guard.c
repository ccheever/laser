// [inferred] Guard-page executions test tight input/index/destination bounds.
// They are finite checks, not memory-safety proofs. No input is writable.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
extern size_t json_stage1(const uint8_t *, size_t, uint32_t *, uint64_t *);
extern size_t json_stage1_index(const uint8_t *, size_t, uint32_t *, uint64_t *);
extern _Bool utf8_validate(const uint8_t *, size_t);
extern size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);
struct region { uint8_t *base, *ptr; size_t size, writable; };
static struct region region(size_t n) {
  size_t page = (size_t)sysconf(_SC_PAGESIZE);
  size_t writable = (n + page - 1) / page * page;
  size_t size = writable + page;
  uint8_t *base = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
  assert(base != MAP_FAILED);
  assert(!mprotect(base + writable, page, PROT_NONE));
  return (struct region){base, base + writable - n, size, writable};
}
static void release(struct region r) { assert(!munmap(r.base, r.size)); }
int main(void) {
  size_t calls = 0;
  for (size_t n = 0; n <= 8192; ++n) {
    struct region src = region(n + 64), idx = region(4 * (n + 1));
    for (size_t mode = 0; mode < 4; ++mode) {
      assert(!mprotect(src.base, src.writable, PROT_READ | PROT_WRITE));
      memset(src.ptr, 'a', n);
      memset(src.ptr + n, 255, 64);
      if (mode == 0) for (size_t i = 0; i < n; ++i) src.ptr[i] = "[]"[i % 2];
      if (mode >= 2 && n >= 2) { src.ptr[0] = '"'; src.ptr[n-1] = '"'; }
      if (mode == 3 && n >= 3) src.ptr[n / 2] = 1;
      assert(!mprotect(src.base, src.writable, PROT_READ));
      size_t count = json_stage1(src.ptr, n, (uint32_t *)idx.ptr, NULL);
      size_t other = utf8_validate(src.ptr, n) ? json_stage1_index(src.ptr, n, (uint32_t *)idx.ptr, NULL) : SIZE_MAX;
      assert(count == other);
      if (mode == 0) assert(count == (n ? n : SIZE_MAX));
      if (count != SIZE_MAX) assert(((uint32_t *)idx.ptr)[count] == n);
      calls += 2;
    }
    // Tight destination ends exactly 64 bytes after the decoded prefix.
    assert(!mprotect(src.base, src.writable, PROT_READ | PROT_WRITE));
    memset(src.ptr, 'x', n + 64);
    src.ptr[n] = '"';
    assert(!mprotect(src.base, src.writable, PROT_READ));
    struct region dst = region(n + 64);
    size_t pos = json_string_scan(src.ptr, 0, n + 1, dst.ptr);
    assert(pos == n && !memcmp(src.ptr, dst.ptr, n));
    calls++;
    release(dst); release(idx); release(src);
  }
  printf("guard pages: %zu calls passed, lengths 0..8192, read-only input, tight n+1 index and decoded+64 destination\n", calls);
}
