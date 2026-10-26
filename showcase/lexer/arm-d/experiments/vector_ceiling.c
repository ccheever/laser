// @ref LLP 0002.003#118-s4-the-route — unverified ceiling; no new specification or pools.
// The generated arm-(c) translation supplies the unchanged cold helpers.
#define main vector_unused_main
#include "vector-c-base.h"
#undef main
#include <arm_neon.h>

typedef struct { uint64_t ident, digit, space, quote, newline; } Masks;
#ifndef VECTOR_BLOCKS
#define VECTOR_BLOCKS 0
#endif
#ifndef VECTOR_SCALAR
#define VECTOR_SCALAR 0
#endif
#if VECTOR_BLOCKS || VECTOR_SCALAR
typedef struct {
    const uint8_t *src;
    size_t n, base;
    Masks blocks[VECTOR_BLOCKS+1];
} MaskStore;
#else
typedef Masks MaskStore;
#endif

static inline uint64_t nibble_mask(uint8x16_t v) {
    return vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(v), 4)), 0);
}
static inline uint8x16_t letters(uint8x16_t v) {
    return vcltq_u8(vsubq_u8(vorrq_u8(v, vdupq_n_u8(32)), vdupq_n_u8(97)), vdupq_n_u8(26));
}
static inline void classify(const uint8_t *src, size_t n, Masks *m) {
    for (size_t i = 0; i < (n+15)/16; ++i) {
        uint8x16_t v = vld1q_u8(src+16*i);
        uint8x16_t d = vcltq_u8(vsubq_u8(v, vdupq_n_u8(48)), vdupq_n_u8(10));
        uint8x16_t hyphen = vandq_u8(vceqq_u8(v, vdupq_n_u8(45)), letters(vld1q_u8(src+16*i+1)));
        m[i] = (Masks){
            nibble_mask(vorrq_u8(vorrq_u8(letters(v), d), vorrq_u8(vceqq_u8(v, vdupq_n_u8(95)), hyphen))),
            nibble_mask(d),
            nibble_mask(vorrq_u8(vceqq_u8(v, vdupq_n_u8(32)), vceqq_u8(v, vdupq_n_u8(9)))),
            nibble_mask(vorrq_u8(vceqq_u8(v, vdupq_n_u8(34)), vceqq_u8(v, vdupq_n_u8(92)))),
            nibble_mask(vceqq_u8(v, vdupq_n_u8(10)))};
    }
    m[(n+15)/16] = (Masks){0, 0, 0, UINT64_MAX, UINT64_MAX};
}

// kind 0/1/2 scans a run; 3/4 finds a quote-or-escape/newline.
static inline size_t mask_end(MaskStore *m, size_t p, size_t end, int kind) {
#if VECTOR_SCALAR
    while (p < end) {
        uint8_t c = m->src[p];
        bool yes = kind == 0 ? (f_word(c) || (c == '-' && f_letter(m->src[p+1]))) :
                   kind == 1 ? f_digit(c) : kind == 2 ? f_space(c) :
                   kind == 3 ? (c != '"' && c != '\\') : c != '\n';
        if (!yes) break;
        ++p;
    }
    return p;
#else
    while (p < end) {
#if VECTOR_BLOCKS
        size_t block = p/16;
        size_t base = block & ~(size_t)(VECTOR_BLOCKS-1);
        if (m->base != base) {
            size_t bytes = m->n-16*base;
            if (bytes > 16*VECTOR_BLOCKS) bytes = 16*VECTOR_BLOCKS;
            classify(m->src+16*base, bytes, m->blocks);
            m->base = base;
        }
        const Masks *b = m->blocks+block-base;
#else
        const Masks *b = m+p/16;
#endif
        uint64_t bits = kind == 0 ? ~b->ident : kind == 1 ? ~b->digit :
                        kind == 2 ? ~b->space : kind == 3 ? b->quote : b->newline;
        bits >>= 4*(p&15);
        if (bits) {
            size_t q = p + __builtin_ctzll(bits)/4;
            return q < end ? q : end;
        }
        p = (p|15)+1;
    }
    return end;
#endif
}

static inline void put(t0 *toks, t2 *s, uint32_t kind, size_t begin, size_t end, size_t col) {
    if (!s->f1) {
        toks->ptr[s->f0++] = (t1){(uint32_t)begin, (uint32_t)end, s->f3, (uint32_t)(col<<8)|kind};
    }
}

