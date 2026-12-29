// `tasks:`, one thread for each. What the compiler has made sure of: no two of them are lent the same thing, but for the way in the middle of a line, and that is only touched here, with the lock.
// So whatever two threads do to each other is done with the lock, one after the other, and all that lies in between is one thread's own. That is why each run is a run of the plain loop: LLP 0068.030.
// The steps are numbers for `run`: a task's turn is its own number, and line j has four from n + 4j on: has something been sent, leave, is all that came taken, arrive.
#if !CORES_ || defined JS_HOST                              // JavaScript may only be called, and only be told of a stop, on its own thread
#define tasks_once_(...) 0
#elif defined UNIT && UNIT != 0
HIDDEN bool tasks_once_(Turns_ *run, void *given, u32 n, u32 lines, const u8 *ways, const bool *there, u8 *const *gave);
#else
enum { TASKS_MOST_ = 32, TASKS_LOOKS_ = 2000 };
typedef struct Tasks_crew_ {
    Turns_ *run; void *given; u32 n, lines; const u8 *ways; u8 *const *gave;
    pthread_mutex_t lock;
    u32 asleep, idle; bool over;                            // these belong to who has the lock
    _Atomic bool there[TASKS_MOST_ / 2];                     // is something on this way? It only changes with the lock, and may be looked at without
    struct Tasks_hand_ { struct Tasks_crew_ *crew; u32 me; pthread_cond_t called; pthread_t thread; } hands[TASKS_MOST_];
} Tasks_crew_;
#ifdef TASKS_LOG                                            // for tests: in which order everything was done, so that the plain loop can do it again
static _Atomic u32 tasks_tickets_; static u32 tasks_log_[TASKS_LOG];
#ifndef TASKS_DELAY
#define TASKS_DELAY ((void)0)
#endif
#define TASKS_NOTED_(step) (TASKS_DELAY, tasks_log_[atomic_fetch_add(&tasks_tickets_, 1) % (TASKS_LOG)] = (step))
#else
#define TASKS_NOTED_(step) ((void)0)
#endif
static bool tasks_ask_(Tasks_crew_ *c, u32 step) { c->run(c->given, step, step + 1); return *c->gave[step]; }
static bool tasks_wakes_(Tasks_crew_ *c, u32 who) {                     // whoever hears `true` calls it, best without the lock, which it wants first of all
    bool was = c->asleep >> who & 1;
    if (was) c->asleep &= ~(1u << who), c->idle--;
    return was;
}
static void tasks_call_(Tasks_crew_ *c, u32 who) { pthread_cond_signal(&c->hands[who].called); }
// What can go on its way or arrive for this task does so. Only this thread touches the two halves that it asks about.
static bool tasks_carry_(Tasks_crew_ *c, u32 me, bool locked) {
    bool any = 0;
    for (u32 j = 0; j < c->lines; j++) for (u32 in = 0; in < 2; in++) {
        if (c->ways[2 * j + in] != me || atomic_load_explicit(&c->there[j], memory_order_relaxed) != in || !tasks_ask_(c, c->n + 4 * j + 2 * in)) continue;
        if (!locked) pthread_mutex_lock(&c->lock);
        u32 step = c->n + 4 * j + 2 * in + 1;
        TASKS_NOTED_(c->n + 2 * j + in);
        c->run(c->given, step, step + 1);
        atomic_store_explicit(&c->there[j], !in, memory_order_relaxed);
        u32 other = c->ways[2 * j + !in]; bool sleeps = tasks_wakes_(c, other);
        if (!locked) pthread_mutex_unlock(&c->lock);
        if (sleeps) tasks_call_(c, other);
        any = 1;
    }
    return any;
}
static void *tasks_run_(void *hand) {
    struct Tasks_hand_ *h = hand; Tasks_crew_ *c = h->crew; const u32 me = h->me;
    for (bool awake = 1;;) {
        if (tasks_carry_(c, me, 0)) awake = 1;
        if (awake) {
            TASKS_NOTED_(me);
            c->run(c->given, me, me + 1);
            awake = !*c->gave[me];
            continue;
        }
        for (u32 k = 0; k < TASKS_LOOKS_; k++) {                   // often there is more very soon
            bool any = 0;
            for (u32 j = 0; j < c->lines; j++) for (u32 in = 0; in < 2; in++) any |= c->ways[2 * j + in] == me && atomic_load_explicit(&c->there[j], memory_order_relaxed) == in && tasks_ask_(c, c->n + 4 * j + 2 * in);
            if (any) break;
            REST_;
        }
        pthread_mutex_lock(&c->lock);
        if (tasks_carry_(c, me, 1)) { awake = 1; pthread_mutex_unlock(&c->lock); continue; }
        c->asleep |= 1u << me, c->idle++;
        if (c->idle == c->n) {                              // nothing can be carried, because each has looked, and whoever changed a way since then has woken the other side
            c->over = 1;
            for (u32 k = 0; k < c->n; k++) tasks_call_(c, k);
        }
        while (c->asleep >> me & 1 && !c->over) pthread_cond_wait(&h->called, &c->lock);
        bool over = c->over;
        pthread_mutex_unlock(&c->lock);
        if (over) return 0;
    }
}
static void *tasks_begin_(void *hand) {                          // nobody begins before all are there
    Tasks_crew_ *c = ((struct Tasks_hand_ *)hand)->crew;
    pthread_mutex_lock(&c->lock);
    bool over = c->over;
    pthread_mutex_unlock(&c->lock);
    return over ? 0 : tasks_run_(hand);
}
// Gives false if there can't be so many threads, or if somebody waits for a stop in here. Then nothing has happened yet, and the plain loop does it all.
__attribute__((noinline)) HIDDEN bool tasks_once_(Turns_ *run, void *given, u32 n, u32 lines, const u8 *ways, const bool *there, u8 *const *gave) {
    const char *said = getenv("LASER_HANDS");
    if (catch_ || said && atol(said) < 2) return 0;
    Tasks_crew_ c = { .run = run, .given = given, .n = n, .lines = lines, .ways = ways, .gave = gave, .lock = PTHREAD_MUTEX_INITIALIZER };
    for (u32 j = 0; j < lines; j++) c.there[j] = there[j];    // something may lie there from before
    pthread_attr_t a;
    if (pthread_attr_init(&a)) return 0;
    pthread_attr_setstacksize(&a, 8 << 20);
    u32 made = 0;
    pthread_mutex_lock(&c.lock);
    for (; made < n; made++) {
        struct Tasks_hand_ *h = &c.hands[made];
        h->crew = &c, h->me = made;
        if (pthread_cond_init(&h->called, 0)) break;
        if (pthread_create(&h->thread, &a, tasks_begin_, h)) { pthread_cond_destroy(&h->called); break; }
    }
    c.over = made < n;
    pthread_mutex_unlock(&c.lock);
    for (u32 k = 0; k < made; k++) pthread_join(c.hands[k].thread, 0), pthread_cond_destroy(&c.hands[k].called);
    pthread_attr_destroy(&a);
    return made == n;
}
#endif
