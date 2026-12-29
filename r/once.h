// `at once`: turns of a loop, or calls, that run at the same time. The compiler has made sure that none of them sees what another one changes. So what
// is left to do here is to hand them out, to wait until all are done, and to report the stop that comes first in the plain order.
typedef void Turns_(void *given, u32 from, u32 to);
#if defined __wasm__ || defined JS_DOOR && defined LISTS    // no threads there. And what a call from JavaScript asks for is kept in one list, which only one thread may change
#define CORES_ 0
#else
#define CORES_ 1
#endif
#ifdef __wasm__                                             // so the turns run one after the other
#define once_(run, given, n, sure) run(given, 0, n)
#elif defined UNIT && UNIT != 0                             // the main unit has the pool
HIDDEN u64 many_(Turns_ *run, void *given, u32 n, u32 sure, u32 mild);
#define once_(run, given, n, sure) ((n) <= (sure) ? run(given, 0, n) : (void)many_(run, given, n, sure, 0))
#else
#ifndef HIDDEN
#define HIDDEN static
#endif
#include <pthread.h>
#include <setjmp.h>
#include <stdatomic.h>
#include <time.h>
#include <unistd.h>
#if defined __aarch64__
#define REST_ __builtin_arm_yield()
#elif defined __x86_64__
#define REST_ __builtin_ia32_pause()
#else
#define REST_ ((void)0)
#endif
typedef struct Catch_ { jmp_buf out; u32 turn; } Catch_;
_Noreturn static void caught_(int code) { _longjmp(catch_->out, code); }
#if EAGER + 0 == 2                                          // for tests: the first turns are tried here, and the others are handed out however short they are
enum { MOST_HANDS = 256, SLOTS = 1024, SPIN = 3000, NEAR = 64 << 10, SHORT_ = 0, WORTH = 0, CHUNK = 1 };
#else
enum { MOST_HANDS = 256, SLOTS = 1024, SPIN = 3000, NEAR = 64 << 10, SHORT_ = 1000, WORTH = 30000, CHUNK = 20000 };     // the last three are nanoseconds: what is too short for the clock, and what is worth waking somebody
#endif
#ifdef __APPLE__
#include <os/lock.h>
typedef os_unfair_lock Lock_;
#define LOCK_(l) os_unfair_lock_lock(l)
#define UNLOCK_(l) os_unfair_lock_unlock(l)
#define LOCKS_ OS_UNFAIR_LOCK_INIT
#else
typedef pthread_mutex_t Lock_;
#define LOCK_(l) pthread_mutex_lock(l)
#define UNLOCK_(l) pthread_mutex_unlock(l)
#define LOCKS_ PTHREAD_MUTEX_INITIALIZER
#endif

// What there is to do. It lies in the frame of whoever waits for it.
typedef struct Work_ {
    Turns_ *run; void *given; u64 end, chunk;
    _Atomic u64 next, first;                                // the next turn that nobody has, and the first that stopped, with the reason below it
    struct Work_ *before, *after; bool open;                // these belong to whoever has the lock of the owner
    _Atomic u32 inside;                                     // how many others are at it
    struct Slot_ *owner;
} Work_;
// One for each thread that has handed something out. They stay for good, so somebody who comes late can still look at one.
static struct Slot_ {
    Lock_ lock; Work_ *oldest, *newest; _Atomic u32 open;
    _Atomic bool asleep, taken; bool counted; const char *low; pthread_cond_t done;     // `low`: where the stack of this thread begins, or where it first came here
} __attribute__((aligned(128))) slots_[SLOTS];
static _Thread_local struct Slot_ *me_;
// Those who are asleep, and those who aren't. Changes only with the lock, which nobody needs as long as all have something to do.
static struct {
    pthread_mutex_t lock; pthread_cond_t more; pthread_key_t gone;
    u32 asleep, called, all; _Atomic u32 hands, busy, open, slots;
} pool_ = { .lock = PTHREAD_MUTEX_INITIALIZER, .more = PTHREAD_COND_INITIALIZER };
static bool backwards_;                                     // for tests: if the order can be seen, the compiler has missed something

