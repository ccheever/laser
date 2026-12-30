// turns LIBRARY: allowed calls with as many turns as make a counter of 8 or 16 bits go round, and few and none. Each in a child that has 6 s.
// p and q end at a page that nobody may touch. It says what breaks first, and ends with 1 then.
#include <dlfcn.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
static int32_t (*set)(uint8_t *, const uint8_t *, uint32_t), (*pull)(uint8_t *, const uint8_t *, uint32_t, uint8_t *, uint32_t), (*dip)(uint8_t *, uint16_t);
static uint8_t *room(size_t n) {
    size_t page = (size_t)sysconf(_SC_PAGESIZE), size = (n + page - 1) / page * page;
    uint8_t *m = mmap(0, size + page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    mprotect(m + size, page, PROT_NONE);
    return m + size - n;
}
static int broken(const char *what, unsigned n, int st) {
    if (!WIFSIGNALED(st)) return 0;
    int s = WTERMSIG(st);
    printf("%s in: %s, %u\n", s == SIGALRM ? "(c) no end after 6 s" : s == SIGABRT || s == SIGTRAP ? "(b) stopped" : "(a) outside", what, n);
    return 1;
}
#define TRY(WHAT, N, ...) do { fflush(stdout); if (!fork()) { fclose(stderr); alarm(6); __VA_ARGS__; _exit(0); } int st; wait(&st); if (broken(WHAT, N, st)) return 1; } while (0)
int main(int argc, char **argv) {
    (void)argc;
    void *h = dlopen(argv[1], RTLD_NOW);
    set = dlsym(h, "ds_set"), pull = dlsym(h, "ds_pull"), dip = dlsym(h, "ds_dip");
    static const unsigned many[] = {0, 1, 2, 3, 255, 256, 257, 511, 65535, 65536, 65537, 131073};
    for (int i = 0; i < 12; i++) {
        unsigned n = many[i];
        TRY("triples", n, set(room(96), room(3 * n), 3 * n));
        if (n < 65536) TRY("empty strips", n, uint8_t *p = room(2 + 9 * n); p[0] = (uint8_t)n; p[1] = (uint8_t)(n >> 8); pull(room(96), p, 2 + 9 * n, room(0), 0));
        TRY("bytes in a strip", n, uint8_t *p = room(11 + n); p[0] = 1; memcpy(p + 7, &n, 4); pull(room(96), p, 11 + n, room(n), n));
    }
    for (unsigned hops = 0; hops < 8; hops++)
        for (unsigned mask = 0; mask < 65536; mask = mask ? 4 * mask + 3 : 1)
            TRY("hops, then a dip", hops, uint8_t *s = room(96); for (int i = 0; i < 16; i++) s[2 * i + 1] = (uint8_t)hops; s[32] = 1; s[34] = 0; dip(s, (uint16_t)mask); dip(s, (uint16_t)mask));
    printf("nothing\n");
    return 0;
}
