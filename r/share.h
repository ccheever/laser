// One step with a word that other threads may change too: see share.py. While `ask` looks if a function can stop, another thread may have written anything in between.
#if defined SHIP || defined JS_DOOR
#define SEEN_(t, p, x) (x)
#define MOVED_(t, x, said) (x)
#else
#ifdef PROVE                                                // for the prover the distance between two things is any number. And if there are too many, it is all that is used in steps
#define ONE_THING_(a, b) __CPROVER_same_object(a, b)
#define pick_theirs pick_word
#define too_many_() (others_ = THEIRS + 1)
enum { THEIRS = 64 };
#else
#define ONE_THING_(a, b) 1
static u64 pick_theirs(u32 bits);
static void too_many_(void);                                // and a run can't tell
enum { THEIRS = 1024 };
#endif
static struct { const u8 *at; u64 n; } theirs_[THEIRS];     // what somebody else may change at any time: a block lent it to instructions, whoever calls from outside shares it, or a device changes it by itself
static u32 others_;                                         // how many of these there are
static inline bool changes_(const void *p, u64 n) { for (u32 i = others_; i--;) if (i >= THEIRS || ONE_THING_(p, theirs_[i].at) && n <= theirs_[i].n && (u64)((const u8 *)p - theirs_[i].at) <= theirs_[i].n - n) return 1; return 0; }
static inline void has_(const void *p, u64 n) { if (others_ >= THEIRS) too_many_(); else theirs_[others_].at = p, theirs_[others_++].n = n; }
static inline void back_(const void *p, u64 n) { for (u32 i = others_ <= THEIRS ? others_ : 0; i--;) if (theirs_[i].at == p && theirs_[i].n == n) { for (others_--; i < others_; i++) theirs_[i] = theirs_[i + 1]; return; } }
#define SEEN_(t, p, x) ({ t seen_ = (t)(x); if (others_ && changes_(&(p), sizeof(t))) { seen_ = (t)pick_theirs(sizeof(t) * 8); if (showing) printf("  somebody else changed this, and it gave %llu\n", (unsigned long long)seen_); } seen_; })
#define MOVED_(t, x, said) ({ (void)(x); t moved_ = (t)pick_theirs(sizeof(t) * 8); if (showing) printf("  %s gave %llu\n", said, (unsigned long long)moved_); moved_; })       // what a device changes by itself
#endif
// The place was looked at: it begins right for one step. In a record that has no gaps C wouldn't believe that, and would call a library instead.
#define AT_(t, p) ({ t *at_ = (t *)&(p); at_; })
#define LOAD_(t, p, how) SEEN_(t, p, __atomic_load_n(AT_(t, p), __ATOMIC_##how))
#define STORE_(t, p, x, how) __atomic_store_n(AT_(t, p), x, __ATOMIC_##how)
#define SWAP_(t, p, x, how) SEEN_(t, p, __atomic_exchange_n(AT_(t, p), x, __ATOMIC_##how))
#define ADD_(t, p, x, how) SEEN_(t, p, __atomic_fetch_add(AT_(t, p), x, __ATOMIC_##how))
#define SWAP_IF_(t, p, old, new, how, fails) SEEN_(t, p, ({ t was_ = (old); __atomic_compare_exchange_n(AT_(t, p), &was_, new, 0, __ATOMIC_##how, __ATOMIC_##fails); was_; }))
