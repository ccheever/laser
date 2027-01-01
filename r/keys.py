"""What a map, a sort and a pool ask of any type: hash(x, seed), rank(x), < between texts, and unique(). LLP 0068.008.

`hash` follows `==`: what is equal has the same hash for the same seed. So it takes no floats, where NaN is not equal to itself and 0 is equal to -0. Whoever doesn't know
the seed can't choose keys that collide, as far as anybody knows: it is the product of wyhash and its relatives, and there is no proof for those. Both factors of each product
hang on the seed. Until 2027 one of them was the key and a number that stands here, and whoever read it could make that one 0 for every seed.

`rank` follows `<`: if rank(a) < rank(b), then a < b. For numbers the opposite holds too. For a text it looks at the first 8 bytes, so equal ranks say nothing there,
and rank_is_all(x) is false. is_plain(x) says that there is no list in x. Both are known now, so the C compiler drops what is not so.

`unique` gives a number that nothing else in this process has, nor most likely in any other: so the id of a thing fits no other thing, also not in a copy."""
from program import cid, listed, loan, number, real, say, word

KEYED = {"hash": 2, "rank": 1, "rank_is_all": 1, "is_plain": 1, "unique": 0}
MIX = {                                                     # a large program is several C files, and each takes from here by name what it needs
    "mix_": "static inline u64 mix_(u64 a, u64 b) { unsigned __int128 m = (unsigned __int128)a * b; return (u64)m ^ (u64)(m >> 64); }",
    "eight_": "static inline u64 eight_(const u8 *p) { u64 x; memcpy(&x, p, 8); return x; }",
    "four_": "static inline u64 four_(const u8 *p) { u32 x; memcpy(&x, p, 4); return x; }",
    "hash_word_": "static inline u64 hash_word_(u64 x, u64 s) { return mix_(x ^ s, rotl_u64(s, 32) ^ 0x9e3779b97f4a7c15ull); }",
    "hash_bytes_": """static inline u64 hash_bytes_(const void *at, u64 n, u64 s) {
    const u64 k = 0xa0761d6478bd642full, l = 0xe7037ed1a0b428dbull;
    const u8 *p = at;
    // Two numbers that only who has the seed knows, and each part of the key stands beside one of them. Beside a number that everybody knows somebody could write the same, and 0 times the rest is 0.
    u64 a = 0, b = 0, left = n, t = s ^ mix_(s ^ l, k);
    s ^= mix_(s ^ k, l);
    if (n >= 4 && n <= 16) {
        u64 half = n >> 3 << 2;
        a = four_(p) << 32 | four_(p + half), b = four_(p + n - 4) << 32 | four_(p + n - 4 - half);
    } else if (n && n < 4)
        a = (u64)p[0] << 16 | (u64)p[n >> 1] << 8 | p[n - 1];
    else if (n) {
        if (left > 32) {
            u64 s2 = s ^ t;                                 // not s, or two halves that are alike would leave 0
            for (; left > 32; left -= 32, p += 32) s = mix_(eight_(p) ^ t, eight_(p + 8) ^ s), s2 = mix_(eight_(p + 16) ^ t, eight_(p + 24) ^ s2);
            s ^= s2;
        }
        if (left > 16) s = mix_(eight_(p) ^ t, eight_(p + 8) ^ s);
        a = eight_(p + left - 16), b = eight_(p + left - 8);
    }
    return mix_(k ^ n, mix_(a ^ t, b ^ s));
}"""}
# Parts of records end in `_` in C. These two don't, or `kept.py` takes a part `order` for the first and puts it elsewhere in the C.
ORDER = """static inline int order_of(const void *p, u32 n, const void *q, u32 m) { u32 k = n < m ? n : m; int c = k ? memcmp(p, q, LENGTH_(k)) : 0; return c ? c : (n > m) - (n < m); }"""
UNIQUE = """#if defined PROVE
static u64 unique_(void) { return nondet_u64(); }
#elif !defined SHIP
static u64 next_unique(void);
static u64 unique_(void) { return next_unique(); }
#else
static u64 unique_(void) {
    static u64 next;                                        // each of several C files has one of its own, and each begins somewhere else
    for (u64 none = 0; !__atomic_load_n(&next, __ATOMIC_RELAXED); none = 0) __atomic_compare_exchange_n(&next, &none, secret_u64(), 0, __ATOMIC_RELAXED, __ATOMIC_RELAXED);
    return __atomic_fetch_add(&next, 1, __ATOMIC_RELAXED);
}
#endif"""
FRONT = """static inline u64 front_of(const u8 *p, u32 n) { u64 x = 0; if (n >= 8) memcpy(&x, p, 8); else for (u32 i = 0; i < n; i++) x |= (u64)p[i] << 8 * i; return __builtin_bswap64(x); }"""


