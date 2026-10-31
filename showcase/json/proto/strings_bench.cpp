// [inferred] Same fixed call boundary and copy workload for words, the pinned
// simdjson escaping::copy_and_find (16-byte control-aware form), and scalar.
#include "simdjson.h"
#include <algorithm>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
extern "C" size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);
using Scan = size_t (*)(const uint8_t *, size_t, size_t, uint8_t *);

__attribute__((noinline)) static size_t incumbent(const uint8_t *src, size_t pos, size_t limit, uint8_t *dst) {
  while (pos < limit) {
    auto result = simdjson::arm64::escaping::copy_and_find(src + pos, dst);
    if (result.has_escape()) return std::min(pos + size_t(result.escape_index()), limit);
    pos += 16;
    dst += 16;
  }
  return limit;
}
__attribute__((noinline)) static size_t scalar(const uint8_t *src, size_t pos, size_t limit, uint8_t *dst) {
  while (pos < limit) {
    uint8_t b = src[pos];
    if (b < 32 || b == '"' || b == '\\') return pos;
    *dst++ = b;
    ++pos;
  }
  return limit;
}
static double sample(Scan f, const uint8_t *src, size_t n, uint8_t *dst, size_t batch) {
  auto start = std::chrono::steady_clock::now();
  size_t result = 0;
  for (size_t i = 0; i < batch; ++i) {
    asm volatile("" : : "r"(src), "r"(dst) : "memory");
    result = f(src, 0, n + 1, dst);
    asm volatile("" : : "r"(result) : "memory");
  }
  if (result != n) std::abort();
  return std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - start).count() / batch;
}
int main(int argc, char **argv) {
  size_t rounds = argc == 2 ? std::strtoul(argv[1], nullptr, 10) : 9;
  Scan arms[] = {json_string_scan, incumbent, scalar};
  const char *names[] = {"words", "simdjson-copy_and_find", "scalar"};
  for (size_t n : {0, 1, 7, 15, 16, 31, 63, 64, 127, 256, 4096, 65536}) {
    for (uint8_t stop : {uint8_t('"'), uint8_t('\\'), uint8_t(1)}) {
      std::vector<uint8_t> src(n + 65, 'a'), dst(n + 65, 0);
      src[n] = stop;
      for (size_t round = 0; round < rounds; ++round) {
        for (size_t j = 0; j < 3; ++j) {
          size_t arm = (round + j) % 3;
          size_t batch = 1;
          while (sample(arms[arm], src.data(), n, dst.data(), batch) * batch < 200000 && batch < (1u<<20)) batch *= 2;
          std::vector<double> samples;
          for (size_t i = 0; i < 9; ++i) samples.push_back(sample(arms[arm], src.data(), n, dst.data(), batch));
          std::sort(samples.begin(), samples.end());
          if (std::memcmp(src.data(), dst.data(), n)) std::abort();
          std::printf("{\"bytes\":%zu,\"stop\":%u,\"round\":%zu,\"arm\":\"%s\",\"ns\":%.4f,\"batch\":%zu}\n", n, unsigned(stop), round, names[arm], samples[4], batch);
        }
      }
    }
  }
}
