// @ref LLP 0006.043.000#4-record — strict gateway prototype gate before words/proof.
#include "inflate_msg.h"

/* The table builder below is an altered, compact adaptation of Mark Adler's
 * inftrees.c (zlib / zlib-ng). Copyright (C) 1995-2024 Mark Adler.
 * It is not the upstream source. See LICENSE.zlib for its distribution terms. */
static const uint16_t length_base[31] = {
    3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,
    115,131,163,195,227,258,0,0};
static const uint8_t length_op[31] = {
    16,16,16,16,16,16,16,16,17,17,17,17,18,18,18,18,19,19,19,19,
    20,20,20,20,21,21,21,21,16,64,64};
static const uint16_t distance_base[32] = {
    1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,
    1025,1537,2049,3073,4097,6145,8193,12289,16385,24577,0,0};
static const uint8_t distance_op[32] = {
    16,16,16,16,17,17,18,18,19,19,20,20,21,21,22,22,23,23,24,24,
    25,25,26,26,27,27,28,28,29,29,64,64};
static const uint8_t order[19] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15};

typedef struct {
    uint32_t lit[852], dist[592], pre[128];
    uint16_t lens[320], work[288];
} Tables;
_Static_assert(sizeof(Tables) <= GATEWAY_TABLE_BYTES, "scratch budget");

/* Entry: [value:16][op:8][consumed bits:8]. op=0 literal/precode,
 * 16+extra match, 32 EOB, 64 invalid, 1..15 subtable index width. */
static uint32_t entry(uint32_t bits, uint32_t op, uint32_t val) {
    return bits | (op << 8) | (val << 16);
}

static int build_table(uint32_t kind, const uint16_t *lens, uint32_t codes,
    uint32_t *table, uint32_t *root_bits, uint16_t *work, uint32_t capacity) {
    uint32_t count[16], offs[16];
    for (uint32_t i = 0; i < 16; i++) count[i] = 0;
    for (uint32_t i = 0; i < codes; i++) {
        /* Internal lengths come only from 3-bit precode fields or validated
         * precode symbols 0..15. Zero counts never enter the Kraft sum. */
        if (lens[i]) count[lens[i]]++;
    }
    uint32_t max = 15;
    while (max && !count[max]) max--;
    if (!max) {
        if (kind != 2) return 0;
        table[0] = table[1] = entry(1,64,0);
        *root_bits = 1;
        return 1;
    }
    uint32_t min = 1;
    while (!count[min]) min++;
    uint32_t root = *root_bits;
    if (root > max) root = max;
    if (root < min) root = min;
    int32_t left = 1;
    for (uint32_t i = 1; i <= 15; i++) {
        left = (left << 1) - (int32_t)count[i];
        if (left < 0) return 0;
    }
    if (left && (kind == 0 || max != 1)) return 0;
    offs[1] = 0;
    for (uint32_t i = 1; i < 15; i++) offs[i+1] = offs[i] + count[i];
    for (uint32_t i = 0; i < codes; i++) {
        if (lens[i]) work[offs[lens[i]]++] = (uint16_t)i;
    }
    uint32_t huff = 0, sym = 0, len = min, curr = root, drop = 0;
    uint32_t low = UINT32_MAX, used = 1u << root, mask = used - 1;
    uint32_t next = 0, previous_size = 0;
    if (used > capacity) return 0;
    uint32_t done = 0;
    while (!done) {
        uint32_t symbol = work[sym], op = 0, val = symbol;
        if (kind == 1) {
            if (symbol == 256) { op = 32; val = 0; }
            if (symbol > 256) {
                op = length_op[symbol-257]; val = length_base[symbol-257];
            }
        }
        if (kind == 2) { op = distance_op[symbol]; val = distance_base[symbol]; }
        uint32_t item = entry(len-drop, op, val);
        uint32_t incr = 1u << (len-drop), fill = 1u << curr;
        previous_size = fill;
        while (fill) {
            fill -= incr;
            table[next + (huff >> drop) + fill] = item;
        }
        incr = 1u << (len-1);
        while (huff & incr) incr >>= 1;
        if (incr) huff = (huff & (incr-1)) + incr;
        else huff = 0;
        sym++;
        count[len]--;
        if (!count[len]) {
            if (len == max) done = 1;
            else len = lens[work[sym]];
        }
        if (!done && len > root && (huff & mask) != low) {
            drop = root;
            next += previous_size;
            curr = len-drop;
            left = (int32_t)(1u << curr);
            while (curr+drop < max) {
                left -= (int32_t)count[curr+drop];
                if (left <= 0) break;
                curr++;
                left <<= 1;
            }
            used += 1u << curr;
            if (used > capacity) return 0;
            low = huff & mask;
            table[low] = entry(root,curr,next);
        }
    }
    if (huff) table[next+huff] = entry(len-drop,64,0);
    *root_bits = root;
    return 1;
}

