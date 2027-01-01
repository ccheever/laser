// Lists that grow. Only programs that have some include this.
#define LISTS 1
#ifdef PROVE                                                // what a record says of its elements: a prover is told, and what was drawn is made so
#define PROVED(...) __VA_ARGS__
#define DRAWN(...)
#else
#define PROVED(...)
#define DRAWN(...) __VA_ARGS__
#endif
#ifdef SHIP
#define FACT(...)
#else
#define FACT(...) __VA_ARGS__
#endif
#ifdef INSIDE                                               // bounded.py: the elements are in the list itself
#define SHORT(at) pick_odd(1)
#define more_(l, want, size) ({ bool ok_ = (want) <= MOST; if (ok_) { __CPROVER_assert((want) <= ROOM_, "unwinding of a list"); __CPROVER_assume((want) <= ROOM_); (l)->room = ROOM_; } ok_; })
#define FULL(l, n) (__builtin_expect((l)->room - (l)->len < (u64)(n), 0) && !more_((l), (l)->len + (u64)(n), sizeof *(l)->p))
#else
#ifdef SHIP
#define SHORT(at) 0
#ifdef AGAIN                                                // js.py has its own, which know what a call has asked for
#define PIECE_(bytes) (bytes)
static inline void *again_(void *p, u64 used, u64 was, u64 bytes) { return AGAIN(p, bytes); }
static inline void free_(void *p, u64 was) { GIVE_BACK(p); }
#else
#include "pieces.h"
#endif
#else
#define PIECE_(bytes) (bytes)
// While a law runs, a list moves each time it grows, what it leaves behind is spoiled, and at the end nothing may be left over.
#define SHORT(at) (pick_odd(1) && (poor_ = (at)))           // memory runs out only where somebody is waiting for that
static u32 poor_;                                           // where it did in this run
typedef struct Block_ { struct Block_ *next, **back; u64 bytes, even; } Block_;
static Block_ *blocks_;
static void free_(void *p, u64 was) {
    if (!p) return;
    Block_ *b = (Block_ *)p - 1;
    *b->back = b->next;
    if (b->next) b->next->back = b->back;
    memset(b, 0xdd, sizeof *b + b->bytes);
    free(b);
}
static void *again_(void *p, u64 used, u64 was, u64 bytes) {
    Block_ *b = malloc(sizeof *b + bytes);
    if (!b) return 0;
    *b = (Block_){ blocks_, &blocks_, bytes, 0 };
    if (blocks_) blocks_->back = &b->next;
    blocks_ = b;
    memset(b + 1, 0xcd, bytes);
    if (p) memcpy(b + 1, p, used), free_(p, was);
    return b + 1;
}
static bool left_(void) { bool any = blocks_; while (blocks_) free_(blocks_ + 1, 0); return any; }
#endif
// Whether so many bytes can be asked for at all, with what may stand in front of them. The product may not fit into 64 bits, and a machine of 32 bits takes fewer.
static inline bool fits_(u64 n, u64 size) { return n * (size >> 16) < 1ull << 40 && n * size <= (size_t)-1 - 64; }
// Room for so many in all.
#ifdef SHIP
// It hears what a list has and not where it is. So C can keep a list that no other function sees in registers. It is not `cold`:
// C often sees that the first `add` has to come here, and took all that follows for cold too.
typedef struct { void *p; u64 room; } Grown_;
__attribute__((noinline, preserve_most)) static Grown_ more_(void *p, u64 len, u64 room, u64 want, u64 size) {
    if (want > LIMIT_(size) || !fits_(want, size)) return (Grown_){0, 0};
    u64 was = room * size;
    room *= 2;
    room = room < want ? want : room;
    room = room < 4 ? 4 : room > LIMIT_(size) ? LIMIT_(size) : room;
    if (!fits_(room, size)) room = want;
    u64 bytes = PIECE_(room * size);
    return (Grown_){again_(p, len * size, was, bytes), bytes > room * size && size ? bytes / size : room};      // at least four elements fit, so what they take still says which size the piece has
}
#define FULL(l, n) (__builtin_expect((l)->room - (l)->len < (u64)(n), 0) && ({ Grown_ grown_ = more_((l)->p, (l)->len, (l)->room, (l)->len + (u64)(n), sizeof *(l)->p); if (grown_.p) (l)->p = grown_.p, (l)->room = (u32)grown_.room; !grown_.p; }))
#else
__attribute__((cold, noinline)) static bool more_(void *list, u64 want, u64 size) {
    struct { void *p; u32 len, room; } *l = list;
    if (want > LIMIT_(size) || !fits_(want, size)) return 0;
    u64 room = l->room * 2ull;
    room = room < want ? want : room;
    room = room < 4 ? 4 : room > LIMIT_(size) ? LIMIT_(size) : room;
    if (!fits_(room, size)) room = want;
    u64 bytes = PIECE_(room * size);
    void *p = again_(l->p, l->len * size, l->room * size, bytes);
    if (!p) return 0;
    l->p = p, l->room = (u32)(bytes > room * size && size ? bytes / size : room);       // at least four elements fit, so what they take still says which size the piece has
    return 1;
}
#define FULL(l, n) (__builtin_expect((l)->room - (l)->len < (u64)(n), 0) && !more_((l), (l)->len + (u64)(n), sizeof *(l)->p))
#endif
#endif
// So many of one value more, and there is room for them. A large one goes word by word: Clang copies a record that nobody has looked into
// by way of the stack, each time.
#define FILL(l, n, v) do { \
    __typeof__(*(l).p) v_ = (v), *to_ = (l).p + (l).len; const u64 n_ = (n); \
    enum { S_ = sizeof v_, W_ = S_ <= 8 || S_ % 4 ? 0 : S_ % 8 ? 4 : 8 }; \
    typedef __typeof__(__builtin_choose_expr(W_ == 8, (u64)0, (u32)0)) Word_ __attribute__((may_alias)); \
    Word_ w_[W_ ? S_ / W_ : 1]; \
    if (W_) memcpy(w_, &v_, W_ ? S_ : 0); \
    for (u64 i_ = 0; i_ < n_; i_++) { if (W_) for (u32 j_ = 0; j_ < S_ / (W_ ? W_ : 1); j_++) ((Word_ *)(to_ + i_))[j_] = w_[j_]; else to_[i_] = v_; } \
    (l).len += n_; \
} while (0)
