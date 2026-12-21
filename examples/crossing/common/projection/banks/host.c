// @ref LLP 0049.017.014#chunk-contracts
// Private integration with P's actual lock, layout and lifetime protocol.
#include "retain.c"
#include "locate.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef uint32_t Locate(LaserSliceU64, uint64_t, uint64_t, uint64_t, uint64_t *);
extern Locate checked_locate, rust_locate;
extern uint32_t checked_peek(LaserSliceU32, uint64_t, uint64_t, uint32_t, uint64_t *);

static bool word(const uint32_t *data, uint32_t size, uint32_t index, p_lease h,
                 uint64_t live, uint32_t *out) {
    uint64_t reply = UINT64_MAX;
    if (checked_peek((LaserSliceU32){data, size}, live, h.id, index, &reply) ||
        reply > UINT32_MAX)
        return false;
    *out = (uint32_t)reply;
    return true;
}

// Never consult the current bank or equate an id with a row index.
// A positive result names a locked row. Keep that row live for the reads.
static uint32_t held(p_store *s, p_lease h, Locate *locate) {
    LaserSliceU64 ids = {s->ids, s->readers};
    uint64_t row = UINT64_MAX;
    if (locate(ids, s->state[0], h.owner, h.id, &row) || !row || row > s->readers)
        return 0;
    uint32_t bank, k = (uint32_t)row - 1;
    if (!word(s->pins, s->readers, k, h, s->ids[k], &bank) || bank > s->banks)
        return 0;
    return bank;
}

static bool aligned_read(p_store *s, p_lease h, uint32_t off, uint8_t *dst,
                         Locate *locate, bool substitute) {
    uint32_t bank = held(s, h, locate);
    if (!bank) return false;
    if (substitute) bank = 1;
    uint32_t n, value;
    if (!word(s->lengths, s->banks, bank-1, h, h.id, &n)) return false;
    if (n > s->width || off > n || n-off < 4) return false;
    uint32_t start = o2_address(bank, s->width, s->bytes);
    if (start == s->bytes || s->width > s->bytes-start) return false;
    // Only the assembly procedure reads the aligned octets as a word.
    // The host never dereferences a cast pointer. The view excludes the
    // unpublished suffix and any partial last word.
    const void *base = s->slab + start;
    if (!word(base, n/4, off/4, h, h.id, &value)) return false;
    memcpy(dst, &value, 4);
    return true;
}

static bool hybrid(p_store *s, p_lease h, uint32_t off, uint8_t *dst, uint32_t len,
                   Locate *locate, bool substitute) {
    if (len != 4 || (off & 3) || (s->width & 3))
        return p_copy(s, h, off, dst, len);
    if (!dst) return false;
    enter(s);
    bool ok = aligned_read(s, h, off, dst, locate, substitute);
    leave(s);
    return ok;
}

static Locate *const scans[] = {checked_locate, portable_locate, rust_locate};
static unsigned requests, specialized, denied, wrong;

// Each comparison is single-threaded. Check the entire logical state
// around every reader, including unused rows and unpublished slack.
struct snapshot {
    uint64_t state[4], ids[2];
    uint32_t pins[2], lengths[2];
    uint8_t *bytes;
    uint32_t width;
};

static struct snapshot capture(const p_store *s) {
    assert(s->readers == 2 && s->banks == 2 && s->bytes == 2*s->width);
    struct snapshot snap = {.width = s->width, .bytes = malloc(s->bytes)};
    assert(snap.bytes);
    memcpy(snap.state, s->state, sizeof snap.state);
    memcpy(snap.ids, s->ids, sizeof snap.ids);
    memcpy(snap.pins, s->pins, sizeof snap.pins);
    memcpy(snap.lengths, s->lengths, sizeof snap.lengths);
    memcpy(snap.bytes, s->slab, s->bytes);
    return snap;
}

