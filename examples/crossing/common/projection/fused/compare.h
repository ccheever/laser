// @ref LLP 0049.017.014#register-returns
// Included by the existing P acquisition replay, after the store snapshot helpers.
#include "read_word.h"
#include <stddef.h>

#define FIELD(f, n) _Static_assert(offsetof(p_store, f) == (n), #f)
FIELD(state, 64);
FIELD(ids, 96);
FIELD(pins, 104);
FIELD(lengths, 112);
FIELD(slab, 120);
FIELD(readers, 128);
FIELD(banks, 132);
FIELD(width, 136);
FIELD(bytes, 140);
#undef FIELD
_Static_assert(sizeof(p_store) == 144 && sizeof(void *) == 8, "store");
_Static_assert(sizeof(((p_store *)0)->state[0]) == 8, "incarnation");
_Static_assert(sizeof(((p_store *)0)->readers) == 4 && sizeof(((p_store *)0)->width) == 4 &&
               sizeof(((p_store *)0)->banks) == 4 && sizeof(((p_store *)0)->bytes) == 4, "counts");
_Static_assert(offsetof(p_lease, owner) == 0, "owner");
_Static_assert(offsetof(p_lease, id) == 8 && sizeof(p_lease) == 16, "lease");

extern uint32_t copy_word_locked(const p_store *, p_lease, uint32_t, uint8_t *);
extern bool rust_copy_word(LaserSliceU64, uint64_t, uint64_t, uint64_t, LaserSliceU32,
                           LaserSliceU32, LaserSliceU8, uint32_t, uint32_t, uint8_t *);

static bool reader(const p_store *s, p_lease h, uint32_t pos, uint8_t *dst, int variant) {
    if (!dst || (s->width & 3) || (s->bytes & 3)) return false;
    if (variant == 0) {
        uint32_t r = copy_word_locked(s, h, pos, dst);
        assert(r <= 1);
        return r != 0;
    }
    LaserSliceU64 ids = {s->ids, s->readers};
    LaserSliceU32 pins = {s->pins, s->readers}, lengths = {s->lengths, s->banks};
    if (variant == 1)
        return rust_copy_word(ids, s->state[0], h.owner, h.id, pins, lengths,
                              (LaserSliceU8){s->slab, s->bytes}, s->width, pos, dst);

    // The pinned constructor uses calloc for the entire slab. Published
    // sources are initialized, as are the arrays in reader_edges below.
    // Only portable K needs a typed copy of that byte allocation.
    uint32_t *words = malloc(s->bytes);
    assert(words);
    for (size_t i = 0; i < s->bytes/4; i++) {
        uint32_t w;
        memcpy(&w, s->slab+4*i, 4);
        words[i] = w;
    }
    uint64_t reply = UINT64_MAX;
    assert(!portable_read_word(ids, s->state[0], h.owner, h.id, pins, lengths,
                               (LaserSliceU32){words, s->bytes/4}, s->width/4, pos, &reply));
    free(words);
    if (reply > UINT32_MAX) {
        assert(reply == 1ULL<<32);
        return false;
    }
    uint32_t value = (uint32_t)reply;
    memcpy(dst, &value, 4);
    return true;
}

static bool fixture_read(p_store *s, p_lease h, uint32_t off, uint8_t *dst, uint32_t len) {
    if (len != 4 || (off & 3) || (s->width & 3)) return p_copy(s, h, off, dst, len);
    if (!dst) return false;
    enter(s);
    bool ok = reader(s, h, off/4, dst, 0);
    leave(s);
    return ok;
}

static void compare_readers(p_store *s, p_lease h, uint32_t off, uint32_t len,
                            const uint8_t *answer, bool ok, const struct snapshot *snap) {
    if (len != 4 || (off & 3) || (s->width & 3)) return;
    for (int i = 0; i < 3; i++) {
        uint8_t trial[16];
        memset(trial, 0xa5, sizeof trial);
        enter(s);
        bool got = reader(s, h, off/4, trial+3, i);
        leave(s);
        assert(got == ok && !memcmp(trial, answer, sizeof trial));
        unchanged(s, snap);
    }
}

// Synthetic, single-threaded views. Never call P with these layouts.
static void reader_edges(void) {
    uint64_t ids[] = {3, 3, 3 + (1ULL<<48)};
    uint32_t pins[] = {1, 2, 2}, lengths[9] = {4, 7};
    uint32_t slab[] = {UINT32_MAX, 0};
    p_store s = {.state = {1}, .ids = ids, .pins = pins, .lengths = lengths,
                 .slab = (uint8_t *)slab, .readers = 3, .banks = 9,
                 .width = 4, .bytes = sizeof slab};
    for (int i = 0; i < 3; i++) {
        p_lease h = {1, 3};
        s.width = lengths[0] = 4;
        pins[0] = 1;
        uint32_t out = 42;
        assert(reader(&s, h, 0, (uint8_t *)&out, i) && out == UINT32_MAX);
        assert(reader(&s, (p_lease){1,ids[2]}, 0, (uint8_t *)&out, i) && out == 0);
        out = 42;
        assert(!reader(&s, (p_lease){1+(1ULL<<48),3}, 0, (uint8_t *)&out, i));
        assert(!reader(&s, h, UINT32_MAX, (uint8_t *)&out, i));
        s.readers = 0;
        s.ids = NULL;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        s.ids = ids;
        s.readers = 3;
        assert(!reader(&s, h, 0, NULL, i));
        s.bytes = 6;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        s.bytes = sizeof slab;
        s.state[0] = 0;
        assert(!reader(&s, (p_lease){0, 3}, 0, (uint8_t *)&out, i));
        s.state[0] = 1;
        assert(!reader(&s, h, UINT32_MAX/4, (uint8_t *)&out, i));
        lengths[0] = 3;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        lengths[0] = 8;
        assert(!reader(&s, h, 1, (uint8_t *)&out, i));
        pins[0] = 0;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        pins[0] = 10;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        pins[0] = 3;
        lengths[2] = 4;
        assert(!reader(&s, h, 0, (uint8_t *)&out, i)); // exactly past slab
        pins[0] = 9;
        lengths[8] = 4;
        s.width = 1U<<31; // word index 2^32, would wrap to slab[0] with 32-bit math
        assert(!reader(&s, h, 0, (uint8_t *)&out, i));
        assert(out == 42);
    }
}

// The assembly enforces extents. It cannot derive the actual grant
// from a damaged writer table. Restore the test row before unlocking.
static void wrong_grant(p_store *s, p_lease h, const uint8_t *original, const uint8_t *other) {
    enter(s);
    uint32_t i = 0;
    while (i < s->readers && s->ids[i] != h.id) i++;
    assert(i < s->readers && s->pins[i] == 2);
    uint8_t out[4];
    assert(reader(s, h, 0, out, 0) && !memcmp(out, original, 4));
    s->pins[i] = 1;
    assert(reader(s, h, 0, out, 0) && !memcmp(out, other, 4) && memcmp(out, original, 4));
    s->pins[i] = 2;
    leave(s);
}

static void odd_stride(void) {
    p_store *s = p_store_new(87, 2, 2, 5);
    uint8_t a[] = {1,2,3,4}, b[] = {5,6,7,8}, out[4];
    assert(s && p_publish(s, a, 4));
    p_lease one = p_acquire(s);
    assert(one.id && p_publish(s, b, 4));
    p_lease two = p_acquire(s);
    assert(two.id && fixture_read(s, two, 0, out, 4) && !memcmp(out, b, 4));
    assert(p_release(s, one) && p_release(s, two) && p_close(s) && p_destroy(s));
}
