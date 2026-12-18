#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
typedef uint32_t U;
typedef uint64_t U64;
typedef struct {
  const U *ptr;
  U len;
} Read;
typedef struct {
  U *ptr;
  U len;
} Edit;
typedef U Fit(Read, Edit, U, U, U64 *);
typedef U Hit(Read, U, U, U *);
extern Fit rain_fit, gale_fit;
extern Hit rain_hit, gale_hit;
static U state;
static U rnd(void) {
  state ^= state << 13;
  state ^= state >> 17;
  state ^= state << 5;
  return state;
}
#define M (1u << 20)
static U gold[M + 1], copy[M + 1], in[M + 1], line[M + 1];
static U64 checks;
static U solve(Read r, U n, U x) {
  U i = 0;
  while (i < n && r.ptr[i] <= x)
    ++i;
  return i;
}
static void query(Hit *hit, Read r, U n, U x, U answer) {
  U result = ~answer;
  assert(hit(r, n, x, &result) == 0);
  assert(result == answer);
  ++checks;
}
static U append(Fit *fit, Hit *hit, Read r, Edit e, U used, U limit) {
  // This oracle models mathematical width with u64, and also checks the
  // entire declared physical representation for both controls.
  U64 expected = UINT64_MAX;
  U n = used;
  if (r.len)
    memcpy(copy, r.ptr, r.len * sizeof(U));
  if (e.len)
    memcpy(gold, e.ptr, e.len * sizeof(U));
  if (used <= e.len && e.len <= M) {
    U64 width = n ? gold[n - 1] : 0;
    for (U j = 0; j < r.len && n < e.len; j++) {
      if (width + r.ptr[j] > limit)
        break;
      width += r.ptr[j];
      gold[n++] = (U)width;
    }
    expected = ((U64)n << 32) | width;
  }
  U64 result = ~expected;
  assert(fit(r, e, used, limit, &result) == 0);
  assert(result == expected);
  ++checks;
  Read view = {e.ptr, e.len};
  if (expected == UINT64_MAX) {
    query(hit, view, used, rnd(), UINT32_MAX);
  } else {
    U probes[] = {0,           UINT32_MAX,
                  (U)expected, (U)expected - 1,
                  rnd(),       n ? gold[rnd() % n] : 0};
    for (U i = 0; i < 6; i++)
      query(hit, view, n, probes[i], solve((Read){gold, e.len}, n, probes[i]));
  }
  if (e.len)
    assert(memcmp(gold, e.ptr, e.len * sizeof(U)) == 0);
  if (r.len)
    assert(memcmp(copy, r.ptr, r.len * sizeof(U)) == 0);
  return n;
}
static void edges(Fit *fit, Hit *hit) {
  append(fit, hit, (Read){NULL, 0}, (Edit){NULL, 0}, 0, 0);
  append(fit, hit, (Read){NULL, 0}, (Edit){NULL, 0}, 1, UINT32_MAX);
  append(fit, hit, (Read){in, M + 1}, (Edit){line, M + 1}, 0, UINT32_MAX);
  append(fit, hit, (Read){in, M + 1}, (Edit){line, M}, UINT32_MAX, 0);
  for (U i = 0; i < M + 1; i++)
    in[i] = i % 3;
  append(fit, hit, (Read){in, M + 1}, (Edit){line, M}, 0, UINT32_MAX);
  append(fit, hit, (Read){NULL, 0}, (Edit){line, M}, M, 0);
  append(fit, hit, (Read){in, M + 1}, (Edit){line, M}, M - 1, UINT32_MAX);
  append(fit, hit, (Read){in, M + 1}, (Edit){line, M}, 1, 7);
  memset(in, 0, 256 * sizeof(U));
  for (U i = 0; i < 128; i++) {
    in[i] = UINT32_MAX;
    in[128] = 1;
    append(fit, hit, (Read){in, 253}, (Edit){line, 256}, 0, UINT32_MAX);
    append(fit, hit, (Read){in, 253}, (Edit){line, 256}, 0, UINT32_MAX - 1);
    append(fit, hit, (Read){in, 253}, (Edit){line, 256}, 0, 0);
    in[i] = 0;
  }
  // Force discarded blocks whose low 32 bits fit but mathematical sum
  // is too large, and many neighboring ties at the largest width.
  for (U i = 0; i < 192; i++)
    in[i] = UINT32_MAX;
  append(fit, hit, (Read){in, 192}, (Edit){line, 256}, 0, UINT32_MAX);
  for (U shift = 0; shift < 48; ++shift) {
    for (U i = 0; i < 192; i++)
      in[i] = 0;
    in[shift] = 0x80000000u;
    in[shift + 1] = 0x80000000u;
    append(fit, hit, (Read){in, 192}, (Edit){line, 256}, 0, UINT32_MAX);
    in[shift + 1]--;
    append(fit, hit, (Read){in, 192}, (Edit){line, 256}, 0, UINT32_MAX);
    append(fit, hit, (Read){in + 128, 64}, (Edit){line, 256}, 192,
           UINT32_MAX - 1);
    append(fit, hit, (Read){in + 128, 64}, (Edit){line, 256}, 192, UINT32_MAX);
  }
  for (U n = 0; n <= 513; n++) {
    for (U j = 0; j < n; j++)
      line[j] = j + 1;
    for (U x = 0; x < n + 2; x++)
      query(hit, (Read){line, n}, n, x, x < n ? x : n);
    for (U j = 0; j < n; j++)
      line[j] = (j >> 1) * 7;
    for (U x = 0; x <= n * 4; x++)
      query(hit, (Read){line, n}, n, x, solve((Read){line, n}, n, x));
  }
}
static void guarded(Fit *fit, Hit *hit) {
  // Align each end against PROT_NONE, then repeat from each start.
  size_t page = sysconf(_SC_PAGESIZE);
  char *guard = mmap(NULL, page * 5, PROT_NONE, MAP_ANON | MAP_PRIVATE, -1, 0);
  assert(guard != MAP_FAILED);
  assert(mprotect(guard + page, page, PROT_READ | PROT_WRITE) == 0);
  assert(mprotect(guard + 3 * page, page, PROT_READ | PROT_WRITE) == 0);
  for (U n = 1; n <= 192; n++)
    for (U mode = 0; mode < 4; mode++) {
      U len = mode & 2 ? n + 2 : n;
      U *a = (U *)(guard + page + ((mode & 1) ? 0 : page - len * sizeof(U)));
      U *d = (U *)(guard + 3 * page + ((mode & 1) ? 0 : page - n * sizeof(U)));
      for (U i = 0; i < len; i++)
        a[i] = rnd() % 16;
      for (U i = 0; i < n; i++)
        d[i] = rnd();
      append(fit, hit, (Read){a, len}, (Edit){d, n}, 0, UINT32_MAX);
      append(fit, hit, (Read){a, len}, (Edit){d, n}, n / 3, n * 4);
    }
  // Keep the input read-only through a complete fit and both buffers
  // read-only during a hit on every possible length.
  U *a = (U *)(guard + page), *d = (U *)(guard + page * 3);
  U n = page / sizeof(U);
  for (U i = 0; i < n; ++i)
    a[i] = 1;
  assert(mprotect(guard + page, page, PROT_READ) == 0);
  append(fit, hit, (Read){a, n}, (Edit){d, n}, 0, UINT32_MAX);
  assert(mprotect(guard + page * 3, page, PROT_READ) == 0);
  for (U i = 0; i <= n; ++i) {
    query(hit, (Read){d, n}, i, i / 2, i / 2);
    query(hit, (Read){d, n}, i, i, i);
  }
  assert(munmap(guard, page * 5) == 0);
}
static void sequences(Fit *fit, Hit *hit) {
  for (U k = 0; k < 3500; k++) {
    U cap = k % 31 == 0 ? 4096 : rnd() % 530;
    U *words = line + k % 8;
    for (U j = 0; j < cap; j++)
      words[j] = rnd();
    U used = 0;
    for (U round = 0; round < 22; round++) {
      if (used && (rnd() % 4 == 0))
        used = rnd() % (used + 1);
      U len = rnd() % (cap + 25);
      U *adv = in + (rnd() % 8);
      for (U j = 0; j < len; j++) {
        U v = rnd();
        adv[j] = v % 6 == 0     ? 0
                 : v % 200 == 0 ? UINT32_MAX
                 : v % 97 == 0  ? rnd()
                                : rnd() % 4096;
      }
      U width = used ? words[used - 1] : 0;
      U limits[] = {UINT32_MAX,           width, width - 1, width + 1, rnd(), 0,
                    width + rnd() % 16384};
      U goal = limits[rnd() % 7];
      used = append(fit, hit, (Read){adv, len}, (Edit){words, cap}, used, goal);
    }
  }
}
static void run(Fit *fit, Hit *hit, const char *name) {
  checks = 0;
  state = 0xb00b1e;
  edges(fit, hit);
  guarded(fit, hit);
  sequences(fit, hit);
  printf("%s passed %llu API checks\n", name, (unsigned long long)checks);
}
int main(void) {
  run(rain_fit, rain_hit, "rain");
  run(gale_fit, gale_hit, "gale");
}