/* Layout/alias annotations, not intrinsics: a single byte-aligned little-endian
 * scalar transfer. The word version uses an adjusted base + LDR/STR X. */
typedef struct __attribute__((packed,may_alias)) { uint64_t value; } Unaligned64;
static uint64_t load64(const uint8_t *p) { return ((const Unaligned64 *)p)->value; }
static void store64(uint8_t *p, uint64_t x) {
    ((Unaligned64 *)p)->value = x;
}
static void copy16(uint8_t *dst, const uint8_t *src) {
    uint64_t lo = load64(src), hi = load64(src+8);
    store64(dst,lo); store64(dst+8,hi);
}
static void copy_bytes(uint8_t *restrict dst, const uint8_t *restrict src, uint32_t n) {
    uint32_t i = 0;
    while (n-i >= 16) { copy16(dst+i,src+i); i += 16; }
    while (n-i >= 8) { store64(dst+i,load64(src+i)); i += 8; }
    while (i < n) { dst[i] = src[i]; i++; }
}

typedef struct {
    const uint8_t *src;
    uint64_t hold;
    uint32_t pos, n, bits, bad;
} Reader;

static void refill(Reader *r, uint32_t need) {
    if (r->bits < need && r->n-r->pos >= 8) {
        uint32_t bytes = (63-r->bits) >> 3;
        r->hold |= load64(r->src+r->pos) << r->bits;
        r->pos += bytes;
        r->bits += bytes*8;
    }
    while (r->bits < need && r->pos < r->n) {
        r->hold |= (uint64_t)r->src[r->pos++] << r->bits;
        r->bits += 8;
    }
    if (r->bits < need) r->bad = 1;
}
static uint32_t take(Reader *r, uint32_t n) {
    refill(r,n);
    uint32_t val = (uint32_t)r->hold & ((1u<<n)-1);
    r->hold >>= n;
    if (!r->bad) r->bits -= n;
    return val;
}
static uint32_t symbol(Reader *r, const uint32_t *table, uint32_t root) {
    refill(r,root);
    if (r->bad) return entry(1,64,0);
    uint32_t item = table[(uint32_t)r->hold & ((1u<<root)-1)];
    uint32_t bits = item & 255, op = (item>>8) & 255;
    r->hold >>= bits; r->bits -= bits;
    if (op && op < 16) {
        refill(r,op);
        if (r->bad) return entry(1,64,0);
        item = table[(item>>16) + ((uint32_t)r->hold & ((1u<<op)-1))];
        bits = item & 255;
        r->hold >>= bits; r->bits -= bits;
    }
    return item;
}

#include "fixed_tables.h"

static int dynamic(Reader *r, Tables *t, uint32_t *lb, uint32_t *db) {
    uint32_t nl = take(r,5)+257, nd = take(r,5)+1, nc = take(r,4)+4;
    if (r->bad || nl > 286) return 0;
    for (uint32_t i = 0; i < 19; i++) t->lens[i] = 0;
    for (uint32_t i = 0; i < nc; i++) t->lens[order[i]] = (uint16_t)take(r,3);
    uint32_t pb = 7;
    if (r->bad || !build_table(0,t->lens,19,t->pre,&pb,t->work,128)) return 0;
    uint32_t i = 0;
    while (i < nl+nd && !r->bad) {
        uint32_t item = symbol(r,t->pre,pb), val = item>>16;
        if (((item>>8)&255) != 0) return 0;
        if (val < 16) t->lens[i++] = (uint16_t)val;
        else {
            uint32_t repeat, previous = 0;
            if (val == 16) {
                if (!i) return 0;
                previous = t->lens[i-1]; repeat = take(r,2)+3;
            } else if (val == 17) repeat = take(r,3)+3;
            else repeat = take(r,7)+11;
            if (repeat > nl+nd-i) return 0;
            while (repeat) { t->lens[i++] = (uint16_t)previous; repeat--; }
        }
    }
    if (r->bad || !t->lens[256]) return 0;
    *lb = 9; *db = 6;
    return build_table(1,t->lens,nl,t->lit,lb,t->work,852) &&
        build_table(2,t->lens+nl,nd,t->dist,db,t->work,592);
}

