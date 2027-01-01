// What turns add to the same thing: see adds.py. Each part of the turns has words of its own, and a copy of each list, which are added up at the end.
#define COUNT_(a, b) ((a) < (b) ? (b) - (a) < 0xffffffffu ? (u32)((b) - (a)) : 0xffffffffu : 0)
#ifdef EAGER
#define ONCE_LEAST(sure) 1
#define EAGER_ (EAGER + 0 != 2)
#else
#define EAGER_ 0
#define ONCE_LEAST(sure) (sure)
#endif

// A checked sum: what goes up and what goes down, each without a sign. If the first value and all that goes up fit, no order can make it stop, and the same for down.
typedef struct { u64 up, dn; bool over; } Sum_;
#define SUM_JOIN(r, s) ((r).up += (s).up, (r).dn += (s).dn, (r).over |= (s).over | (r).up < (s).up | (r).dn < (s).dn)
#define SUM_FITS(was, r, low, top) (!(r).over && (__int128)(was) + (r).up <= (top) && (__int128)(was) - (r).dn >= (low))
#define ADDS_WORD(to, over, v) (to += (v))
#define ADDS_OVER(to, over, v) ({ u64 v_ = (v); to += v_; over |= to < v_; })
// For an element. If all that is ever added fits, there is nothing to look at before the end. ONE is for a copy that all threads share.
#define ADDS_WRAP(t, p, v, op, at) ({ t r_; (void)__builtin_##op##_overflow(*(p), v, &r_); *(p) = r_; })
#define ADDS_CHECK(t, p, v, op, at) ({ t r_; if (__builtin_expect(__builtin_##op##_overflow(*(p), v, &r_), 0)) stops(at); *(p) = r_; })
#define ADDS_WRAP_ONE(t, p, v, op, at) ((void)__atomic_fetch_##op((t *)(p), v, __ATOMIC_RELAXED))
#define ADDS_CHECK_ONE(t, p, v, op, at) ({ t r_; if (__builtin_expect(__builtin_##op##_overflow(__atomic_fetch_##op((t *)(p), v, __ATOMIC_RELAXED), v, &r_), 0)) stops(at); })
#define LEAST_(t, xs) ({ const __typeof__(*(xs).p) *p_ = HIDDEN_((xs).p); t r_ = (xs).len ? p_[0] : 0; for (u32 i_ = 0; i_ < (xs).len; i_++) r_ = p_[i_] < r_ ? p_[i_] : r_; r_; })
#define MOST_(t, xs) ({ const __typeof__(*(xs).p) *p_ = HIDDEN_((xs).p); t r_ = (xs).len ? p_[0] : 0; for (u32 i_ = 0; i_ < (xs).len; i_++) r_ = p_[i_] > r_ ? p_[i_] : r_; r_; })

