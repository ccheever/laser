#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
typedef uint64_t U64;
typedef uint32_t U;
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
static U seed = 12345;
static U gen(void) {
  seed ^= seed << 13;
  seed ^= seed >> 17;
  seed ^= seed << 5;
  return seed;
}
#define N 128
static U in[4100 * N], buf[4100];
typedef struct {
  Read first, second;
  U limit1, limit2, x[8];
} Run;
static Run runs[N];
static void prep(U n, U mode) {
  for (U k = 0; k < N; k++) {
    U f = n / 3 + (k % 2);
    U *a = in + k * (n + 3) + (k % 4);
    Run *r = runs + k;
    U end[4096], w = 0;
    for (U i = 0; i < n; i++) {
      a[i] = gen() % 4 == 0 ? 0 : gen() % 90;
      end[i] = w += a[i];
    }
    U how = mode == 3 ? k % 3 : mode;
    U stop = how == 1 ? n - 2 : how == 2 ? f + 1 : n;
    r->first = (Read){a, f};
    r->second = (Read){a + f, n - f};
    r->limit1 = end[f - 1] + (gen() % 5);
    r->limit2 = end[stop - 1];
    if (stop < n && a[stop] == 0)
      a[stop] = 1;
    for (U j = 0; j < 8; j++) {
      U count = j == 0 ? f : stop;
      r->x[j] = j == 2   ? UINT32_MAX
                : j == 1 ? 0
                : j % 2  ? end[gen() % count]
                         : gen() % (end[count - 1] + 1);
    }
  }
}
// One iteration starts from used zero, reuses the entire output buffer
// and charges all fit/hit ABI calls. An output checksum keeps the work live.
static __attribute__((noinline)) double bench(U n, U it, Fit *fit, Hit *hit,
                                              U fit_only, U64 *checksum) {
  U64 t = clock_gettime_nsec_np(CLOCK_UPTIME_RAW), sum = 0;
  Edit line = {buf, n};
  Read source = {buf, n};
  for (U i = 0; i < it; i++) {
    Run *r = runs + (i % N);
    U64 packed;
    U res;
    fit(r->first, line, 0, r->limit1, &packed);
    if (!fit_only) {
      hit(source, (U)(packed >> 32), r->x[0], &res);
      sum += res;
    }
    fit(r->second, line, (U)(packed >> 32), r->limit2, &packed);
    sum += packed;
    if (!fit_only)
      for (U j = 1; j < 8; j++) {
        hit(source, (U)(packed >> 32), r->x[j], &res);
        sum += res;
      }
  }
  *checksum = sum;
  return (double)(clock_gettime_nsec_np(CLOCK_UPTIME_RAW) - t) / it;
}

int main(void) {
  unsigned sizes[] = {17, 257, 4096};
  puts("length,stop,work,comparison,pair,iters,first,first_column_ns,second_"
       "column_ns");
  for (U i = 0; i < 3; i++)
    for (U k = 0; k < 4; k++) {
      U n = sizes[i];
      prep(n, k);
      const char *shape = (const char *[]){"full", "late", "early", "mix"}[k];
      for (U m = 0; m < 2; m++)
        for (U noise = 0; noise <= (k == 3); noise++) {
          U it = N * (n <= 64 ? 256 : n <= 1024 ? 96 : 16);
          for (U p = 0; p <= 20; p++) {
            double data[2];
            U64 sums[2];
            for (U o = 0; o < 2; o++) {
              U e = (p + o) % 2;
              U gale = e && !noise;
              data[e] = bench(n, it, gale ? gale_fit : rain_fit,
                              gale ? gale_hit : rain_hit, m, &sums[e]);
            }
            assert(sums[0] == sums[1]);
            if (p > 0)
              printf("%u,%s,%s,%s,%u,%u,%s,%.5f,%.5f\n", n, shape,
                     m ? "fit" : "integrated",
                     noise ? "rain-rain" : "rain-gale", p, it,
                     p % 2 ? "second" : "first", data[0], data[1]);
          }
        }
    }
}