#ifdef __aarch64__                                          // the clock of the processor itself, because asking the system takes longer than a small loop
static inline u64 now_(void) { u64 t; __asm__ volatile("mrs %0, cntvct_el0" : "=r"(t)); return t; }
static inline double nanos_(u64 t) { u64 f; __asm__("mrs %0, cntfrq_el0" : "=r"(f)); return (double)t * 1e9 / (double)f; }
#else
static u64 now_(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return (u64)t.tv_sec * 1000000000u + (u64)t.tv_nsec; }
static inline double nanos_(u64 t) { return (double)t; }
#endif
static void gone_(void *slot) { atomic_store(&((struct Slot_ *)slot)->taken, 0); }
__attribute__((cold, noinline)) static void first_(void) {
    pthread_mutex_lock(&pool_.lock);
    if (!pool_.hands) {
        const char *said = getenv("LASER_HANDS"); long n = said ? atol(said) : sysconf(_SC_NPROCESSORS_ONLN);
        for (u32 k = 0; k < SLOTS; k++) slots_[k].lock = (Lock_)LOCKS_, pthread_cond_init(&slots_[k].done, 0);
        pthread_key_create(&pool_.gone, gone_);
        backwards_ = n < 0; pool_.hands = n < 1 ? 1 : n > MOST_HANDS ? MOST_HANDS : (u32)n;
    }
    pthread_mutex_unlock(&pool_.lock);
}
// A place of its own for this thread, or none if there are too many.
__attribute__((cold, noinline)) static struct Slot_ *slot_(void) {
    for (u32 k = 0; k < SLOTS; k++) if (!atomic_exchange(&slots_[k].taken, 1)) {
        u32 n = atomic_load(&pool_.slots);
        while (n < k + 1 && !atomic_compare_exchange_weak(&pool_.slots, &n, k + 1));
        me_ = &slots_[k]; me_->low = 0, me_->counted = 0; pthread_setspecific(pool_.gone, me_);
        return me_;
    }
    return 0;
}

static void shut_(Work_ *w) {
    if (!w->open) return;
    struct Slot_ *s = w->owner;
    *(w->before ? &w->before->after : &s->oldest) = w->after; *(w->after ? &w->after->before : &s->newest) = w->before;
    w->open = 0; atomic_fetch_sub_explicit(&s->open, 1, memory_order_relaxed); atomic_fetch_sub_explicit(&pool_.open, 1, memory_order_relaxed);
}

// Some turns, one after the other. Gives ALL_, or the turn that led out of the loop, or where these began and why one of them stopped.
#define ALL_ (~0ull)
enum { OUT_ = -1 };
_Noreturn HIDDEN void ended_(u32 turn) { catch_->turn = turn; _longjmp(catch_->out, OUT_); }
__attribute__((noinline)) static u64 part_(Turns_ *run, void *given, u32 from, u32 to) {
    Catch_ here, *was = catch_;
    int code = _setjmp(here.out);
    if (!code) catch_ = &here, run(given, from, to);
    catch_ = was;
    return !code ? ALL_ : code == OUT_ ? (u64)here.turn << 32 : (u64)from << 32 | (u32)code;
}

// Parts are handed out in order. So when one stops, all before it are done or in somebody's hands, and none after it has to begin.
__attribute__((noinline)) static void turns_(Work_ *w) {
    for (;;) {
        u64 from = atomic_fetch_add_explicit(&w->next, w->chunk, memory_order_relaxed);
        if (from >= w->end || from > atomic_load_explicit(&w->first, memory_order_relaxed) >> 32) break;
        u64 mine = part_(w->run, w->given, (u32)from, (u32)(w->end - from > w->chunk ? from + w->chunk : w->end)), least = mine == ALL_ ? 0 : atomic_load(&w->first);
        while (mine < least && !atomic_compare_exchange_weak(&w->first, &least, mine));
    }
}

