/* Dye Shuttle, Arm64 macOS. State records are already in tag order. */
#include <stdint.h>
#include <string.h>

#if __BYTE_ORDER__ != __ORDER_LITTLE_ENDIAN__
#error "Dye Shuttle native loads require a little-endian target"
#endif

enum {
    SHUTTLES = 16,
    POTS = 32,
    POT_BASE = 2 * SHUTTLES,
    STRIP_SIZE = 9,
    MAX_HOPS = 7
};

enum {
    BAD_SIZE = -1,
    BAD_TAG = -2,
    BAD_POT = -3,
    BAD_HOPS = -4,
    SHORT_HEADER = -5,
    BAD_SHUTTLE = -6,
    BAD_SPAN = -7,
    NO_ROOM = -8
};

_Static_assert(POT_BASE + 2 * POTS == 96, "state layout");
_Static_assert(2 + UINT16_MAX * STRIP_SIZE <= UINT32_MAX, "header size");

static inline uint32_t pot_index(unsigned pot)
{
    return POT_BASE + 2 * pot;
}

/* Constant-size copies allow unaligned little-endian loads on this target. */
static inline uint16_t read16(const uint8_t *p)
{
    uint16_t x;
    memcpy(&x, p, sizeof x);
    return x;
}

static inline uint32_t read32(const uint8_t *p)
{
    uint32_t x;
    memcpy(&x, p, sizeof x);
    return x;
}

int32_t ds_set(uint8_t *restrict s, const uint8_t *restrict p, uint32_t n)
{
    if (n % 3 != 0)
        return BAD_SIZE;

    /* Validate before publishing any replacement. */
    for (uint32_t pos = 0; pos < n; pos += 3) {
        unsigned tag = p[pos];
        if (tag >= SHUTTLES + POTS)
            return BAD_TAG;
        if (p[pos + 1] >= POTS)
            return BAD_POT;
        if (tag < SHUTTLES && p[pos + 2] > MAX_HOPS)
            return BAD_HOPS;
    }

    for (uint32_t pos = 0; pos < n; pos += 3) {
        unsigned row = 2 * p[pos];
        s[row] = p[pos + 1];
        s[row + 1] = p[pos + 2];
    }
    return 0;
}

/* Links stay in range by construction. Neither moving nor mixing edits a link. */
static inline uint8_t move(uint8_t *s, unsigned row)
{
    uint8_t pot = s[row];
    unsigned hops = s[row + 1];
    while (hops != 0) {
        pot = s[pot_index(pot)];
        --hops;
    }
    s[row] = pot;
    return pot;
}

int32_t ds_dip(uint8_t *s, uint16_t mask)
{
    /* Save only the old tints. Each starting position is consumed once. */
    uint8_t old[POTS];
    for (unsigned j = 0; j < POTS; ++j)
        old[j] = s[pot_index(j) + 1];

    for (unsigned i = 0; i < SHUTTLES; ++i) {
        if ((mask & (1u << i)) == 0)
            continue;

        unsigned row = 2 * i;
        uint8_t amount = old[s[row]];
        unsigned target = pot_index(move(s, row)) + 1;
        s[target] = (uint8_t)(s[target] + amount);
    }
    return 0;
}

/* Only the byte ranges are cached. Re-decode each descriptor on commit
 * to keep stack usage independent of the number of strips. */
struct packet {
    const uint8_t *descriptors;
    const uint8_t *pool;
    uint32_t count;
};

struct strip {
    uint32_t shuttle;
    uint32_t start;
    uint32_t length;
};

static inline struct strip decode(const struct packet *packet, uint32_t i)
{
    const uint8_t *d = packet->descriptors + STRIP_SIZE * i;
    return (struct strip) {
        .shuttle = d[0],
        .start = read32(d + 1),
        .length = read32(d + 5)
    };
}

/* On success the packet is safe to replay and the result fits in cap.
 * Don't report capacity until every descriptor has passed. */
static int32_t validate(struct packet *packet, const uint8_t *p,
                        uint32_t n, uint32_t cap)
{
    if (n < 2)
        return SHORT_HEADER;

    uint32_t count = read16(p);
    uint32_t header = 2 + count * STRIP_SIZE;
    if (header > n)
        return SHORT_HEADER;

    packet->count = count;
    packet->descriptors = p + 2;
    packet->pool = p + header;

    /* Both the end of a strip and the total can exceed UINT32_MAX.
     * The sum of 65535 valid lengths is strictly below 2^47. */
    uint32_t pool_size = n - header;
    uint64_t total = 0;
    for (uint32_t i = 0; i < count; ++i) {
        struct strip d = decode(packet, i);
        if (d.shuttle >= SHUTTLES)
            return BAD_SHUTTLE;
        if ((uint64_t)d.start + d.length > pool_size)
            return BAD_SPAN;
        total += d.length;
    }

    if (total > cap)
        return NO_ROOM;
    return (int32_t)total;
}

static inline uint8_t print_strip(const uint8_t *restrict src,
                                  uint8_t *restrict dst,
                                  uint32_t length, uint8_t tint)
{
    for (uint32_t i = 0; i < length; ++i) {
        uint8_t printed = src[i] ^ tint;
        dst[i] = printed;
        tint = (uint8_t)(tint + printed + 1);
    }
    return tint;
}

int32_t ds_pull(uint8_t *restrict s, const uint8_t *restrict p, uint32_t n,
                uint8_t *restrict q, uint32_t cap)
{
    struct packet packet;
    int32_t size = validate(&packet, p, n, cap);
    if (size < 0)
        return size;

    uint32_t written = 0;
    for (uint32_t i = 0; i < packet.count; ++i) {
        struct strip d = decode(&packet, i);
        unsigned row = 2 * d.shuttle;

        /* Empty strips still move. Avoid even q + 0 when q is null. */
        if (d.length != 0) {
            const uint8_t *src = packet.pool + d.start;
            unsigned t = pot_index(s[row]) + 1;
            s[t] = print_strip(src, q + written, d.length, s[t]);
            written += d.length;
        }
        move(s, row);
    }
    return size;
}
