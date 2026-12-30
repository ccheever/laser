// @ref LLP 0068.037.000.001#admission — check both ends of a page and the C interface.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

#include "reader.h"
extern unsigned long long surrendered;
static size_t scans, documents;

static void check(uint8_t *p, unsigned n, unsigned s) {
    unsigned i = s > n ? n : s;
    while (i < n && p[i] >= 32 && p[i] != 34 && p[i] != 92) ++i;
    assert(probe(p, n, s) == i);
    ++scans;
}

static void parse(uint8_t *p, unsigned n, int ok) {
    Doc d = {0}, empty = {0};
    assert((json_parse(&d, p, n) == 0) == ok);
    json_end(&d);
    assert(!memcmp(&d, &empty, sizeof d));
    ++documents;
}

int main(void) {
    size_t page = sysconf(_SC_PAGESIZE);
    uint8_t *guard = mmap(NULL, 3 * page, PROT_NONE, MAP_ANON | MAP_PRIVATE, -1, 0);
    assert(guard != MAP_FAILED && !mprotect(guard + page, page, PROT_READ | PROT_WRITE));
    for (unsigned n = 0; n <= 83; ++n) {
        for (int side = 0; side < 3; ++side) {
            uint8_t *p = side == 0 ? guard + page : side == 1 ? guard + 2 * page - n : malloc(n ? n : 1);
            assert(p);
            memset(p, 'a', n);
            for (unsigned start = 0; start <= n + 1; ++start) check(p, n, start);
            for (unsigned k = 0; k < n; ++k) {
                for (unsigned b = 0; b < 256; ++b) {
                    p[k] = b;
                    check(p, n, 0);
                    check(p, n, k);
                    check(p, n, k + 1);
                }
                p[k] = 'a';
            }
            if (n) {
                p[0] = '!';
                if (n > 1) p[n - 1] = '\\';
                if (n > 2) p[n - 2] = '"';
                check(p, n, 0);
            }
            if (n >= 4) {
                memset(p, 'a', n);
                p[0] = p[n - 1] = '"';
                parse(p, n, 1);
                p[n - 2] = 31;
                parse(p, n, 0);
                p[n - 2] = '\\';
                parse(p, n, 0);
                p[n - 3] = '\\';
                parse(p, n, 1);
                p[1] = 255;
                parse(p, n, 0);
            }
            if (side == 2) free(p);
        }
    }
    assert(!munmap(guard, 3 * page));
    printf("%zu %zu %llu\n", scans, documents, surrendered);
}
