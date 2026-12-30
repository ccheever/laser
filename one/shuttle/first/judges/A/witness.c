// witness LIBRARY SECONDS CALL...
//
// Makes the calls one after the other on one printer (96 zero bytes at first), in a child process, and says what happened.
//   set:HEX           ds_set with these bytes          set:HEX*N       the same bytes N times
//   pull:HEX:CAP      ds_pull with these bytes and so much room
//   dip:MASK          ds_dip
//   @WHERE before a call puts p and q somewhere special: @null (empty ones are null), @s (empty ones point into s), @touch (s, p, q side by side)
// Each of s, p and q has whole pages to itself between two pages that nobody may touch. The first run lays each one against the page
// behind it, the second one against the page in front of it. p can't be written during a call. The bytes around s and q are compared
// after each call, also where q is written behind the result. The upper halves of the registers with n and cap hold junk (WITNESS_PLAIN=1: zeros).
// Ends with 0 if all calls came back in both runs and nothing outside was touched, else with 1.
#include <dlfcn.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

typedef struct { uint8_t *base; size_t size; } Room;            // `size` bytes, whole pages, with one page before and one behind
typedef struct { const char *name; uint8_t *at; size_t n; Room room; } Part;
static size_t PAGE;
static Part parts[3] = {{"s", 0, 96, {0, 0}}, {"p", 0, 0, {0, 0}}, {"q", 0, 0, {0, 0}}};
static int now_call;
static struct { int call; int32_t got[64]; } *seen;