def text(t):
    return isinstance(t, tuple) and t[0] in ("loan", "list", "array") and t[1] == "u8"


def leaves(g, t, way="", at=0):
    """The words of something that is nothing but words: the way to each in C, how wide it is, and which byte it begins at."""
    if isinstance(t, str):
        return [(way, g.size(t), at)]
    if t[0] not in ("struct", "array"):
        return [(way, 0, at)]                               # a vector
    out = []
    for n, x in g.fields(t) if t[0] == "struct" else [(f"a[{i}]", t[1]) for i in range(t[2])]:
        out += leaves(g, x, f"{way}.{cid(n) if t[0] == 'struct' else n}", at)
        at += g.size(x)
    return out


def equal_words(g, t):
    """C that compares two small things by their words, or None if they aren't small. Clang makes words of a `memcmp` too, but after it has decided which loops get
    vectors, and it keeps in memory what could stay in registers. One or two words are compared as they are, more as the fewest words that they fill. LLP 0068.039.000."""
    size = g.size(t)
    if not size or size > 16:
        return None
    words = leaves(g, t)
    if len(words) <= 2 and all(w and at % w == 0 and size % w == 0 for _, w, at in words):
        return f"return {' & '.join(f'(a->{way[1:]} == b->{way[1:]})' for way, _, _ in words)};"
    parts, at = [], 0
    while at < size:
        parts.append((at, next(w for w in (8, 4, 2, 1) if at + w <= size)))
        at += parts[-1][1]
    read = lambda x: " ".join(f"u{8 * w} {x}{at}; memcpy(&{x}{at}, (const u8 *){x} + {at}, {w});" for at, w in parts)
    return f"{read('a')} {read('b')} return {' & '.join(f'(a{at} == b{at})' for at, _ in parts)};"


def mixing(g):
    for n, c in MIX.items():
        g.helpers.setdefault(n, c)


def hashing(g, t):
    """A C function that hashes one type, by its place."""
    name = f"hash_{g.c(t)}"
    if name in g.helpers:
        return name
    mixing(g)
    if isinstance(t, str) or g.flat(t):
        L = "return hash_word_((u64)*a, s);"
    elif loan(t) or listed(t):
        L = f"return hash_bytes_(a->p, a->len * (u64){g.size(t[1])}, s);" if g.size(t[1]) else f"s = hash_word_(a->len, s); for (u32 i = 0; i < a->len; i++) {{ JUMP; s = {hashing(g, t[1])}(&a->p[i], s); }} return s;"
    elif t[0] == "struct" and g.size(t) in (1, 2, 4, 8):    # as large as a word. An array isn't hashed like one, as it is equal to a piece
        L = f"u{8 * g.size(t)} x; memcpy(&x, a, {g.size(t)}); return hash_word_(x, s);"
    elif g.size(t):                                         # its words lie side by side
        L = f"return hash_bytes_(a, {g.size(t)}, s);"
    elif t[0] == "array":
        L = f"for (u32 i = 0; i < {t[2]}; i++) {{ JUMP; s = {hashing(g, t[1])}(&a->a[i], s); }} return s;"
    elif t[0] == "struct":
        L = " ".join(f"s = {hashing(g, x)}(&a->{cid(n)}, s);" for n, x in g.fields(t)) + " return s;"
    elif t[0] == "or":                                      # in the record of a function that waits
        L = "s = hash_word_(a->why, s); " + (f"if (!a->why) s = {hashing(g, t[1])}(&a->x, s); " if t[1] else "") + "return s;"
    else:
        L = "s = hash_word_(a->tag, s); " + " ".join(f"if (a->tag == {i}) s = {hashing(g, x)}(&a->u.{cid(k)}.{cid(n)}, s);" for i, (k, fs) in enumerate(g.cases(t)) for n, x in fs) + " return s;"
    g.helpers[name] = f"static inline u64 {name}(const {g.at(t)} *a, u64 s) {{ {L} }}"
    return name


