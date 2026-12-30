// One step with a word that other threads may change too: see share.py. While `ask` looks if a function can stop, another thread may have written anything in between.
#if defined SHIP || defined PROVE || defined JS_DOOR
#define SEEN_(t, x) (x)
#else
static bool others_;
#define SEEN_(t, x) ({ t seen_ = (t)(x); (t)(others_ ? (t)pick_word(sizeof(t) * 8) : seen_); })
#endif
// The place was looked at: it begins right for one step. In a record that has no gaps C wouldn't believe that, and would call a library instead.
#define AT_(t, p) ({ t *at_ = (t *)&(p); at_; })
#define LOAD_(t, p, how) SEEN_(t, __atomic_load_n(AT_(t, p), __ATOMIC_##how))
#define STORE_(t, p, x, how) __atomic_store_n(AT_(t, p), x, __ATOMIC_##how)
#define SWAP_(t, p, x, how) SEEN_(t, __atomic_exchange_n(AT_(t, p), x, __ATOMIC_##how))
#define ADD_(t, p, x, how) SEEN_(t, __atomic_fetch_add(AT_(t, p), x, __ATOMIC_##how))
#define SWAP_IF_(t, p, old, new, how, fails) SEEN_(t, ({ t was_ = (old); __atomic_compare_exchange_n(AT_(t, p), &was_, new, 0, __ATOMIC_##how, __ATOMIC_##fails); was_; }))
