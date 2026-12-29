// Every length from 0 to 200, once with its end and once with its beginning at a page that nobody may read.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
uint32_t count_any(const uint8_t *, uint32_t, uint8_t), count_lines(const uint8_t *, uint32_t), count_unmasked(const uint8_t *, uint32_t, uint8_t);
int main(void) {
    size_t page = getpagesize(); uint8_t *all = mmap(0, 3 * page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0), *mid = all + page;
    mprotect(all, page, PROT_NONE); mprotect(mid + page, page, PROT_NONE);
    uint64_t runs = 0, wrong = 0, extra = 0;
    for (int round = 0; round < 200; round++) for (uint32_t n = 0; n <= 200; n++) for (int end = 0; end < 2; end++) {
        uint8_t *p = end ? mid + page - n : mid;
        for (uint32_t i = 0; i < n; i++) p[i] = "\0\nA"[rand() % 3];
        if (round == 0 && n) p[n - 1] = 0;                                  // a zero that belongs to the text
        uint32_t z = 0, l = 0; for (uint32_t i = 0; i < n; i++) z += !p[i], l += p[i] == '\n';
        wrong += count_any(p, n, 0) != z; wrong += count_any(p, n, '\n') != l; wrong += count_lines(p, n) != l;
        extra += count_unmasked(p, n, 0) - z; runs += 3;
    }
    uint8_t a[1] = {65}; printf("%llu runs, %llu wrong; [65] unmasked: %u zeros, %u lines, masked: %u zeros; zeros too many in all: %llu\n", runs, wrong, count_unmasked(a, 1, 0), count_unmasked(a, 1, 10), count_any(a, 1, 0), extra);
}