// Copies of a list. One that nobody works with waits for the next part of the turns. All stay until the end, and `all` leads through them.
typedef struct Copy_ { struct Copy_ *all, *free; u64 even[6]; } Copy_;                   // and then the elements
#define COPY_OF(c) ((void *)((c) + 1))
#define ANEW_ __asm__ volatile("" : : : "memory")            // what others have written is looked up, and C doesn't know what it is: then it may make vectors of sums and products of it, see rows.py
typedef struct { void *real; Copy_ *all, *free; u64 nothing; u32 len, size, lock; bool one; } Copies_;
#if !CORES_
#define ahead_once_(run, given, was, size, lists, n, sure, leads) 0
static inline Copies_ copies_(void *real, u32 len, u32 size, u64 nothing, u64 work, bool lent) { return (Copies_){0}; }
static inline void *copy_take_(Copies_ *c, int at) { return 0; }
static inline void copy_back_(Copies_ *c, void *p) {}
static inline void copies_end_(Copies_ *c) {}
static inline void adds_lock_(u32 *l) {}
static inline void adds_open_(u32 *l) {}
_Noreturn static inline void ended_none_(void) { stops(0); }
#define ended_(turn) ended_none_()
#else
#include <sched.h>
static inline void adds_lock_(u32 *l) { for (u32 k = 0; __atomic_exchange_n(l, 1, __ATOMIC_ACQUIRE); k++) if (k > 100) sched_yield(); }
static inline void adds_open_(u32 *l) { __atomic_store_n(l, 0, __ATOMIC_RELEASE); }
#if defined UNIT && UNIT != 0
_Noreturn HIDDEN void ended_(u32 turn);
HIDDEN Copies_ copies_(void *real, u32 len, u32 size, u64 nothing, u64 work, bool lent);
HIDDEN void *copy_take_(Copies_ *c, int at);
HIDDEN void copy_back_(Copies_ *c, void *p);
HIDDEN void copies_end_(Copies_ *c);
HIDDEN u32 ahead_once_(Turns_ *run, void *given, const void *was, u32 size, u32 lists, u32 n, u32 sure, bool leads);
#else
#ifndef SMALL_COPY
#define SMALL_COPY 32768
#endif
// One copy for all threads, if it is large and there are few turns for it: then each part would spend its time with clearing and adding up. Its elements change with atomic instructions.
HIDDEN Copies_ copies_(void *real, u32 len, u32 size, u64 nothing, u64 work, bool lent) {
    if (!pool_.hands) first_();
    return (Copies_){ .real = real, .nothing = nothing, .len = len, .size = size, .one = !lent && len * (u64)size > SMALL_COPY && len * (u64)size * pool_.hands > work };
}
HIDDEN void *copy_take_(Copies_ *c, int at) {
    adds_lock_(&c->lock);
    Copy_ *x = c->one ? c->all : c->free;
    if (x && !c->one) c->free = x->free;
    if (x) { adds_open_(&c->lock); return COPY_OF(x); }
    if (!c->one) adds_open_(&c->lock);                      // or others wait until the one is there
    u64 bytes = c->len * (u64)c->size + sizeof(Copy_);
    x = c->nothing ? malloc(bytes) : calloc(1, bytes);
    if (x && c->nothing && c->len) {                        // of a list without elements there is nothing to fill
        u8 *p = COPY_OF(x);
        memcpy(p, &c->nothing, c->size);
        for (u64 n = c->size, all = c->len * n; n < all; n *= 2) memcpy(p + n, p, n < all - n ? n : all - n);
    }
    if (!c->one) adds_lock_(&c->lock);
    if (x) x->all = c->all, c->all = x;
    adds_open_(&c->lock);
    if (!x) stops(at);
    return COPY_OF(x);
}
HIDDEN void copy_back_(Copies_ *c, void *p) {
    if (c->one) return;
    Copy_ *x = (Copy_ *)p - 1;
    adds_lock_(&c->lock);
    x->free = c->free, c->free = x;
    adds_open_(&c->lock);
}
HIDDEN void copies_end_(Copies_ *c) {
    for (Copy_ *x = c->all, *next; x; x = next) next = x->all, free(x);
    c->all = c->free = 0;
}
// The turns go ahead of the plain loop. Gives how many are done, with all that they add and nothing else. If one led out or stopped, others after it may have added something. So all of
// them begin anew, up to that one. `was` is what they had been given,
// or nothing if they add to nothing. The lists stand first in there.
HIDDEN u32 ahead_once_(Turns_ *run, void *given, const void *was, u32 size, u32 lists, u32 n, u32 sure, bool leads) {
    for (;;) {
        u64 got = many_(run, given, n, EAGER_ ? 0 : ONCE_LEAST(sure), 1 + leads);
        if (!was || !(u32)got) return (u32)(got >> 32);
        for (u32 k = 0; k < lists; k++) copies_end_((Copies_ *)given + k);
        memcpy(given, was, size);
        if (!(n = (u32)(got >> 32))) return 0;
    }
}
#endif
#endif
