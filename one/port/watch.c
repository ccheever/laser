// Test host. Only generated Laser C receives the compiler's coverage hooks.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

void pair(unsigned, unsigned, unsigned), frames(unsigned), storage(unsigned, unsigned), blocked(void);
unsigned silent(unsigned);
static unsigned work, request_at, allowed, acknowledged, edges, fuel, depth, used, last_site;
static int active, pending;

static void missed(const char *why) {
    fprintf(stderr, "%s at work=%u site=%u edges=%u\n", why, work, last_site, edges);
    exit(19);
}
void __sanitizer_cov_trace_pc_guard_init(uint32_t *start, uint32_t *end) {
    while (start != end) *start++ = 1;
}
void __sanitizer_cov_trace_pc_guard(uint32_t *guard) {
    if (active && ++edges > fuel) missed("edge budget");
}
void dispatch_step(unsigned site) {
    last_site = site;
    if (work == request_at) pending = 1;
    if (pending && work - request_at >= allowed) missed("collection overdue");
    work++;
}
void service(void) {
    if (pending) { acknowledged++; pending = 0; }
}
void ignored(void) {}
void reserve(unsigned n) {
    if (n > 4096 - used) missed("byte budget");
    used += n;
}
void enter_frame(void) {
    if (++depth > 8) missed("depth budget");
}
void leave_frame(void) { assert(depth); --depth; }
void outside(void) {
    static volatile int resume;
    while (!resume) {}
}
int main(int argc, char **argv) {
    assert(argc == 7);
    unsigned a = atoi(argv[2]), b = atoi(argv[3]), policy = atoi(argv[4]);
    request_at = atoi(argv[5]);
    allowed = atoi(argv[6]);
    fuel = 10000;
    active = 1;
    switch (*argv[1]) {
        case 'p': pair(a, b, policy); break;
        case 's': storage(a, b); break;
        case 'f': frames(a); break;
        case 'e': fuel = 16; (void)silent(a); break;
        case 'x': blocked(); break;
        default: return 2;
    }
    active = 0;
    if (pending) missed("pending at return");
    printf("%u %u %u %u %u\n", work, acknowledged, edges, depth, used);
    return 0;
}
