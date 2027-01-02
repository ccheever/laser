// Look for choices that break a law, then for the smallest ones. All that a law was given, and every bit of luck,
#ifdef __clang__
#pragma clang diagnostic push                               // somebody has written this, and here C may do what it always does
#pragma clang diagnostic ignored "-Weverything"
#endif
// is one tape of choices, so a failure can be played again, and zero is always the dull choice. Functions end in a `_`,
// because an `extern` one may well be called `now` or `next`.
#include <setjmp.h>
#include <time.h>
#include <sys/mman.h>
enum { TAPE = 1 << 16, KEPT = 4096, OLDER = 1 << 30 };
typedef struct { u64 v; u32 arg; u8 kind; } Choice;
enum { BITS_, ANY, ODD, LEN };
static Choice tape[TAPE];
static struct { Choice *c; u32 n; } kept[KEPT];
static u32 len, at, keeps, rare, fresh, endless, ends, theirs;
static u8 seen[BLOCKS];
static u64 rng = 88172645463325252u, tried;
static jmp_buf out;
static u64 next_(void) { return rng ^= rng << 13, rng ^= rng >> 7, rng ^= rng << 17; }
static double clock_of(clockid_t which) { struct timespec t; clock_gettime(which, &t); return t.tv_sec + t.tv_nsec / 1e9; }
// The time that this process worked, so that a busy machine does not make an answer weaker. Waiting counts a little.
static double now_(void) {
    static double start;
    if (start == 0) start = clock_of(CLOCK_MONOTONIC);
    double work = clock_of(CLOCK_PROCESS_CPUTIME_ID), waited = (clock_of(CLOCK_MONOTONIC) - start) / 8;
    return work > waited ? work : waited;
}
_Noreturn static void stops(int code) { ends = deep; _longjmp(out, era ? OLDER : code); }
static bool deep_;                                          // slow, and it didn't take long but went deep
_Noreturn static void slow(int at) { deep_ = steps <= 1u << 26; stops(SLOW << 24 | at); }

static u64 made_(u32 kind, u32 arg) {
    u64 r = next_(), top = kind == BITS_ && arg < 64 ? (1ull << arg) - 1 : ~0ull;
    if (kind == ANY) return r % (arg ? arg : 1);
    if (kind == ODD) return rare && r % rare == 0 ? 1 + next_() % arg : 0;
    if (kind == LEN) return r % 8 ? next_() % ((arg < 9 ? arg : 9) + 1) : next_() % (arg + 1);
    switch (next_() % 9) {
    case 0: case 1: return r % 8 & top;
    case 2: return r & 255 & top;
    case 3: return (words[r % WORDS] + next_() % 3 - 1) & top;
    case 4: return ((1ull << r % arg) + next_() % 3 - 1) & top;
    case 5: return at ? (tape[next_() % at].v + next_() % 3 - 1) & top : 0;
    case 6: return ((r % 8 << words[next_() % WORDS] % arg) | (next_() % 3 ? next_() % 4 : words[next_() % WORDS])) & top;
    case 7: return (top - r % 4) & top;
    default: return r & top;
    }
}
static u64 pick_(u32 kind, u32 arg) {
    if (at >= TAPE) stops(MANY << 24);
    u64 most = kind == BITS_ ? arg < 64 ? (1ull << arg) - 1 : ~0ull : kind == ANY ? (arg ? arg - 1 : 0) : arg;
    u64 v = at < len ? tape[at].v : fresh ? made_(kind, arg) : 0;
    if (v > most) v = most == ~0ull ? v : v % (most + 1);
    if (most > 255 || kind == LEN) endless = 1;
    if (at >= len) len = at + 1;
    tape[at++] = (Choice){ v, arg, (u8)kind };
    return v;
}
static u64 next_unique(void) { pick_word(1); return 0x5bd1e99500000000ull + at; }      // each choice is one further along the tape
static void same_luck(bool again) { static u32 from; if (again) at = from; else from = at; }
static u64 pick_word(u32 bits) { return pick_(BITS_, bits); }
static u32 pick_any(u32 n) { return (u32)pick_(ANY, n); }
static u32 pick_turn(u32 n) { return at < TAPE / 2 ? pick_any(n) : 0; }      // which task is next. If there were too many, they take turns from here on
// What somebody else has written. A model lets interrupts in until this is some number, so after many of them it takes those of the program.
static u64 pick_theirs(u32 bits) {
    u64 v = pick_word(bits), x = ++theirs * 0x9e3779b97f4a7c15u;
    if (theirs <= 1000) return v;
    x = (x ^ x >> 32) * 0xbf58476d1ce4e5b9u, endless = 1;   // mixed well, or each place of a loop would only ever get some of them
    return words[(x ^ x >> 29) % WORDS] & ~0ull >> (64 - bits);
}
static __attribute__((unused)) void too_many_(void) { stops(MANY << 24); }
static u32 pick_odd(u32 n) { return (u32)pick_(ODD, n); }
static u32 pick_len(u32 most) { return (u32)pick_(LEN, most); }

