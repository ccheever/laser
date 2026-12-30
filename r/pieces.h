// Where lists get their memory from. Small pieces that a list gave back stay with the thread, by size, and the next list of about that size takes one: a program that makes and ends many small
// lists would otherwise spend a quarter of its time in `malloc`. A piece of up to 4 KB has a power of two bytes, so its size says where it belongs, and nothing has to be written in front of it.
// `used` is how much of a piece there is to keep, `was` how large it is, and `bytes` how large the new one, after PIECE_.
// A thread keeps at most 32 of each size, some 260 KB in all, and gives them back when it ends.
#if defined __has_feature
#if __has_feature(address_sanitizer) || __has_feature(thread_sanitizer)      // these want to see each piece come and go
#ifndef KEEP_PIECES                                          // for tests/pieces.py
#define PLAIN_PIECES
#endif
#endif
#endif
#if defined __wasm__ || defined PLAIN_PIECES
#define PIECE_(bytes) (bytes)
static inline void *again_(void *p, u64 used, u64 was, u64 bytes) { return realloc(p, bytes); }
static inline void free_(void *p, u64 was) { free(p); }
#else
enum { PIECES_ = 9, KEEPS_ = 32, LARGE_ = 16 << (PIECES_ - 1) };              // 16, 32, … 4096 bytes
#define KIND_(bytes) ((bytes) <= 16 ? 0u : 60u - (u32)__builtin_clzll((bytes) - 1))
#define PIECE_(bytes) ((bytes) <= LARGE_ ? 16ull << KIND_(bytes) : (bytes))
#if defined UNIT && UNIT != 0                               // the main unit has them, so what one unit gives back another one can take
HIDDEN void *again_(void *p, u64 used, u64 was, u64 bytes);
HIDDEN void free_(void *p, u64 was);
#else
#ifndef HIDDEN
#define HIDDEN static
#endif
#include <pthread.h>
typedef struct Piece_ { struct Piece_ *next; } Piece_;
typedef struct { Piece_ *first[PIECES_]; u32 many[PIECES_]; } Pieces_;
// They hang on a key, which says when a thread ends. A Mac may free a `_Thread_local` before that, so there the key is all there is. On Linux one stays until the end, and is faster to find.
static pthread_key_t pieces_key_; static bool pieces_can_;
#ifdef __linux__
static _Thread_local Pieces_ *mine_;
#define pieces_() mine_
#define MINE_(t) (mine_ = (t))
#else
#define pieces_() (pieces_can_ ? (Pieces_ *)pthread_getspecific(pieces_key_) : 0)
#define MINE_(t) ((void)0)
#endif
static void pieces_end_(void *all) {
    Pieces_ *t = all;
    for (u32 k = 0; k < PIECES_; k++) for (Piece_ *x = t->first[k], *next; x; x = next) next = x->next, free(x);
    free(t);
    MINE_(0);
}
__attribute__((constructor)) static void pieces_make_(void) { pieces_can_ = !pthread_key_create(&pieces_key_, pieces_end_); }
__attribute__((destructor)) static void pieces_gone_(void) { if (pieces_can_) pieces_can_ = 0, pthread_key_delete(pieces_key_); }     // a library that is unloaded can't be called when a thread ends
__attribute__((cold, noinline)) static Pieces_ *pieces_new_(void) {
    Pieces_ *t = pieces_can_ ? calloc(1, sizeof *t) : 0;
    if (t && pthread_setspecific(pieces_key_, t)) free(t), t = 0;
    MINE_(t);
    return t;
}
// A list of many megabytes gets large pages from Linux if somebody asks. Then it is filled much faster, and reading in no order finds its pages sooner.
#ifdef __linux__
#include <sys/mman.h>
static void *wide_(void *p, u64 bytes) {
    u64 at = ((u64)p + 65535) & ~65535ull;                  // the start of a page, however large pages are
    if (p && bytes >= 4 << 20) madvise((void *)at, ((u64)p + bytes - at) & ~65535ull, 14);
    return p;
}
#else
#define wide_(p, bytes) (p)
#endif
HIDDEN void free_(void *p, u64 was) {
    if (was <= LARGE_) {
        Pieces_ *t = pieces_(); u32 k = KIND_(was);
        if ((t || (t = pieces_new_())) && t->many[k] < KEEPS_) { ((Piece_ *)p)->next = t->first[k], t->first[k] = p, t->many[k]++; return; }
    }
    free(p);
}
HIDDEN void *again_(void *p, u64 used, u64 was, u64 bytes) {
    if (was > LARGE_) return wide_(realloc(p, bytes), bytes);
    void *q = 0;
    if (bytes <= LARGE_) {
        Pieces_ *t = pieces_(); u32 k = KIND_(bytes);
        if (t && t->first[k]) q = t->first[k], t->first[k] = t->first[k]->next, t->many[k]--;
    }
    if (!q && !(q = wide_(malloc(bytes), bytes))) return 0;
    if (was) memcpy(q, p, used), free_(p, was);
    return q;
}
#endif
#endif