static void unchanged(const p_store *s, const struct snapshot *snap) {
    assert(s->readers == 2 && s->banks == 2 && s->width == snap->width);
    assert(s->bytes == 2*snap->width);
    assert(!memcmp(s->state, snap->state, sizeof snap->state));
    assert(!memcmp(s->ids, snap->ids, sizeof snap->ids));
    assert(!memcmp(s->pins, snap->pins, sizeof snap->pins));
    assert(!memcmp(s->lengths, snap->lengths, sizeof snap->lengths));
    assert(!memcmp(s->slab, snap->bytes, s->bytes));
}

#ifdef FUSED_READER
#include "../fused/compare.h"
#else
static bool fixture_read(p_store *s, p_lease h, uint32_t off, uint8_t *dst, uint32_t len) {
    return hybrid(s, h, off, dst, len, checked_locate, false);
}
#endif

static void compare(p_store *s, p_lease h, uint32_t off, uint32_t len,
                    const uint8_t *expect) {
    assert(len <= 8);
    struct snapshot snap = capture(s);
    uint8_t answer[16], trial[16], reference[16];
    memset(answer, 0xa5, sizeof answer);
    if (expect) memcpy(answer+3, expect, len);
    memset(reference, 0xa5, sizeof reference);
    bool ok = p_copy(s, h, off, reference+3, len);
    assert(ok == (expect != NULL) && !memcmp(answer, reference, sizeof answer));
    unchanged(s, &snap);
    ++requests;
    if (len == 4 && !(off & 3) && !(s->width & 3)) ++specialized;
    if (!ok) ++denied;
    for (size_t i = 0; i < sizeof scans / sizeof *scans; i++) {
        memset(trial, 0xa5, sizeof trial);
        bool got = hybrid(s, h, off, trial+3, len, scans[i], false);
        assert(got == ok && !memcmp(trial, answer, sizeof answer));
        unchanged(s, &snap);
    }
#ifdef FUSED_READER
    compare_readers(s, h, off, len, answer, ok, &snap);
#endif
    free(snap.bytes);
}

static void fixture(uint64_t owner, uint8_t *data, uint32_t n) {
    assert(n >= 8 && !(n & 3));
    p_store *s = p_store_new(owner, 2, 2, n);
    assert(s && p_publish(s, data, n));
    p_lease first = p_acquire(s), old = p_acquire(s);
    assert(first.id && old.id && first.id != old.id && !p_acquire(s).id);
    uint8_t next[7] = {data[0] ^ 255, 11, 9, 23, 41, 7, 42};
    assert(p_publish(s, next, sizeof next));
    assert(p_release(s, first));
    p_lease fresh = p_acquire(s);
    assert(fresh.id && fresh.id != first.id && fresh.id != old.id);
    assert(!p_publish(s, data, n));
    compare(s, first, 0, 4, NULL);
    compare(s, (p_lease){owner ^ (1ULL<<48), old.id}, 0, 4, NULL);
    compare(s, (p_lease){owner, old.id ^ (1ULL<<48)}, 0, 4, NULL);
    compare(s, (p_lease){owner, 0}, 0, 4, NULL);
    compare(s, fresh, 0, 4, next);
    compare(s, fresh, 4, 4, NULL);
    compare(s, fresh, 1, 4, next+1);
    compare(s, fresh, 7, 0, next+7);
    compare(s, fresh, 8, 0, NULL);
    compare(s, fresh, UINT32_MAX-3, 4, NULL);
    uint8_t bad[4];
    assert(hybrid(s, fresh, 0, bad, 4, checked_locate, true));
    assert(memcmp(bad, next, 4));
    ++wrong;
#ifdef FUSED_READER
    wrong_grant(s, fresh, next, data);
#endif
    assert(!p_close(s) && !p_acquire(s).id);
    for (uint32_t i = 0; i < n; i += 4) compare(s, old, i, 4, data+i);
    compare(s, old, n-4, 5, NULL);
    compare(s, old, n, 4, NULL);
    compare(s, old, n, 0, data+n);
    assert(!fixture_read(s, old, 0, NULL, 4));
    assert(p_release(s, old));
    compare(s, old, 0, 4, NULL);
    compare(s, fresh, 0, 4, next);
    assert(p_release(s, fresh) && p_close(s) && p_destroy(s));
}