static Room room(size_t n) {
    size_t size = (n + PAGE) / PAGE * PAGE;                      // at least one page, also for no bytes
    uint8_t *m = mmap(0, size + 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (m == MAP_FAILED) { perror("mmap"); exit(9); }
    memset(m + PAGE, 0xa5, size);
    mprotect(m, PAGE, PROT_NONE);
    mprotect(m + PAGE + size, PAGE, PROT_NONE);
    return (Room){m + PAGE, size};
}

static void fault(int sig, siginfo_t *info, void *context) {
    (void)context;
    uint8_t *a = info->si_addr;
    char text[300];
    int n = snprintf(text, sizeof text, "%s at %p", sig == SIGSEGV ? "SIGSEGV" : sig == SIGBUS ? "SIGBUS" : sig == SIGTRAP ? "SIGTRAP" : sig == SIGILL ? "SIGILL" : "SIGFPE", (void *)a);
    for (int i = 0; i < 3; i++) {
        Part *p = parts + i;
        if (p->room.base && a >= p->room.base - PAGE && a < p->room.base + p->room.size + PAGE)
            n += snprintf(text + n, sizeof text - n, ", that is %s[%lld], and %s has %zu bytes%s", p->name, (long long)(a - p->at), p->name, p->n,
                          a >= p->at && a < p->at + p->n ? " that can only be read" : "");
    }
    text[n++] = '\n';
    write(1, text, n);
    _exit(3);
}

static size_t hex(const char *s, const char *end, uint8_t *to) {
    size_t n = 0;
    int have = -1;
    for (; s < end; s++) {
        int d = *s >= '0' && *s <= '9' ? *s - '0' : *s >= 'a' && *s <= 'f' ? *s - 'a' + 10 : *s >= 'A' && *s <= 'F' ? *s - 'A' + 10 : -1;
        if (d < 0) continue;
        if (have < 0) have = d;
        else { if (to) to[n] = have << 4 | d; n++; have = -1; }
    }
    return n;
}

typedef int32_t (*Set)(uint8_t *, const uint8_t *, uint64_t);
typedef int32_t (*Pull)(uint8_t *, const uint8_t *, uint64_t, uint8_t *, uint64_t);
typedef int32_t (*Dip)(uint8_t *, uint16_t);

static int outside(Part *p, size_t may, const char *when) {      // has anything around it changed, or behind the first `may` bytes of it?
    for (uint8_t *a = p->room.base; a < p->room.base + p->room.size; a++)
        if ((a < p->at || a >= p->at + may) && *a != 0xa5) {
            printf("  %s: %s[%lld] was written, and %s has %zu bytes%s\n", when, p->name, (long long)(a - p->at), p->name, p->n, a >= p->at && a < p->at + p->n ? " (behind the result)" : "");
            return 1;
        }
    return 0;
}

static void child(const char *lib, int left, int n_calls, char **calls) {
    struct sigaction act = {0};
    act.sa_sigaction = fault;
    act.sa_flags = SA_SIGINFO;
    sigaction(SIGSEGV, &act, 0), sigaction(SIGBUS, &act, 0), sigaction(SIGTRAP, &act, 0), sigaction(SIGILL, &act, 0), sigaction(SIGFPE, &act, 0);
    void *h = dlopen(lib, RTLD_NOW);
    if (!h) { printf("  no library: %s\n", dlerror()); _exit(9); }
    Set set = (Set)dlsym(h, "ds_set");
    Pull pull = (Pull)dlsym(h, "ds_pull");
    Dip dip = (Dip)dlsym(h, "ds_dip");
    if (!set || !pull || !dip) { printf("  a function is missing\n"); _exit(9); }
    uint64_t junk = getenv("WITNESS_PLAIN") ? 0 : 0xdeadbeef00000000ull;
    Part *s = parts, *p = parts + 1, *q = parts + 2;
    s->room = room(96);
    s->at = left ? s->room.base : s->room.base + s->room.size - 96;
    memset(s->at, 0, 96);
    int bad = 0;
    const char *where = "";
    int k = 0;
    for (int i = 0; i < n_calls; i++) {
        char *c = calls[i];
        if (*c == '@') { where = c + 1; continue; }
        now_call = k, seen->call = k;
        if (!strncmp(c, "dip:", 4)) {
            int32_t r = dip(s->at, (uint16_t)strtoul(c + 4, 0, 0));
            seen->got[k++] = r;
            printf("  %.60s gave %d\n", c, r), fflush(stdout);
            bad |= outside(s, 96, "after the call");
            where = "";
            continue;
        }
        int is_set = !strncmp(c, "set:", 4);
        char *text = strchr(c, ':') + 1, *end = text + strcspn(text, "*:");
        size_t one = hex(text, end, 0), times = *end == '*' ? strtoull(end + 1, 0, 0) : 1, n = one * times;
        size_t cap = is_set ? 0 : strtoull(strchr(text, ':') + 1, 0, 0);
        Part home = *s;
        if (!strcmp(where, "touch")) {                          // s, p and q side by side in one room, the last one against the page behind it
            Room r = room(96 + n + cap);
            uint8_t *a = left ? r.base : r.base + r.size - (96 + n + cap);
            memcpy(a, s->at, 96);
            *s = (Part){"s", a, 96, r}, *p = (Part){"p", a + 96, n, r}, *q = (Part){"q", a + 96 + n, cap, r};
        } else {
            p->room = room(n), p->n = n, p->at = left ? p->room.base : p->room.base + p->room.size - n;
            q->room = room(cap), q->n = cap, q->at = left ? q->room.base : q->room.base + q->room.size - cap;
        }
        for (size_t j = 0; j < times; j++) hex(text, end, p->at + j * one);
        if (strcmp(where, "touch")) mprotect(p->room.base, p->room.size, PROT_READ);
        uint8_t *at_p = p->at, *at_q = q->at;
        if (!strcmp(where, "null")) { if (!n) at_p = 0; if (!cap) at_q = 0; }
        if (!strcmp(where, "s")) { if (!n) at_p = s->at + 5; if (!cap) at_q = s->at + 95; }
        int32_t r = is_set ? set(s->at, at_p, junk | n) : pull(s->at, at_p, junk | n, at_q, junk | cap);
        seen->got[k++] = r;
        printf("  %.60s%s gave %d", c, strlen(c) > 60 ? "..." : "", r);
        if (r > 0 && (size_t)r <= cap) { printf(", printed"); for (int j = 0; j < r && j < 16; j++) printf(" %02x", at_q[j]); }
        printf("\n"), fflush(stdout);
        if (strcmp(where, "touch")) {
            bad |= outside(s, 96, "after the call");
            bad |= outside(q, r > 0 ? (size_t)r : 0, "after the call");
        } else memcpy(home.at, s->at, 96), *s = home;            // and back to where it was
        where = "";
    }
    printf("  state:");
    for (int j = 0; j < 96; j++) if (s->at[j]) printf(" [%d]=%02x", j, s->at[j]);
    printf("\n"), fflush(stdout);
    _exit(bad ? 4 : 0);
}

int main(int argc, char **argv) {
    if (argc < 4) return 9;
    PAGE = (size_t)sysconf(_SC_PAGESIZE);
    double limit = atof(argv[2]);
    seen = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
    int worst = 0;
    for (int left = 0; left < 2; left++) {
        printf("%s the page that nobody may touch:\n", left ? "right behind" : "right before"), fflush(stdout);
        pid_t pid = fork();
        if (!pid) child(argv[1], left, argc - 3, argv + 3);
        struct timespec start, t;
        clock_gettime(CLOCK_MONOTONIC, &start);
        int status = 0;
        for (;;) {
            pid_t done = waitpid(pid, &status, WNOHANG);
            clock_gettime(CLOCK_MONOTONIC, &t);
            double gone = (t.tv_sec - start.tv_sec) + (t.tv_nsec - start.tv_nsec) / 1e9;
            if (done == pid) {
                if (WIFSIGNALED(status)) printf("  => (b) STOPPED in call %d: signal %d (%s)\n", seen->call + 1, WTERMSIG(status), strsignal(WTERMSIG(status))), worst = 1;
                else if (WEXITSTATUS(status) == 3) printf("  => (a) OUTSIDE in call %d\n", seen->call + 1), worst = 1;
                else if (WEXITSTATUS(status) == 4) printf("  => (a) WRITTEN OUTSIDE\n"), worst = 1;
                else if (WEXITSTATUS(status)) printf("  => the run itself failed (%d)\n", WEXITSTATUS(status)), worst = 9;
                else printf("  => all calls came back (%.2f s)\n", gone);
                break;
            }
            if (gone > limit) {
                kill(pid, SIGKILL), waitpid(pid, &status, 0);
                printf("  => (c) NO END: call %d had not come back after %.0f s\n", seen->call + 1, limit), worst = 1;
                break;
            }
            usleep(2000);
        }
        fflush(stdout);
    }
    return worst;
}