class Keys:
    """A part of Body."""

    def keyed(self, name, args, at):
        g = self.g
        if name == "unique":
            from special import word_text                   # not above: `lanes` and `special` would each need the other one first
            for n, c in ("secret_u64", word_text(g, "secret", "u64")), ("unique_", UNIQUE):
                g.helpers.setdefault(n, c)
            return "u64", self.drawn()
        jobs = [lambda: self.expr(args[0])] + [lambda: ("u64", self.value(args[1], "u64"))] * (name == "hash")
        (t, x, _), *seed = self.together(jobs)
        if t is None or isinstance(t, tuple) and t[0] in ("or", "vec"):
            self.fail(at, f"{name} takes a value, not {say(t)}")
        g.lent(t, at)
        if name == "is_plain":
            return "bool", f"((void)({x}), {'0' if g.owns(t) or loan(t) else '1'})"      # what stands there may be an element that isn't there
        if name == "hash" and g.device(t) and not g.believes(self):
            self.fail(at, f"{say(t)} stands for a device, and what is in it is only what we believe")
        if name == "hash":
            if g.reals(t):
                self.fail(at, f"{say(t)} has a float in it, and those have no hash: NaN is not equal to itself, and 0 is equal to -0. Take bits(x), or a whole number")
            return "u64", self.hashed(t, x, seed[0][1])
        if not (number(t) or t == "bool" or g.flat(t) or text(t)):
            self.fail(at, f"a number or a text has a rank, and {say(t)} has none. Sort with sort_by(edit xs, key), or sort_with(edit xs, before)")
        if name == "rank_is_all":
            return "bool", f"((void)({x}), {'0' if text(t) else '1'})"
        return "u64", self.ranked(t, x)

    def drawn(self):
        return self.hold("u64", "unique_()")

    def hashed(self, t, x, seed):
        if isinstance(t, str) or self.g.flat(t):
            mixing(self.g)
            return self.hold("u64", f"hash_word_((u64){x}, {seed})")
        if t[0] == "array":                                 # as a piece of the same length, which is equal to it
            t, x = self.lend(t, x)
        return self.hold("u64", f"{hashing(self.g, t)}({self.address(t, x)}, {seed})")

    def ranked(self, t, x):
        if real(t):                                         # 0 and -0 are equal, and NaN comes last or first, by its sign
            b = self.hold("u64", f"bits_f64((f64){x} + 0.0)")
            return f"({b} ^ ((u64)((i64){b} >> 63) >> 1 | 1ull << 63))"
        if word(t) and t[0] == "i":
            return f"((u64)(i64){x} ^ 1ull << 63)"
        if text(t):
            t, x = self.lend(t, x)
            self.g.helpers.setdefault("front_of", FRONT)
            x = x if self.settled(x) else self.hold(t, x)
            return f"front_of((const u8 *){x}.p, {x}.len)"
        return f"((u64){x})"

    def texts_by(self, op, t, x, t2, y, at):
        """Texts, byte by byte. What is only the beginning of the other comes first."""
        self.g.helpers.setdefault("order_of", ORDER)
        (t, x), (t2, y) = self.lend(t, x), self.lend(t2, y)
        x, y = (c if self.settled(c) else self.hold(t, c) for c in (x, y))
        near = op[0] if op[1:] else op + "="
        k = self.plant(at, f"{op} is read as {near}")
        c = self.unrelated(None, f"order_of({x}.p, {x}.len, {y}.p, {y}.len)")
        return "bool", f"(M({k}) ? {c} {near} 0 : {c} {op} 0)" if k else f"({c} {op} 0)"


class KeysShown:
    """The same for a proof: a part of Proof. Nothing is known about any of these numbers."""

    def drawn(self):
        return self.hold("u64", "nondet_u64()")

    def hashed(self, t, x, seed):
        return self.drawn()

    def ranked(self, t, x):
        return super().ranked(t, x) if not text(t) and not real(t) else self.drawn()

    def texts_by(self, op, t, x, t2, y, at):
        return "bool", self.hold("bool", "nondet_bool()")