// A byte-only oracle cannot distinguish these live publications.
static void identity(void) {
    const uint8_t same[4] = {1, 2, 3, 4};
    p_store *s = p_store_new(43, 2, 2, 4);
    assert(s && p_publish(s, same, 4));
    p_lease first = p_acquire(s);
    assert(first.id && p_publish(s, same, 4));
    p_lease second = p_acquire(s);
    assert(second.id && first.id != second.id);
    enter(s);
    uint32_t a = held(s, first, checked_locate);
    uint32_t b = held(s, second, checked_locate);
    assert(a == 1 && b == 2);
    assert(a != s->state[2] && b == s->state[2]);
    assert(a == o2_heldBank(43, s->ids, 2, s->pins, 2, 2, 43, first.id));
    assert(b == o2_heldBank(43, s->ids, 2, s->pins, 2, 2, 43, second.id));
    leave(s);
    uint8_t identical[4];
    assert(fixture_read(s, first, 0, identical, 4) && !memcmp(identical, same, 4));
    assert(fixture_read(s, second, 0, identical, 4) && !memcmp(identical, same, 4));
    assert(p_release(s, first) && p_release(s, second));
    // Inject the state just before exhaustion instead of iterating 2^64 times.
    s->state[1] = UINT64_MAX-1;
    p_lease last = p_acquire(s);
    assert(last.id == UINT64_MAX && !p_acquire(s).id);
    uint8_t bytes[4];
    assert(fixture_read(s, last, 0, bytes, 4));
    assert(!memcmp(bytes, same, 4));
    assert(p_release(s, last) && !p_acquire(s).id);
    assert(!fixture_read(s, last, 0, bytes, 4));
    assert(p_close(s) && p_destroy(s));
}

// A second live store can have the same bytes and numeric lease id.
// Neither copying the handle nor recycling its row transfers the grant.
static void other_owner(void) {
    static const uint8_t same[4] = {1, 2, 3, 4};
    p_store *a = p_store_new(73, 2, 2, 4);
    p_store *b = p_store_new(73 + (1ULL<<48), 2, 2, 4);
    assert(a && b && p_publish(a, same, 4) && p_publish(b, same, 4));
    p_lease one = p_acquire(a), two = p_acquire(b);
    assert(one.id && one.id == two.id && one.owner != two.owner);
    uint8_t out[4] = {0};
    assert(fixture_read(a, one, 0, out, 4) && !memcmp(out, same, 4));
    assert(fixture_read(b, two, 0, out, 4) && !memcmp(out, same, 4));
    const uint8_t guard[4] = {0xa5, 0x5a, 0, 0xff};
    memcpy(out, guard, 4);
    assert(!fixture_read(a, two, 0, out, 4) && !memcmp(out, guard, 4));
    assert(!fixture_read(b, one, 0, out, 4) && !memcmp(out, guard, 4));
    p_lease copy = one;
    assert(p_release(a, copy) && !p_release(a, one));
    for (int k = 0; k < 4; k++) {
        p_lease next = p_acquire(a);
        assert(next.id && next.id != one.id);
        assert(!fixture_read(a, one, 0, out, 4) && !memcmp(out, guard, 4));
        assert(p_release(a, next));
    }
    assert(p_close(a) && p_destroy(a));
    assert(!fixture_read(b, one, 0, out, 4) && !memcmp(out, guard, 4));
    assert(p_release(b, two) && p_close(b) && p_destroy(b));
}