static int match(GatewayState *s, uint8_t *dst, uint32_t out,
    uint32_t cap, uint32_t dist, uint32_t len) {
    if (len > cap-out || dist > s->window || dist > out+s->have) return 0;
    uint32_t i = 0;
    if (dist > out) {
        uint32_t back = dist-out;
        uint32_t old = len < back ? len : back;
        uint32_t index = (s->next+s->window-back) & (s->window-1);
        uint32_t first = s->window-index;
        if (first > old) first = old;
        copy_bytes(dst+out,s->history+index,first);
        copy_bytes(dst+out+first,s->history,old-first);
        i = old;
    }
    if (dist >= 16) {
        while (len-i >= 16) { copy16(dst+out+i,dst+out+i-dist); i += 16; }
    }
    if (dist >= 8) {
        while (len-i >= 8) {
            store64(dst+out+i,load64(dst+out+i-dist)); i += 8;
        }
    } else if (len-i >= 8) {
        /* Seed exactly eight recurrence bytes, then repeat an initialized
         * 8-byte block at a multiple of the true distance. */
        uint32_t stop = i+8;
        while (i < stop) { dst[out+i] = dst[out+i-dist]; i++; }
        uint32_t adjusted = dist;
        while (adjusted < 8) adjusted += dist;
        while (len-i >= 8) {
            store64(dst+out+i,load64(dst+out+i-adjusted)); i += 8;
        }
    }
    while (i < len) { dst[out+i] = dst[out+i-dist]; i++; }
    return 1;
}

static uint32_t fast_symbol(uint64_t *hold, uint32_t *bits,
    const uint32_t *table, uint32_t root) {
    uint32_t item = table[(uint32_t)*hold & ((1u<<root)-1)];
    uint32_t used = item&255, op = (item>>8)&255;
    *hold >>= used; *bits -= used;
    if (op && op < 16) {
        item = table[(item>>16) + ((uint32_t)*hold & ((1u<<op)-1))];
        used = item&255;
        *hold >>= used; *bits -= used;
    }
    return item;
}

/* No source padding: the eight-byte refill is guarded. 272 output bytes
 * admit a 258-byte match rounded up to eight, including short-distance seeds.
 * Each loop starts with >=48 reservoir bits; a whole token uses <=48. */
static int fast(GatewayState *s, Reader *r, uint8_t *dst, uint32_t *made,
    uint32_t cap, const uint32_t *lt, const uint32_t *dt, uint32_t lb, uint32_t db) {
    uint32_t out = *made, pos = r->pos, bits = r->bits;
    uint64_t hold = r->hold;
    int status = 0;
    while (r->n-pos >= 8 && cap-out >= 272 && !status) {
        if (bits < 48) {
            uint32_t bytes = (63-bits)>>3;
            hold |= load64(r->src+pos) << bits;
            pos += bytes; bits += bytes*8;
        }
        uint32_t item = fast_symbol(&hold,&bits,lt,lb);
        uint32_t op = (item>>8)&255, val = item>>16;
        if (op == 0) dst[out++] = (uint8_t)val;
        else if (op&16) {
            uint32_t extra = op&15;
            uint32_t len = val + ((uint32_t)hold & ((1u<<extra)-1));
            hold >>= extra; bits -= extra;
            item = fast_symbol(&hold,&bits,dt,db); op = (item>>8)&255;
            extra = op&15;
            uint32_t dist = (item>>16) + ((uint32_t)hold & ((1u<<extra)-1));
            hold >>= extra; bits -= extra;
            if (!(op&16) || dist > s->window || dist > out+s->have) status = -1;
            else if (dist > out) {
                if (!match(s,dst,out,cap,dist,len)) status = -1;
                out += len;
            } else {
                uint32_t i = 0, adjusted = dist;
                if (dist < 8) {
                    while (i < 8) { dst[out+i] = dst[out+i-dist]; i++; }
                    while (adjusted < 8) adjusted += dist;
                }
                if (dist >= 16) {
                    while (i < len) { copy16(dst+out+i,dst+out+i-dist); i += 16; }
                } else {
                    while (i < len) {
                        store64(dst+out+i,load64(dst+out+i-adjusted)); i += 8;
                    }
                }
                out += len;
            }
        } else if (op&32) status = 1;
        else status = -1;
    }
    r->pos = pos; r->hold = hold; r->bits = bits; *made = out;
    return status;
}