// Something that another thread has begun, the oldest first, because that is the largest if work is cut into halves.
__attribute__((noinline)) static bool help_(void) {
    if (!atomic_load_explicit(&pool_.open, memory_order_relaxed)) return 0;
    u32 n = atomic_load(&pool_.slots), from = me_ ? (u32)(me_ - slots_) : 0;
    for (u32 k = 1; k <= n; k++) {
        struct Slot_ *s = &slots_[(from + k) % n];
        if (!atomic_load_explicit(&s->open, memory_order_relaxed)) continue;
        LOCK_(&s->lock);
        while (s->oldest && atomic_load_explicit(&s->oldest->next, memory_order_relaxed) >= s->oldest->end) shut_(s->oldest);
        Work_ *w = s->oldest;
        if (w) atomic_fetch_add_explicit(&w->inside, 1, memory_order_relaxed);
        UNLOCK_(&s->lock);
        if (!w) continue;
        turns_(w);
        if (atomic_fetch_sub(&w->inside, 1) == 1 && atomic_load(&s->asleep)) {     // `w` may be gone by now
            pthread_mutex_lock(&pool_.lock);
            pthread_cond_signal(&s->done);
            pthread_mutex_unlock(&pool_.lock);
        }
        return 1;
    }
    return 0;
}

static void *hand_(void *unused) {
    (void)unused;
    struct Slot_ *me = slot_();
    if (me) me->counted = 1, me->low = (const char *)__builtin_frame_address(0);
#ifdef JS_DEEP
    js_room_();
#endif
    for (;;) {
        while (help_());
        for (u32 k = 0; k < SPIN && !atomic_load_explicit(&pool_.open, memory_order_relaxed); k++) REST_;      // whoever is asleep takes long to come, and often there is more very soon
        if (atomic_load(&pool_.open)) continue;
        pthread_mutex_lock(&pool_.lock);
        pool_.busy--;
        if (atomic_load(&pool_.open)) pool_.busy++;
        else {
            pool_.asleep++;
            while (!pool_.called) pthread_cond_wait(&pool_.more, &pool_.lock);
            pool_.called--;                                 // whoever called has already counted it as busy, and no longer as asleep
        }
        pthread_mutex_unlock(&pool_.lock);
    }
    return 0;
}

// Wake so many, or make them, as long as there are cores without work. Who sleeps while waiting is not busy, so there may be more threads than cores.
__attribute__((noinline)) static void wake_(u64 many) {
    u32 call = 0;
    pthread_mutex_lock(&pool_.lock);
    for (; many && pool_.busy < pool_.hands; many--) {
        if (pool_.asleep) { pool_.asleep--, pool_.called++, pool_.busy++, call++; continue; }
        pthread_attr_t a; pthread_t t;
        if (pool_.all >= 2 * pool_.hands || pthread_attr_init(&a)) break;
        pthread_attr_setstacksize(&a, (8 << 20) + NEAR), pthread_attr_setdetachstate(&a, PTHREAD_CREATE_DETACHED);
        bool made = !pthread_create(&t, &a, hand_, 0);
        pthread_attr_destroy(&a);
        if (!made) break;
        pool_.all++, pool_.busy++;
    }
    pthread_mutex_unlock(&pool_.lock);
    while (call--) pthread_cond_signal(&pool_.more);
}

// Until nobody is left in there. Who waits helps others, as long as its own stack is nearly empty: so the stack is at most NEAR deeper than in the plain order.
__attribute__((noinline)) static void wait_(Work_ *w) {
    bool near = me_->low - (const char *)__builtin_frame_address(0) < NEAR;
    while (atomic_load_explicit(&w->inside, memory_order_acquire)) {
        if (near && help_()) continue;
        for (u32 k = 0; k < SPIN && atomic_load_explicit(&w->inside, memory_order_relaxed) && !(near && atomic_load_explicit(&pool_.open, memory_order_relaxed)); k++) REST_;
        if (!atomic_load_explicit(&w->inside, memory_order_acquire)) break;
        if (near && atomic_load(&pool_.open)) continue;
        pthread_mutex_lock(&pool_.lock);
        atomic_store(&me_->asleep, 1);
        pool_.busy--;                                       // its place is free for somebody else, so that no core stands still
        while (atomic_load(&w->inside)) pthread_cond_wait(&me_->done, &pool_.lock);
        pool_.busy++;
        atomic_store(&me_->asleep, 0);
        pthread_mutex_unlock(&pool_.lock);
    }
}