// Exercise every four-byte request through the K path, retaining P's
// split-read oracle. Each half is also compared with a whole K word
// under the same lease, across the original rendezvous and close.
static bool threaded_read(p_store *s, p_lease h, uint32_t off, uint8_t *dst, uint32_t len) {
    if (len == 2) {
        uint8_t all[4];
        assert(off <= 2 && fixture_read(s, h, 0, all, 4));
        assert(p_copy(s, h, off, dst, len) && !memcmp(dst, all+off, len));
        return true;
    }
    assert(len == 4);
    return fixture_read(s, h, off, dst, len);
}

#define p_copy threaded_read
#define main thread_cases
#include "threads.c"
#undef main
#undef p_copy

static void sparse(void) {
    p_store *s = p_store_new(90, 7, 3, 4);
    p_lease names[7];
    assert(s);
    for (int i = 0; i < 7; i++) {
        if (i % 3 == 0) assert(p_publish(s, first, sizeof first));
        names[i] = p_acquire(s);
        assert(names[i].id);
    }
    for (int i = 1; i < 6; i += 2) assert(p_release(s, names[i]));
    enter(s);
    for (int i = 0; i < 7; i++) {
        uint32_t expected = (i & 1) ? 0 : 1 + i/3;
        assert(o2_heldBank(90, s->ids, 7, s->pins, 7, 3, 90, names[i].id) == expected);
        for (size_t k = 0; k < sizeof scans / sizeof *scans; k++)
            assert(held(s, names[i], scans[k]) == expected);
    }
    leave(s);
    for (int i = 0; i < 7; i++) {
        uint8_t out[] = {9, 9, 9, 9}, untouched[] = {9, 9, 9, 9};
        bool got = fixture_read(s, names[i], 0, out, 4);
        assert(got == !(i & 1) && !memcmp(out, got ? first : untouched, 4));
    }
    for (int i = 0; i < 7; i += 2) assert(p_release(s, names[i]));
    assert(p_close(s) && p_destroy(s));
}

static bool scan_is(Locate *scan, LaserSliceU64 view, uint64_t store, uint64_t id,
                    uint64_t expected) {
    uint64_t reply = UINT64_MAX;
    return !scan(view, store, store, id, &reply) && reply == expected;
}

static uint32_t forgotten(LaserSliceU64 ids, uint64_t store, uint64_t owner,
                          uint64_t id, uint64_t *reply) {
    (void)ids; (void)store; (void)owner; (void)id; (void)reply;
    return 0;
}

int main(void) {
    assert(!thread_cases());
#ifdef FUSED_READER
    reader_edges();
    odd_stride();
#endif
    sparse();
    identity();
    other_owner();
    uint64_t ids[] = {0, 3, 3 + (1ULL<<48), 3};
    assert(!scan_is(forgotten, (LaserSliceU64){ids, 4}, 1, 3, 2));
    for (size_t k = 0; k < sizeof scans / sizeof *scans; k++) {
        assert(scan_is(scans[k], (LaserSliceU64){ids, 4}, 1, 0, 0));
        for (uint32_t count = 0; count <= 4; count++) {
            LaserSliceU64 view = {ids, count};
            assert(scan_is(scans[k], view, 0, 3, 0));
            assert(scan_is(scans[k], view, 1, 3, count >= 2 ? 2 : 0));
            assert(scan_is(scans[k], view, 1, ids[2], count >= 3 ? 3 : 0));
        }
    }
    uint32_t n, cases = 0, bytes = 0;
    while (fread(&n, sizeof n, 1, stdin)) {
        uint8_t *data = malloc(n);
        assert(data && fread(data, 1, n, stdin) == n);
        fixture(0x12100000000ULL + ++cases, data, n);
        bytes += n;
        free(data);
    }
    assert(feof(stdin) && !ferror(stdin) && cases && cases == wrong);
    printf("%u functions %u bytes %u requests %u specialized %u refused %u wrong banks detected\n",
           cases, bytes, requests, specialized, denied, wrong);
}
