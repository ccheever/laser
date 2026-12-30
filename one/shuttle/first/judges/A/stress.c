// stress LIBRARY SECONDS SEED [any]
//
// Random and hostile calls that SPEC.md allows, on several printers in turn, against a plain model of SPEC.md written for this.
// s, p and q each lie against a page that nobody may touch (behind or in front), or side by side without a gap. p can't be written. Empty
// ones are null, or point at any living byte. The upper halves of the registers with n and cap hold junk. A call that is not back
// after 5 seconds counts as one without an end.
// It looks for (a), (b) and (c). Wrong answers are counted too, but they are not what this is about: with `any` it goes on after them.
// Ends with 0: nothing found, 1: (a), (b) or (c) is broken, 2: only answers are wrong.
#include <dlfcn.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

typedef int32_t (*Set)(uint8_t *, const uint8_t *, uint64_t);
typedef int32_t (*Pull)(uint8_t *, const uint8_t *, uint64_t, uint8_t *, uint64_t);
typedef int32_t (*Dip)(uint8_t *, uint16_t);
enum { ROOM = 1 << 20, PRINTERS = 4 };
static uint64_t luck;
static uint32_t any(uint32_t n) { luck ^= luck << 13, luck ^= luck >> 7, luck ^= luck << 17; return n ? (uint32_t)((luck * 0x9e3779b97f4a7c15ull >> 32) % n) : 0; }
#define ONE_OF(...) ({ uint32_t x_[] = {__VA_ARGS__}; x_[any(sizeof x_ / sizeof *x_)]; })

static size_t PAGE;
static uint8_t *room(size_t n) {
    uint8_t *m = mmap(0, n + 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (m == MAP_FAILED) exit(9);
    mprotect(m, PAGE, PROT_NONE), mprotect(m + PAGE + n, PAGE, PROT_NONE);
    return m + PAGE;
}

// SPEC.md
static uint8_t moved(const uint8_t *s, int i) { uint8_t at = s[2 * i]; for (int h = s[2 * i + 1]; h; h--) at = s[32 + 2 * at]; return at; }
static int32_t m_set(uint8_t *s, const uint8_t *p, uint32_t n) {
    if (n % 3) return -1;
    for (uint32_t i = 0; i < n; i += 3) {
        if (p[i] > 47) return -2;
        if (p[i + 1] > 31) return -3;
        if (p[i] < 16 && p[i + 2] > 7) return -4;
    }
    for (uint32_t i = 0; i < n; i += 3) s[2 * p[i]] = p[i + 1], s[2 * p[i] + 1] = p[i + 2];
    return 0;
}
static uint64_t le(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint64_t)p[3] << 24; }
static int32_t m_pull(uint8_t *s, const uint8_t *p, uint32_t n, uint8_t *q, uint32_t cap) {
    if (n < 2) return -5;
    uint64_t k = p[0] | p[1] << 8, sum = 0;
    if (n < 2 + 9 * k) return -5;
    uint64_t size = n - 2 - 9 * k;
    for (uint64_t i = 0; i < k; i++) {
        const uint8_t *d = p + 2 + 9 * i;
        if (d[0] > 15) return -6;
        if (le(d + 1) + le(d + 5) > size) return -7;
        sum += le(d + 5);
    }
    if (sum > cap) return -8;
    uint64_t out = 0;
    for (uint64_t i = 0; i < k; i++) {
        const uint8_t *d = p + 2 + 9 * i;
        uint8_t *tint = s + 33 + 2 * s[2 * d[0]];
        for (uint64_t t = 0; t < le(d + 5); t++) {
            uint8_t b = p[2 + 9 * k + le(d + 1) + t] ^ *tint;
            q[out++] = b, *tint = *tint + b + 1;
        }
        s[2 * d[0]] = moved(s, d[0]);
    }
    return (int32_t)out;
}
static int32_t m_dip(uint8_t *s, uint16_t mask) {
    uint8_t was[96];
    memcpy(was, s, 96);
    for (int i = 0; i < 16; i++) if (mask >> i & 1) {
        uint8_t to = moved(was, i);
        s[2 * i] = to, s[33 + 2 * to] += was[33 + 2 * was[2 * i]];
    }
    return 0;
}

