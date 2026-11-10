#define _DARWIN_C_SOURCE
#define main benchmark_main
#include "inflate.c"
#undef main
#include <sys/mman.h>

struct region { uint8_t *base, *data; size_t length, accessible; };
static struct region guarded(size_t n, bool at_end) {
    size_t page = (size_t)sysconf(_SC_PAGESIZE);
    size_t accessible = ((n + page - 1) / page + 1) * page;
    size_t length = accessible + 2 * page;
    uint8_t *base = mmap(NULL, length, PROT_NONE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (base == MAP_FAILED || mprotect(base + page, accessible, PROT_READ | PROT_WRITE)) die("mmap/mprotect");
    memset(base + page, 0xA5, accessible);
    return (struct region){base, at_end ? base + page + accessible - n : base + page, length, accessible};
}
int main(int argc, char **argv) {
    if (argc != 3) return 1;
    struct input input = load(argv[1]), expected = load(argv[2]);
    unsigned checks = 0;
    for (unsigned side = 0; side < 2; ++side) {
        struct region src = guarded(input.size, side), dst = guarded(expected.size, side);
        memcpy(src.data, input.data, input.size);
        size_t page = (size_t)sysconf(_SC_PAGESIZE);
        if (mprotect(src.base + page, src.accessible, PROT_READ)) die("read-only source");
        struct decoder d = { .ld = libdeflate_alloc_decompressor(), .zs = {0} };
        if (!d.ld || inflateInit(&d.zs) != Z_OK) die("decoder init");
        for (unsigned arm = 0; arm < ARM_COUNT; ++arm) {
            memset(dst.base + page, 0xA5, dst.accessible);
            intptr_t result = decode(&d, arm, (struct input){src.data, input.size}, dst.data, expected.size);
            if (result != (intptr_t)expected.size || memcmp(dst.data, expected.data, expected.size)) {
                fprintf(stderr, "guarded mismatch %s %td\n", names[arm], result); return 2;
            }
            for (uint8_t *p = dst.base + page; p < dst.base + page + dst.accessible; ++p)
                if ((p < dst.data || p >= dst.data + expected.size) && *p != 0xA5) die("guarded output canary");
            ++checks;
        }
        inflateEnd(&d.zs); libdeflate_free_decompressor(d.ld);
        munmap(src.base, src.length); munmap(dst.base, dst.length);
    }
    printf("{\"guarded_calls\":%u,\"ok\":true}\n", checks);
    free(input.data); free(expected.data);
    return 0;
}