// Something so large that it has memory of its own: zeros again each time, and only what somebody touches is there.
static __attribute__((unused)) void *zeros_(void *was, size_t bytes) {
    void *p = mmap(was, bytes, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE | (was ? MAP_FIXED : 0), -1, 0);
    if (p == MAP_FAILED) printf("no room for %zu bytes\n", bytes), exit(2);
    return p;
}

#ifdef SOUGHT
static u32 from_;                                           // if this is a place, only what is called there counts
#endif
static int once_(void (*law)(void)) {
    at = 0, steps = 0, looked = 0, era = 0, deep = 0, theirs = 0, tried++;
#ifdef LISTS
    poor_ = 0;
#endif
#ifdef JUNK
    junk = pick_(BITS_, 64);
#endif
    int why = _setjmp(out);
    if (!why) law();
#ifdef LISTS
    if (left_() && !why) why = LEFT << 24;
#endif
    era = 0;
    if (at < len) len = at;
#ifdef SOUGHT
    if (why && from_ && (!ends || trail[(ends - 1) & 255].at != from_)) return 0;       // it was called from somewhere else
#endif
    return why == OLDER ? 0 : why;                          // the version before this one stopped, so it says nothing
}
static bool news_(void) {
    bool any = 0;
    for (u32 i = 0; i < BLOCKS; i++) if (hits[i]) {
        u8 b = 1 << (hits[i] < 4 ? hits[i] - 1 : hits[i] < 8 ? 3 : hits[i] < 16 ? 4 : hits[i] < 64 ? 5 : hits[i] < 512 ? 6 : 7);
        if (!(seen[i] & b)) seen[i] |= b, any = 1;
        hits[i] = 0;
    }
    return any;
}
static void keep_(void) {
    u32 k = keeps < KEPT ? keeps++ : (u32)(next_() % KEPT);
    free(kept[k].c);
    kept[k].c = malloc((len + 1) * sizeof *tape), kept[k].n = len;
    memcpy(kept[k].c, tape, len * sizeof *tape);
}
static void change_(void) {
    for (u32 n = 1 + next_() % 4; n-- && len;) {        u32 i = (u32)(next_() % len), m;
        switch (next_() % 6) {
        case 0: len = i; break;                                                         // go on in another way from here
        case 1: m = 1 + (u32)(next_() % 8); if (i + m <= len) memmove(tape + i, tape + i + m, (len - i - m) * sizeof *tape), len -= m; break;
        case 2: tape[i].v = 0; break;
        case 3: m = (u32)(next_() % len); if (tape[m].kind == tape[i].kind) tape[i].v = tape[m].v; break;
        default: at = i, tape[i].v = tape[i].kind == ODD ? 1 + next_() % tape[i].arg : made_(tape[i].kind, tape[i].arg);
        }
    }
}
static void vary_(void) {
    u32 k = next_() % 2 ? (u32)(next_() % keeps) : keeps - 1 - (u32)(next_() % (keeps < 16 ? keeps : 16));
    len = kept[k].n;
    memcpy(tape, kept[k].c, len * sizeof *tape);
    change_();
}
// Every tape there is, if that ends soon: the last choice that can still grow grows, and what follows starts again.
static int all_(void (*law)(void), double most, bool *done) {
    len = fresh = endless = 0;
    for (double end = now_() + most; tried % 64 || now_() < end;) {
        int why = once_(law);
        if (why || endless || len > 24) return why;
        while (len && tape[len - 1].v == (tape[len - 1].kind == BITS_ ? (1u << tape[len - 1].arg) - 1 : tape[len - 1].kind == ANY ? tape[len - 1].arg - 1 : tape[len - 1].arg)) len--;
        if (!len) return *done = 1, 0;
        tape[len - 1].v++;
    }
    return 0;
}
// Has this very tape been tried? The values say it all, as they also decide what is drawn next.
static bool known_(void) {
    static u64 old[1 << 16];
    u64 h = ~(u64)len;
    for (u32 i = 0; i < len; i++) h = (h ^ tape[i].v) * 0x9e3779b97f4a7c15u, h ^= h >> 32;
    u64 *slot = &old[h & 65535];
    return *slot == h || (*slot = h, 0);
}
static double patience_ = 1;
static void smaller_(void (*law)(void), int why) {
    static Choice best[TAPE];
    u32 n = len;
    memcpy(best, tape, n * sizeof *tape);
    fresh = 0;
    double end = now_() + patience_;
    #define TRY(change) { len = n; memcpy(tape, best, n * sizeof *tape); change; \
        if (!known_() && once_(law) == why && (len < n || (len == n && memcmp(tape, best, n * sizeof *tape)))) { n = len, memcpy(best, tape, n * sizeof *tape), more = 1; } }
    #define CUT(i, size) (memmove(tape + (i), tape + (i) + (size), (n - (i) - (size)) * sizeof *tape), len = n - (size))
    #define LIKE(i, j) (best[i].kind == best[j].kind && best[i].arg == best[j].arg)
    for (bool more = 1; more && now_() < end;) {
        more = 0;
        for (u32 size = 1 << 16; size; size /= 2) for (u32 i = 0; i < n && now_() < end; i += size) {        // rare things that did not matter
            bool any = 0;
            for (u32 j = i; j < n && j < i + size; j++) any |= best[j].kind == ODD && best[j].v;
            if (any) TRY(for (u32 j = i; j < n && j < i + size; j++) if (tape[j].kind == ODD) tape[j].v = 0);
        }
        // Every turn of a loop starts with the same question, so from there to the next one like it is one turn. How many
        // turns there are was often asked right before the first.
        for (u32 i = n; i-- && now_() < end;) for (u32 j = i + 1, many = 0; best[i].kind != ODD && j < n && many < 4; j++) if (LIKE(i, j)) {
            u32 was = n, first = i;
            many++;
            TRY(CUT(i, j - i));
            if (n == was) {
                while (first && !(LIKE(first, i) && best[first - 1].kind != ODD && best[first - 1].v)) first--;
                if (first) TRY((tape[first - 1].v--, CUT(i, j - i)));
            }
            if (n < was) j = i;
        }
        for (u32 size = 256; size; size /= 2) for (u32 i = n / size; i-- && now_() < end;) if ((i + 1) * size <= n) TRY(CUT(i * size, size));
        for (u32 i = 0; i < n && now_() < end; i++) {
            if (best[i].v) TRY(tape[i].v = 0);
            for (u32 bits = 4; bits < 64; bits *= 2) if (best[i].v >> bits) TRY(tape[i].v &= (1ull << bits) - 1);
            for (u32 b = 64; b-- && now_() < end;) if (best[i].v >> b & 1) TRY(tape[i].v ^= 1ull << b);
            for (u64 cut = best[i].v / 2; cut && now_() < end; cut /= 2) if (best[i].v >= cut) TRY(tape[i].v -= cut);
            if (i < n && best[i].kind == LEN && best[i].v && i + best[i].v < n)         // a shorter array loses its first element
                TRY((tape[i].v--, CUT(i + 1, 1)));
        }
    }
    len = n, memcpy(tape, best, n * sizeof *tape);
}
static void tell_(void (*law)(void), int why) {
    smaller_(law, why);
    showing = 1, fresh = 0;
    once_(law);
    showing = 0;
#ifdef JUNK
    if (tape[0].v) printf("  only if memory that is unset holds something\n");
#endif
#ifdef LISTS
    if (poor_) printf("  there was no memory left at " PLACE "\n", PLACE_OF(poor_));
#endif
    for (u32 i = ends < 256 ? ends : 256, same = 1; i--; same++) {
        if (i && trail[i].n == trail[i - 1].n && trail[i].at == trail[i - 1].at) continue;
        printf("  in %s, called at " PLACE, names[trail[i].n], PLACE_OF(trail[i].at));
        printf(same > 1 ? ", again and again\n" : "\n"), same = 0;
    }
}
static void say_(int why) {
    printf("%s", why >> 24 != SLOW ? kinds[why >> 24] : deep_ ? "goes more than 16,384 calls deep" : "has not ended after 67 million steps");      // whether it ever would, nobody knows
    if (why & 0xffffff) printf(", " PLACE, PLACE_OF(why));
}
#ifdef PLANTED
// One small mistake after the other. The runs to try it on are those that got there while nothing was wrong.
static FILE *report_;
static void baseline_(u32 i, int why) {
    fprintf(report_, "BASELINE %u %u %u %s\n", i, why, deep_, getenv("LASER_DOUBT_TOKEN") ? getenv("LASER_DOUBT_TOKEN") : "-");
    fflush(report_);
    printf("! %s: ", laws[i].name), say_(why), printf("\n"), tell_(laws[i].run, why);
}
enum { ENOUGH = 24 };                                       // such runs for each mistake
static void doubt_(double limit, u32 n, char **which) {
    static u8 state[PLANTED + 1], gets[KEPT][PLANTED / 8 + 1];      // 0: no mutant replay, 1: survives, 2: noticed
    static bool unavailable[PLANTED + 1], unreplayed[PLANTED + 1];
    static u8 limited[PLANTED + 1];                         // choices, steps, call depth: incomplete, never a kill
    static u32 near[KEPT];
    static bool mine[PLANTED + 1];
    while (n) mine[atoi(which[--n])] = 1;
    for (u32 i = 0; i < sizeof laws / sizeof *laws; i++) {
        u32 many[PLANTED + 1] = {0};
        planted = keeps = 0, memset(seen, 0, sizeof seen);
        for (double end = now_() + limit; now_() < end && keeps < KEPT;) {
            fresh = 1, rare = 4u << next_() % 7, len = 0;
            if (rare > 128) rare = 0;
            if (keeps && next_() % 4) vary_();
            memset(touched, 0, sizeof touched);
            int why = once_(laws[i].run);
            if (why) { baseline_(i, why); return; }
            bool more = news_();
            for (u32 k = 1; k <= PLANTED; k++) more |= mine[k] && touched[k] && many[k] < ENOUGH;
            if (!more) continue;
            for (u32 k = 1; k <= PLANTED; k++) if (touched[k]) many[k]++, gets[keeps][k / 8] |= 1 << k % 8;
            keep_();
        }
        for (u32 k = 1; k <= PLANTED; k++) if (mine[k]) {
            u32 n = 0;
            for (u32 j = 0; j < keeps; j++) if (gets[j][k / 8] >> k % 8 & 1) near[n++] = j;
            if (state[k] == 2 || !n) continue;
            planted = k;
            u32 j = 0;
            for (double end = now_() + limit / 2; state[k] != 2 && (j < n || now_() < end); j++) {
                u32 from = near[j < n ? j : next_() % n];
                fresh = j >= n, rare = 4u << next_() % 6, len = kept[from].n;
                memcpy(tape, kept[from].c, len * sizeof *tape);
                if (j >= n) change_();
                // @ref LLP 0068.036.001#research-and-revised-design — a varied input may already break the original.
                planted = 0, memset(touched, 0, sizeof touched);
                int why = once_(laws[i].run);
                if (why) { baseline_(i, why); return; }
                if (!touched[k]) { unreplayed[k] |= j < n; planted = k; continue; }
                planted = k, fresh = 0, memset(touched, 0, sizeof touched);
                why = once_(laws[i].run);                // exactly the original's choices; extra choices are zero
#ifdef UNAVAILABLE_KIND
                if (why >> 24 == UNAVAILABLE_KIND) unavailable[k] = 1;
#endif
                if (why >> 24 == MANY) limited[k] |= 1;
                if (why >> 24 == SLOW) limited[k] |= deep_ ? 4 : 2;
                if (!touched[k]) { unreplayed[k] = 1; continue; }
                if (!state[k]) state[k] = 1;
#ifdef UNAVAILABLE_KIND
                if (why >> 24 == UNAVAILABLE_KIND) continue;
#endif
                if (why >> 24 == MANY || why >> 24 == SLOW) continue;
                if (why) state[k] = 2;
            }
        }
        memset(gets, 0, sizeof gets);
    }
    for (u32 k = 1; k <= PLANTED; k++) if (mine[k]) fprintf(report_, "%u %u %u %u %u\n", k, state[k], unavailable[k], unreplayed[k], limited[k]);
    if (getenv("LASER_DOUBT_TOKEN")) fprintf(report_, "DONE %s\n", getenv("LASER_DOUBT_TOKEN"));
    fflush(report_);
}
#endif
#ifdef SOUGHT
// Which of these checks can this function be made to fail? Each is told once, and whatever else stops a run says nothing here. See inputs.py.
static void seek_(u32 i, double limit) {
    static const struct { int why; u32 from; } sought[] = { SOUGHT };       // a function looks at what it needs, so for that it also says which call
    enum { ALL_ = sizeof sought / sizeof *sought };
    static bool found[ALL_];
    patience_ = 0.25;
    bool first_ = 1;                                        // the first run is given nothing but zeros and empty lists: nothing smaller can break anything, and C can always do that
    for (double end = now_() + limit; first_ || now_() < end; first_ = 0) {
        fresh = !first_, rare = 4u << next_() % 7, len = 0;
        if (rare > 128) rare = 0;
        memset(hits, 0, sizeof hits);
        if (keeps && next_() % 4) vary_();
        from_ = 0;
        int why = once_(laws[i].run);
        if (!why) { if (news_()) keep_(); continue; }
        u32 k = 0, call = ends ? trail[(ends - 1) & 255].at : 0;
        while (k < ALL_ && (found[k] || sought[k].why != why || (sought[k].from && sought[k].from != call))) k++;
        if (k == ALL_) continue;
        from_ = sought[k].from;
        double was = now_();
        u32 n = len;
        static Choice first[TAPE];
        memcpy(first, tape, n * sizeof *tape), fresh = 0;
        if (once_(laws[i].run) == why) {                // the same choices again, or it stands on something else
            found[k] = 1, len = n, memcpy(tape, first, n * sizeof *tape);
            printf("\2%d %u\n", why, from_), tell_(laws[i].run, why);
        }
        end += now_() - was;
    }
}
#endif
int main(int argc, char **argv) {
    double limit = argc > 1 ? atof(argv[1]) : 1;
    arc4random_buf(&salt_, sizeof salt_);
#ifdef PLANTED
    char *fd = getenv("LASER_DOUBT_REPORT_FD");
    report_ = fd ? fdopen(atoi(fd), "w") : stdout;
    if (!report_) return 2;
    rng ^= strtoull(argv[2], 0, 10) * 0x9e3779b97f4a7c15u;
    return doubt_(limit, argc - 3, argv + 3), 0;
#endif
    int bad = 0;
    for (u32 i = 0; i < sizeof laws / sizeof *laws; i++) {
        if (argc > 3 && strcmp(argv[3], laws[i].name)) continue;
        rng = 88172645463325252u ^ (argc > 2 ? strtoull(argv[2], 0, 10) * 0x9e3779b97f4a7c15u : 0);
        memset(seen, 0, sizeof seen), keeps = 0, tried = 0;
        bool done = 0;
#ifdef SOUGHT
        seek_(i, limit);
        continue;
#endif
        if (argc > 4) {                                 // the prover's choices, to be played here
            len = 0;
            for (int k = 4; k < argc && len < TAPE; k++) tape[len++] = (Choice){ strtoull(argv[k], 0, 10) };
            int broke = once_(laws[i].run);
            if (!broke) return printf("%s: the prover breaks it, and this run does not\n", laws[i].name), 4;
            printf("%s: ", laws[i].name), say_(broke), printf(", found by the prover\n");
            return tell_(laws[i].run, broke), 1;
        }
        double start = now_();
        int why = all_(laws[i].run, limit / 4, &done);
        if (laws[i].more) done = 0;                     // it stands on something that may answer otherwise the next time
        news_();
        while (!why && !done && now_() - start < limit) {
            fresh = 1, rare = 4u << next_() % 7, len = 0;
            if (rare > 128) rare = 0;
            memset(hits, 0, sizeof hits);
            if (keeps && next_() % 4) vary_();
            why = once_(laws[i].run);
            if (!why && news_()) keep_();
        }
        double took = now_() - start;
        printf("%s: ", laws[i].name);
        if (!why) { printf(done ? "always (all %llu cases, %.2f s)\n" : "not found in %llu runs, %.1f s\n", (unsigned long long)tried, took); continue; }
        bad = 1;
        u64 n = tried;
        say_(why), printf(" (%llu runs, %.3f s)\n", (unsigned long long)n, took);
        tell_(laws[i].run, why);
    }
    if (getenv("BLOCKS")) for (u32 i = 0; i < BLOCKS; i++) if (seen[i]) printf("\1%u", i);
    return bad;
}
#ifdef __clang__
#pragma clang diagnostic pop
#endif