static int64_t message(GatewayState *s, Reader *r, uint8_t *dst,
    uint32_t cap, Tables *t) {
    if (!s->header_seen) {
        uint32_t cmf = take(r,8), flg = take(r,8);
        uint32_t check = (cmf<<8)+flg;
        for (uint32_t i = 0; i < 3; i++) check = (check&31)+(check>>5);
        if (check == 31) check = 0;
        if (r->bad || (cmf&15) != 8 || (cmf>>4) > 7 || (flg&32) ||
            check != 0) return -1;
        s->window = 1u << ((cmf>>4)+8); s->header_seen = 1;
    }
    uint32_t out = 0, ended = 0;
    while (!r->bad) {
        uint32_t header = take(r,3), type = header>>1;
        if (r->bad || (header&1) || type == 3) return -1;
        if (type == 0) {
            take(r,r->bits&7);
            uint32_t len = take(r,16), inv = take(r,16);
            if (r->bad || (len^inv) != 65535 || len > cap-out) return -1;
            /* Return prefetched whole bytes to the exact stored-block cursor. */
            r->pos -= r->bits>>3; r->bits = 0; r->hold = 0;
            if (len > r->n-r->pos) return -1;
            if (len) copy_bytes(dst+out,r->src+r->pos,len);
            r->pos += len; out += len; ended = len == 0;
        } else {
            const uint32_t *lt = fixed_lit, *dt = fixed_dist;
            uint32_t lb = 9, db = 5;
            if (type == 2) {
                if (!dynamic(r,t,&lb,&db)) return -1;
                lt = t->lit; dt = t->dist;
            }
            uint32_t eob = 0;
            while (!eob && !r->bad) {
                if (r->n-r->pos >= 8 && cap-out >= 272) {
                    int status = fast(s,r,dst,&out,cap,lt,dt,lb,db);
                    if (status < 0) return -1;
                    if (status > 0) { eob = 1; break; }
                }
                uint32_t item = symbol(r,lt,lb), op = (item>>8)&255, val = item>>16;
                if (op == 0) {
                    if (out == cap || r->bad) return -1;
                    dst[out++] = (uint8_t)val;
                } else if (op&16) {
                    uint32_t len = val + take(r,op&15);
                    item = symbol(r,dt,db); op = (item>>8)&255;
                    if (!(op&16)) return -1;
                    uint32_t dist = (item>>16) + take(r,op&15);
                    if (r->bad || !match(s,dst,out,cap,dist,len)) return -1;
                    out += len;
                } else if (op&32) eob = 1;
                else return -1;
            }
            ended = 0;
        }
        if (!r->bad && r->pos == r->n && !r->bits) {
            if (!ended) return -1;
            return (int64_t)out;
        }
    }
    return -1;
}

void laser_gateway_reset(GatewayState *s) {
    s->have = 0; s->next = 0; s->window = 32768;
    s->header_seen = 0; s->poisoned = 0;
}
int64_t laser_gateway_message(GatewayState *s, const uint8_t *src,
    size_t n, uint8_t *dst, size_t cap, void *tables, size_t table_bytes) {
    if (s->poisoned) return -1;
    if (n > GATEWAY_LIMIT || cap > GATEWAY_LIMIT || table_bytes < sizeof(Tables)) {
        s->poisoned = 1; return -1;
    }
    Reader r = {src,0,0,(uint32_t)n,0,0};
    int64_t result = message(s,&r,dst,(uint32_t)cap,(Tables *)tables);
    if (result < 0) { s->poisoned = 1; return -1; }
    uint32_t made = (uint32_t)result;
    if (!made) return result;
    uint32_t keep = made < s->window ? made : s->window;
    uint32_t start = made-keep, first = s->window-s->next;
    if (first > keep) first = keep;
    copy_bytes(s->history+s->next,dst+start,first);
    copy_bytes(s->history,dst+start+first,keep-first);
    s->next = (s->next+keep) & (s->window-1);
    s->have = s->have+keep < s->window ? s->have+keep : s->window;
    return result;
}
uint32_t laser_gateway_history(const GatewayState *s, uint8_t *dst) {
    uint32_t index = (s->next+s->window-s->have) & (s->window-1);
    for (uint32_t i = 0; i < s->have; i++) dst[i] = s->history[(index+i)&(s->window-1)];
    return s->have;
}