// So many turns are cheap for sure, and are done before anybody looks at the clock. With 0 each turn is a call that is worth it.
#ifdef EAGER                                                // for tests: each turn may go to another thread
#define once_(run, given, n, sure) ((n) < 2 ? run(given, 0, n) : (void)many_(run, given, n, (sure) && EAGER + 0 == 2, 0))
#else
#define once_(run, given, n, sure) ((n) <= (sure) ? run(given, 0, n) : (void)many_(run, given, n, sure, 0))
#endif
// With `mild` nothing stops here: it gives how many turns are done, in the upper half, and a 1 below that if turns after those have left something behind too. `mild` is 2 if a turn
// may lead out: then the parts stay small, because all that are at work when one does have worked for nothing.
__attribute__((noinline)) HIDDEN u64 many_(Turns_ *run, void *given, u32 n, u32 sure, u32 mild) {
    const u64 done = (u64)n << 32;
#if !CORES_
    if (mild) return 0;
    run(given, 0, n); return done;
#endif
    if (!pool_.hands) first_();
    struct Slot_ *me = me_ ? me_ : pool_.hands < 2 ? 0 : slot_();
    if (!me) {
        u64 least = ALL_, got;
        if (!backwards_) { if (!mild) run(given, 0, n); return mild ? 0 : done; }
        for (u32 k = n; k-- > 0;) if (!mild) run(given, k, k + 1); else if ((got = part_(run, given, k, k + 1)) < least) least = got;
        return least == ALL_ ? done : least >> 32 << 32 | 1;
    }
    Work_ w = { .run = run, .given = given, .end = n, .chunk = 1, .next = 0, .first = ALL_, .owner = me };
    u32 at = 0;
    for (u64 step = sure; sure; step *= 8) {
        u32 to = n - at > step ? at + (u32)step : n;
        u64 began = now_(), got = ALL_;
        if (mild) got = part_(run, given, at, to); else run(given, at, to);
        double t = nanos_(now_() - began);
        if (got != ALL_) return got >> 32 << 32 | 1;
        u64 did = to - at; at = to;
        if (at == n) return done;
        if (t <= SHORT_) continue;
        u64 left = n - at, even = left / (pool_.hands * 64ull);
        if (t * (double)left / (double)did < WORTH) { if (!mild) run(given, at, n); return mild ? (u64)at << 32 : done; }
        w.chunk = (u64)((double)did * CHUNK / t) + 1;
        if (w.chunk < even && mild < 2) w.chunk = even;
        break;
    }
    w.next = at;
    if (!me->low) me->low = (const char *)__builtin_frame_address(0);
    LOCK_(&me->lock);
    *(me->newest ? &me->newest->after : &me->oldest) = &w; w.before = me->newest; me->newest = &w; w.open = 1;
    atomic_fetch_add_explicit(&me->open, 1, memory_order_relaxed); atomic_fetch_add(&pool_.open, 1);
    UNLOCK_(&me->lock);
    bool outside = !me->counted;
    if (outside) me->counted = 1, atomic_fetch_add(&pool_.busy, 1);
    if (atomic_load(&pool_.busy) < pool_.hands) wake_((w.end - at - 1) / w.chunk);
    turns_(&w);
    LOCK_(&me->lock);
    shut_(&w);
    UNLOCK_(&me->lock);
    wait_(&w);
    if (outside) me->counted = 0, atomic_fetch_sub(&pool_.busy, 1);
    if (w.first == ALL_) return done;
    if (!mild) stops((int)(u32)w.first);
    return w.first >> 32 << 32 | 1;
}
#endif
// Do these lie apart? If not, the turns run one after the other.
#include "tasks.h"
#include "adds.h"