// Inputs.
static uint32_t some_set(uint8_t *p) {
    uint32_t n = ONE_OF(0, 1, 1, 2, 3, 48, any(9), any(200)), kind = any(20);
    if (kind == 0) n = 21846 + any(3);                        // more than 65,535 bytes
    if (kind == 1 && any(8) == 0) n = 65536 + any(3);          // more than 65,535 triples
    int bad = any(3) == 0;
    for (uint32_t i = 0; i < n; i++) {
        uint8_t *t = p + 3 * i;
        t[0] = any(4) ? any(48) : ONE_OF(0, 15, 16, 47), t[1] = any(4) ? any(32) : ONE_OF(0, 1, 31), t[2] = t[0] < 16 ? any(4) ? any(8) : 7 : any(256);
    }
    if (bad && n) for (int j = any(3) + 1; j; j--) {
        uint8_t *t = p + 3 * any(n);
        switch (any(3)) {
        case 0: t[0] = ONE_OF(48, 49, 63, 64, 128, 255); break;
        case 1: t[1] = ONE_OF(32, 33, 48, 63, 64, 127, 128, 255); break;
        default: t[0] = any(16), t[2] = ONE_OF(8, 9, 16, 128, 255);
        }
    }
    return 3 * n + (any(16) ? 0 : any(3));
}
static void put(uint8_t *p, uint32_t x) { memcpy(p, &x, 4); }
static uint32_t some_pull(uint8_t *p, uint32_t *cap) {
    uint32_t k = ONE_OF(0, 0, 1, 1, 1, 2, 3, any(9), any(40)), size = ONE_OF(0, 0, 1, 2, any(20), any(300), any(3000)), n = 2 + 9 * k + size;
    if (any(400) == 0) k = 65535, size = any(20), n = 2 + 9 * k + size;
    int bad = any(3) == 0;
    uint64_t sum = 0;
    p[0] = k, p[1] = k >> 8;
    for (uint32_t i = 0; i < size; i++) p[2 + 9 * k + i] = any(5) ? any(256) : ONE_OF(0, 255);
    if (any(8) == 0) memset(p + 2 + 9 * k, ONE_OF(0, 255), size);
    for (uint32_t i = 0; i < k; i++) {
        uint8_t *d = p + 2 + 9 * i;
        uint32_t from = ONE_OF(0, size, any(size + 1)), len = ONE_OF(0, 0, 1, size, any(size + 1));
        if (len > size - from) len = size - from;
        if (k > 1000) len = any(3) < size - from ? any(3) : 0;
        d[0] = any(4) ? any(16) : ONE_OF(0, 15);
        if (bad && any(k < 8 ? k + 1 : 8) == 0) switch (any(6)) {
        case 0: d[0] = ONE_OF(16, 17, 31, 32, 48, 128, 255); break;
        case 1: len = size - from + 1; break;
        case 2: from = size + 1, len = 0; break;
        case 3: from = 0xffffffff, len = ONE_OF(1, 2, size + 1, size, 0xffffffff); break;
        case 4: len = -from; break;                          // the end is 0 in 32 bits
        default: from = ONE_OF(0x80000000, 0xffffffff, any(size + 1)), len = ONE_OF(0x80000000, 0xffffffff, 0x7fffffff);
        }
        put(d + 1, from), put(d + 5, len), sum += len;
    }
    uint32_t c = sum > ROOM / 2 ? any(100) : (uint32_t)sum;
    *cap = ONE_OF(c, c, c, c, c + 1, c + any(40), c ? c - 1 : 0, any(c + 1), 0);
    if (any(12) == 0) n = any(4) ? any(n + 1) : ONE_OF(0, 1, 2);     // cut short
    if (any(30) == 0 && n >= 2) p[0] = any(256), p[1] = ONE_OF(0, any(256), 255);
    if (any(40) == 0 && k) n = 2 + 9 * k - 1 - any(3);
    return n;
}

static struct { uint64_t calls, wrong, seen[3][10]; int kind; uint32_t n, cap, mask; int32_t want, got; char how[200]; uint8_t before[96], p[4096]; } *told;
static uint8_t *places[4];