static uint32_t walk_line(t4 b, MaskStore *m, size_t end, size_t i, t2 *s, t0 *toks, uint32_t *bad) {
    while (i < end) {
        i = mask_end(m, i, end, 2);
        if (i == end) break;
        uint8_t c = b.ptr[i];
        if (c == '/' && f_at(b, i+1) == '/') break;
        size_t begin = i;
        *bad = (uint32_t)(begin-s->f4+1);
        size_t vendor = c == '-' ? f_vendor_end(b, i, end) : i;
        uint32_t kind;
        if (f_letter(c) || c == '_' || vendor > i) {
            i = vendor > i ? vendor : mask_end(m, i, end, 0);
            kind = 1;
        } else if (f_digit(c)) {
            i = mask_end(m, i, end, 1);
            if (i+1 < end && b.ptr[i] == '.' && f_digit(b.ptr[i+1]))
                i = mask_end(m, i+1, end, 1);
            bool exponent = false;
            if (i < end && (b.ptr[i] == 'e' || b.ptr[i] == 'E')) {
                size_t j = i+1;
                if (j < end && (b.ptr[j] == '+' || b.ptr[j] == '-')) ++j;
                if (j < end && f_digit(b.ptr[j])) {
                    exponent = true;
                    i = mask_end(m, j, end, 1);
                }
            }
            if (exponent && f_number_overflows(b, begin, i)) return 3;
            kind = 2;
        } else if (c == '"') {
            ++i;
            bool closed = false;
            while (i < end) {
                i = mask_end(m, i, end, 3);
                if (i == end) break;
                uint8_t ch = b.ptr[i++];
                if (ch == '"') { closed = true; break; }
                if (i == end) return 4;
                uint8_t escaped = b.ptr[i++];
                if (escaped != 'n' && escaped != 't' && escaped != '"' &&
                    escaped != '\\' && escaped != '`' && escaped != '$') return 4;
            }
            if (!closed) return 5;
            kind = 3;
        } else if (c == '`') {
            t5 result = f_template_end(b, i, end, s->f0, toks);
            if (!result.tag) return 6;
            i = result.u.v1.f0;
            kind = 4;
        } else if (c == '#') {
            ++i;
            while (i < end && f_hex(b.ptr[i])) ++i;
            size_t count = i-begin-1;
            if (!((count == 3 || count == 4 || count == 6 || count == 8) &&
                  !f_word(f_at(b, i)) && f_at(b, i) != '-')) return 7;
            kind = 5;
        } else {
            kind = f_punct(c, i+1 < end ? b.ptr[i+1] : 0);
            if (!kind) return 7;
            i += kind <= 22 ? 2 : 1;
            if (c == '(' || c == '[' || c == '{') ++s->f2;
            if ((c == ')' || c == ']' || c == '}') && s->f2) --s->f2;
        }
        if (s->f5 == 0) s->f6 = kind;
        if (s->f5 == 1) s->f7 = kind;
        ++s->f5;
        put(toks, s, kind, begin, i, begin-s->f4+1);
    }
    return 0;
}

struct vector_out { size_t ntok, nref, consumed; };

struct vector_out vector_ceiling(const uint8_t *src, size_t n, t1 *tokens,
                                 size_t cap, t7 *refusals, MaskStore *m) {
#if VECTOR_BLOCKS || VECTOR_SCALAR
    m->src = src;
    m->n = n;
    m->base = SIZE_MAX;
#else
    classify(src, n, m);
#endif
    t4 b = {(uint8_t *)src, n};
    t0 toks = {tokens, cap, cap};
    t9 levels[5794], saved[5794];
    t2 s = {0};
    size_t count = 1, consumed = n;
    levels[0] = (t9){0, true};
    while (s.f4 < n) {
        ++s.f3;
        size_t physical_end = mask_end(m, s.f4, n, 4);
        size_t next = physical_end < n ? physical_end+1 : n;
        size_t end = f_trimmed_end(b, s.f4, physical_end);
        size_t pos = mask_end(m, s.f4, end, 2);
        bool tab = false;
        for (size_t j = s.f4; j < pos; ++j) tab |= src[j] == 9;
        if (pos == end || (src[pos] == '/' && f_at(b, pos+1) == '/')) {
            s.f4 = next;
            continue;
        }
        size_t indent = pos-s.f4;
        if (s.f2 && !indent && f_declaration(b, pos, end)) {
            s.f2 = 0;
            if (!s.f1 && s.f0) {
                t1 last = tokens[s.f0-1];
                tokens[s.f0++] = (t1){last.f1, last.f1, last.f2,
                    ((last.f3>>8)+last.f1-last.f0)<<8|6};
            } else put(&toks, &s, 6, s.f4, s.f4, 1);
        }
        size_t saved_count = count, saved_depth = s.f2;
        memcpy(saved, levels, count*sizeof(t9));
        uint32_t refusal = 0, bad = 1;
        if (!s.f2) {
            if (tab) refusal = 1;
            else if (indent > levels[count-1].f0) {
                levels[count++] = (t9){indent, true};
                put(&toks, &s, 7, s.f4, s.f4, 1);
            } else if (indent < levels[count-1].f0) {
                size_t popped = 0;
                bool attributes = false;
                while (indent < levels[count-1].f0) {
                    attributes = levels[count-1].f1;
                    --count; ++popped;
                }
                if (popped == 1 && indent > levels[count-1].f0 && attributes)
                    levels[count++] = (t9){indent, true};
                else {
                    for (size_t j = 0; j < popped; ++j) put(&toks, &s, 8, s.f4, s.f4, 1);
                    for (size_t j = 0; j < count; ++j) levels[j].f1 = false;
                    if (indent != levels[count-1].f0) refusal = 2;
                }
            }
        }
        s.f5 = s.f6 = s.f7 = 0;
        if (!refusal) refusal = walk_line(b, m, end, pos, &s, &toks, &bad);
        if (refusal) {
            count = saved_count;
            memcpy(levels, saved, count*sizeof(t9));
            s.f2 = s.f5 ? 0 : saved_depth;
            refusals[s.f1++] = (t7){refusal, s.f3, bad};
            if (s.f1 == 20) { consumed = next; break; }
        } else {
            if (s.f6 != 1 || s.f7 != 33)
                for (size_t j = 0; j < count; ++j) levels[j].f1 = false;
            if (!s.f2) put(&toks, &s, 6, end, end, end-s.f4+1);
        }
        s.f4 = next;
    }
    if (!s.f1) {
        ++s.f3;
        for (size_t j = 1; j < count; ++j) put(&toks, &s, 8, n, n, 1);
        put(&toks, &s, 9, n, n, 1);
    }
    return (struct vector_out){s.f1 ? 0 : s.f0, s.f1, consumed};
}