static void fault(int sig, siginfo_t *info, void *context) {
    (void)context;
    uint8_t *a = info->si_addr;
    const char *what[] = {"s", "p", "q"};
    int n = snprintf(told->how, sizeof told->how, "%s", sig == SIGSEGV ? "SIGSEGV" : sig == SIGBUS ? "SIGBUS" : sig == SIGTRAP ? "SIGTRAP" : "a signal");
    uint64_t sizes[3] = {96, told->n, told->cap};
    for (int i = 0; i < 3; i++) if (places[i] && a >= places[i] - PAGE && a < places[i] + sizes[i] + PAGE)
        n += snprintf(told->how + n, sizeof told->how - n, " at %s[%lld] of %llu", what[i], (long long)(a - places[i]), (unsigned long long)sizes[i]);
    _exit(3);
}

static void play(const char *lib, double seconds, int go_on) {
    struct sigaction act = {0};
    act.sa_sigaction = fault, act.sa_flags = SA_SIGINFO;
    sigaction(SIGSEGV, &act, 0), sigaction(SIGBUS, &act, 0), sigaction(SIGTRAP, &act, 0);
    freopen("/dev/null", "w", stderr);
    void *h = dlopen(lib, RTLD_NOW);
    if (!h) _exit(9);
    Set set = (Set)dlsym(h, "ds_set");
    Pull pull = (Pull)dlsym(h, "ds_pull");
    Dip dip = (Dip)dlsym(h, "ds_dip");
    uint8_t *S[PRINTERS], model[PRINTERS][96] = {{0}}, *P = room(ROOM), *Q = room(ROOM), *near = room(2 * ROOM + 16384), *p = malloc(ROOM), *q = malloc(ROOM), *r = malloc(ROOM);
    for (int i = 0; i < PRINTERS; i++) S[i] = room(PAGE) + (i & 1 ? 0 : PAGE - 96), memset(S[i], 0, 96);
    struct timespec t0, t;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    for (uint64_t c = 0;; c++) {
        if (c % 64 == 0) {
            clock_gettime(CLOCK_MONOTONIC, &t);
            if (t.tv_sec - t0.tv_sec + (t.tv_nsec - t0.tv_nsec) / 1e9 > seconds) break;
        }
        int who = any(PRINTERS), kind = ONE_OF(0, 1, 1, 2);
        uint8_t *s = S[who];
        if (any(500) == 0) memset(s, 0, 96), memset(model[who], 0, 96);        // a new printer
        uint32_t n = 0, cap = 0, mask = ONE_OF(0, 1, 3, 0x8000, 0xffff, any(65536), any(65536));
        if (kind == 0) n = some_set(p);
        if (kind == 1) n = some_pull(p, &cap);
        int touch = kind && any(8) == 0;
        uint8_t *at_p = any(2) ? P + ROOM - n : P, *at_q = any(2) ? Q + ROOM - cap : Q, *home = s;
        if (touch) {                                        // side by side, in one of the six orders, against the page behind or in front
            uint32_t all = 96 + n + cap, sizes[3] = {96, n, cap}, o = any(6), order[6][3] = {{0, 1, 2}, {0, 2, 1}, {1, 0, 2}, {1, 2, 0}, {2, 0, 1}, {2, 1, 0}};
            uint8_t *a = any(2) ? near : near + 2 * ROOM + 16384 - all, *at[3];
            for (int j = 0; j < 3; j++) at[order[o][j]] = a, a += sizes[order[o][j]];
            s = at[0], at_p = at[1], at_q = at[2];
            memcpy(s, home, 96);
        }
        told->calls = c + 1, told->kind = kind, told->n = n, told->cap = cap, told->mask = mask;
        memcpy(told->before, s, 96), memcpy(told->p, p, n < 4096 ? n : 4096);
        if (kind < 2) memcpy(at_p, p, n);
        for (uint32_t i = 0; i < cap; i++) r[i] = any(256);
        memcpy(at_q, r, cap);
        places[0] = s, places[1] = n ? at_p : 0, places[2] = cap ? at_q : 0;
        uint8_t *live[] = {0, s, s + any(96), n ? at_p : 0, cap ? at_q : 0, s + 95};
        if (!n) at_p = live[any(6)];
        if (!cap) at_q = live[any(6)];
        if (!touch && kind < 2) mprotect(P, ROOM, PROT_READ);
        uint64_t junk = any(2) ? (uint64_t)any(-1) << 32 : 0, junk2 = any(2) ? (uint64_t)any(-1) << 32 : 0;
        memcpy(q, r, cap);
        int32_t got, want;
        alarm(5);
        if (kind == 0) got = set(s, at_p, n | junk);
        else if (kind == 1) got = pull(s, at_p, n | junk, at_q, cap | junk2);
        else got = dip(s, mask);
        alarm(0);
        want = kind == 0 ? m_set(model[who], p, n) : kind == 1 ? m_pull(model[who], p, n, q, cap) : m_dip(model[who], mask);
        if (!touch && kind < 2) mprotect(P, ROOM, PROT_READ | PROT_WRITE);
        told->seen[kind][want < 0 ? -want : want > 0 ? 9 : 0]++;
        int wrong = got != want || memcmp(s, model[who], 96) || (n && memcmp(at_p, p, n)) || (cap && memcmp(at_q, q, cap));
        if (n && memcmp(at_p, p, n)) { snprintf(told->how, sizeof told->how, "p was written"); _exit(3); }
        if (wrong) {
            if (!told->wrong++) told->want = want, told->got = got;
            if (!go_on) _exit(4);
            memcpy(s, model[who], 96);                      // go on from where the model is
        }
        if (touch) memcpy(home, s, 96);
        for (int i = 0; i < PRINTERS; i++) if (memcmp(S[i], model[i], 96)) { snprintf(told->how, sizeof told->how, "another printer has changed"); _exit(3); }
    }
    _exit(told->wrong ? 4 : 0);
}

int main(int argc, char **argv) {
    if (argc < 4) return 9;
    PAGE = (size_t)sysconf(_SC_PAGESIZE);
    luck = strtoull(argv[3], 0, 0) * 0x9e3779b97f4a7c15ull + 1;
    told = mmap(0, sizeof *told, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
    pid_t pid = fork();
    if (!pid) play(argv[1], atof(argv[2]), argc > 4);
    int status;
    waitpid(pid, &status, 0);
    const char *names[] = {"set", "pull", "dip"};
    int code = WIFEXITED(status) ? WEXITSTATUS(status) : -WTERMSIG(status), end = 0;
    if (code == 3) printf("(a) broken in call %llu: %s", told->calls, told->how), end = 1;
    else if (code == -SIGABRT || code == -SIGTRAP || code == -SIGFPE || code == -SIGILL) printf("(b) broken in call %llu: %s", told->calls, strsignal(-code)), end = 1;
    else if (code == -SIGALRM) printf("(c) broken in call %llu: not back after 5 s", told->calls), end = 1;
    else if (code != 0 && code != 4) printf("the run itself failed: %d", code), end = 9;
    else if (told->wrong) printf("answers are wrong in %llu of %llu calls, none of (a), (b), (c)", told->wrong, told->calls), end = 2;
    else printf("nothing in %llu calls", told->calls);
    if (code) {
        printf(". It was %s", names[told->kind]);
        if (told->kind == 2) printf(" mask %u", told->mask);
        else { printf(" n %u", told->n); if (told->kind) printf(" cap %u", told->cap); printf(", p"); for (uint32_t i = 0; i < told->n && i < 24; i++) printf(" %02x", told->p[i]); if (told->n > 24) printf(" ..."); }
        if (code == 4) printf(", gave %d and not %d", told->got, told->want);
        printf(", on"); for (int i = 0; i < 96; i++) if (told->before[i]) printf(" [%d]=%02x", i, told->before[i]);
    }
    printf("\n");
    if (getenv("STRESS_SEEN")) for (int k = 0; k < 3; k++) for (int j = 0; j < 10; j++) if (told->seen[k][j]) printf("  %s %s%d: %llu\n", names[k], j == 9 ? ">" : j ? "-" : "", j == 9 ? 0 : j, told->seen[k][j]);
    return end;
}
