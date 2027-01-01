"""What a processor has one instruction for. Each has a plain meaning, written out as a loop, which is what tests and proofs take. The finished code takes the
instruction, or that same loop where there is none. tests/special.py holds the two against each other."""
from program import BITS, lanes, listed, loan, say, vec, word
from names import TRIED, tries
from x86 import WORDS as X86

WORDS = {"ones": 1, "leading": 1, "trailing": 1, "reverse_bits": 1, "reverse_bytes": 1, "high": 2, "carryless": 2, "crc32": 2, "crc32c": 2, "js_i32": 1, "secret": 0}
BLOCKS = {"sha256_next": ("u32", 4, 4), "sha256_abcd": ("u32", 4, 3), "sha256_efgh": ("u32", 4, 3), "aes": ("u8", 16, 2), "aes_last": ("u8", 16, 2), "aes_back": ("u8", 16, 2),
          "aes_back_last": ("u8", 16, 2), "aes_back_key": ("u8", 16, 1)}
SPECIAL = {**WORDS, **{k: v[2] for k, v in BLOCKS.items()}, "soon": 2, " next_task": 2, "poison": 1, "unpoison": 1, "overread": 1, "tried": 0, "bits16": 1, "of_bits16": 1}
LANED = ("ones", "reverse_bits", "reverse_bytes")            # and lane by lane

ARM = "defined __ARM_FEATURE_{} && defined __aarch64__"
SBOX = {"sbox_": "static const u8 sbox_[256] = {99,124,119,123,242,107,111,197,48,1,103,43,254,215,171,118,202,130,201,125,250,89,71,240,173,212,162,175,156,164,114,192,183,253,147,38,54,63,247,204,52,165,229,241,113,216,49,21,4,199,35,195,24,150,5,154,7,18,128,226,235,39,178,117,9,131,44,26,27,110,90,160,82,59,214,179,41,227,47,132,83,209,0,237,32,252,177,91,106,203,190,57,74,76,88,207,208,239,170,251,67,77,51,133,69,249,2,127,80,60,159,168,81,163,64,143,146,157,56,245,188,182,218,33,16,255,243,210,205,12,19,236,95,151,68,23,196,167,126,61,100,93,25,115,96,129,79,220,34,42,144,136,70,238,184,20,222,94,11,219,224,50,58,10,73,6,36,92,194,211,172,98,145,149,228,121,231,200,55,109,141,213,78,169,108,86,244,234,101,122,174,8,186,120,37,46,28,166,180,198,232,221,116,31,75,189,139,138,112,62,181,102,72,3,246,14,97,53,87,185,134,193,29,158,225,248,152,17,105,217,142,148,155,30,135,233,206,85,40,223,140,161,137,13,191,230,66,104,65,153,45,15,176,84,187,22};",
        "unbox_": "static u8 unbox_(u8 x) { for (u32 i = 0; i < 256; i++) if (sbox_[i] == x) return (u8)i; return 0; }",
        "twice_": "static u8 twice_(u8 x) { return (u8)(x << 1 ^ (x >> 7) * 27); }",
        "times_": "static u8 times_(u8 x, u8 y) { u8 r = 0; for (u32 i = 0; i < 4; i++) { if (y >> i & 1) r ^= x; x = twice_(x); } return r; }"}
ROUND = "#define turn_(x, n) ((x) >> (n) | (x) << (32 - (n)))"


def only_a_hint(frame, g):
    """Are we in a statement that only has to do with time and memory, `soon(…)` or `xs.room(…)`? No law and no test of what comes out could notice a small mistake in there."""
    s = frame.stmts[frame.at] if frame.stmts and frame.at < len(frame.stmts) else [""]
    if s[0] != "do" or s[2][0] != "call":
        return False
    return s[2][2][0] == "name" and s[2][2][2] == "soon" and "soon" not in g.decls or s[2][2][0] == "dot" and s[2][2][3] == "room"


def two(name, gives, params, plain, fast, when=""):
    """The plain meaning, and what ships."""
    if not fast:
        return f"static inline {gives} {name}({params}) {{ {plain} }}"
    need, there = X86.get(name, ("", ""))
    other = f"#elif defined __x86_64__ && ({need})\nstatic inline {gives} {name}({params}) {{ {there.replace('PLAIN_', plain)} }}\n" if there else ""
    return (f"#if defined PROVE || defined PLAIN{f' || !({when})' if when else ''}{f' && !(defined __x86_64__ && ({need}))' if there else ''}\nstatic {gives} {name}({params}) {{ {plain} }}\n{other}"
            f"#else\nstatic inline {gives} {name}({params}) {{ {fast} }}\n#endif")


def word_text(g, what, t):
    """For one word."""
    n, name = BITS.get(t, 64), f"{what}_{t}"
    loop = lambda start, body: f"{start}; for (u32 i = 0; i < {n}; i++) {body} return r;"
    if what == "secret":
        return """#if defined PROVE
static u64 secret_u64(void) { return nondet_u64(); }
#elif !defined SHIP
static u64 pick_word(u32);
static u64 secret_u64(void) { return pick_word(64); }
#elif defined __wasm__
__attribute__((import_module("laser"), import_name("secret"))) u64 secret_u64(void);     // JavaScript has it from the system: see js_wasm.mjs
#else
#ifdef __linux__
#include <sys/random.h>
#endif
static u64 secret_u64(void) {
    u64 x;
#ifdef __linux__
    if (getentropy(&x, sizeof x)) abort();
#else
    arc4random_buf(&x, sizeof x);
#endif
    return x;
}
#endif"""
    if what == "next_task":                                 # one of the bits in `can`: any, for the prover, and for a run the one after the last, or as many further as it draws
        return """#ifdef PROVE
static u32 next_task_u32(u32 can, u32 last) { u32 r = nondet_u64(); __CPROVER_assume(r != 0 && (r & (r - 1)) == 0 && (r & can) == r); return r; }
#elif defined TASKS_NEXT                                    // for tests: the order that some threads had
static u32 TASKS_NEXT(u32);
#define next_task_u32(can, last) TASKS_NEXT(can)
#else
#ifdef SHIP
#define TURN_(n) 0
#else
static u32 pick_turn(u32);
#define TURN_(n) pick_turn(n)
#endif
static u32 next_task_u32(u32 can, u32 last) {
    u32 k = TURN_((u32)__builtin_popcount(can));
    for (;; k--) { u32 later = can & ~(last * 2 - 1); last = later && last ? later & -later : can & -can; if (!k) return last; }
}
#endif"""
    if what == "ones":
        return two(name, "u32", f"{t} x", loop("u32 r = 0", "r += (u32)(x >> i & 1);"), "return (u32)__builtin_popcountll(x);")
    if what == "leading":
        return two(name, "u32", f"{t} x", f"u32 r = 0; while (r < {n} && !(x >> ({n - 1} - r) & 1)) r++; return r;", f"return x ? (u32)__builtin_clzll(x) - {64 - n} : {n};")
    if what == "trailing":
        return two(name, "u32", f"{t} x", f"u32 r = 0; while (r < {n} && !(x >> r & 1)) r++; return r;", f"return x ? (u32)__builtin_ctzll(x) : {n};")
    if what == "reverse_bits":
        return two(name, t, f"{t} x", loop(f"{t} r = 0", f"r = ({t})(r << 1 | (x >> i & 1));"), f"return __builtin_bitreverse{n}(x);")
    if what == "reverse_bytes":
        return two(name, t, f"{t} x", f"{t} r = 0; for (u32 i = 0; i < {n}; i += 8) r |= ({t})(({t})(x >> i & 255) << ({n - 8} - i)); return r;", f"return __builtin_bswap{n}(x);" if n > 8 else "return x;")
    if what == "high":
        if n < 64:
            return two(name, t, f"{t} x, {t} y", f"return ({t})((u64)x * y >> {n});", "")
        plain = "u64 a = (u32)x, b = x >> 32, c = (u32)y, d = y >> 32, m = (a * c >> 32) + b * c, k = (u32)m + a * d; return b * d + (m >> 32) + (k >> 32);"
        return two(name, t, f"{t} x, {t} y", plain, "return (u64)((unsigned __int128)whole_(x) * whole_(y) >> 64);")
    if what in ("crc32", "crc32c"):
        letter = {8: "b", 16: "h", 32: "w", 64: "d"}[n]
        poly = "0xedb88320u" if what == "crc32" else "0x82f63b78u"
        plain = f"for (u32 i = 0; i < {n}; i++) {{ bool odd = (r ^ (u32)(x >> i)) & 1; r = r >> 1 ^ (odd ? {poly} : 0); }} return r;"
        return two(name, "u32", f"u32 r, {t} x", plain, f"return __builtin_arm_{what}{letter}(r, x);", ARM.format("CRC32"))
    if what == "carryless":
        r = g.c(("vec", "u64", 2))
        plain = f"{r} r = {{0, 0}}; for (u32 i = 0; i < 64; i++) if (y >> i & 1) {{ r[0] ^= x << i; r[1] ^= i ? x >> (64 - i) : 0; }} return r;"
        return two(name, r, "u64 x, u64 y", plain, f"return ({r})__builtin_neon_vmull_p64(x, y);", ARM.format("AES"))
    # js_i32: the whole part of it, of which the lowest 32 bits stay
    plain = ("u64 b = bits_f64(x), whole = (b & 0xfffffffffffffull) | 1ull << 52; int up = (int)(b >> 52 & 2047) - 1075; "
             "u32 r = up <= -53 || up >= 32 ? 0 : (u32)(up < 0 ? whole >> -up : whole << up); return (i32)(b >> 63 ? 0u - r : r);")
    return two(name, "i32", "f64 x", plain, "return __builtin_arm_jcvt(x);", ARM.format("JCVT"))


def block_text(g, what):
    """For a vector of 16 bytes."""
    w, n, count = BLOCKS[what]
    c = g.c(("vec", w, n))
    params = ", ".join(f"{c} {x}" for x in "abcd"[:count])
    if what == "sha256_next":                               # a, b, c, d are 16 words of the message, and this gives the next four
        plain = (f"u32 w[20]; for (u32 i = 0; i < 4; i++) w[i] = a[i], w[i + 4] = b[i], w[i + 8] = c[i], w[i + 12] = d[i]; "
                 "for (u32 i = 16; i < 20; i++) { u32 x = w[i - 15], y = w[i - 2]; w[i] = w[i - 16] + (turn_(x, 7) ^ turn_(x, 18) ^ x >> 3) + w[i - 7] + (turn_(y, 17) ^ turn_(y, 19) ^ y >> 10); } "
                 f"{c} r; for (u32 i = 0; i < 4; i++) r[i] = w[i + 16]; return r;")
        return two(f"{what}_", c, params, plain, '__asm__("sha256su0 %0.4s, %1.4s\\n\\tsha256su1 %0.4s, %2.4s, %3.4s" : "+&w"(a) : "w"(b), "w"(c), "w"(d)); return a;', ARM.format("SHA2"))
    if what[:6] == "sha256":                                # four rounds: (a b c d), (e f g h), and four words with their constants added
        first = what[-4:] == "abcd"
        plain = (f"{c} p = {'a' if first else 'b'}, q = {'b' if first else 'a'}; u32 s[8]; for (u32 i = 0; i < 4; i++) s[i] = p[i], s[i + 4] = q[i]; "
                 "for (u32 i = 0; i < 4; i++) { u32 e = s[4], x = s[7] + (turn_(e, 6) ^ turn_(e, 11) ^ turn_(e, 25)) + (e & s[5] ^ ~e & s[6]) + c[i], v = s[0], "
                 "y = (turn_(v, 2) ^ turn_(v, 13) ^ turn_(v, 22)) + (v & s[1] ^ v & s[2] ^ s[1] & s[2]); for (u32 k = 7; k; k--) s[k] = s[k - 1]; s[4] += x; s[0] = x + y; } "
                 f"{c} r; for (u32 i = 0; i < 4; i++) r[i] = s[i{'' if first else ' + 4'}]; return r;")
        return two(f"{what}_", c, params, plain, f'__asm__("sha256h{"" if first else "2"} %q0, %q1, %2.4s" : "+w"(a) : "w"(b), "w"(c)); return a;', ARM.format("SHA2"))
    back, last, key = "back" in what, "last" in what, what == "aes_back_key"
    mixed = "for (u32 i = 0; i < 16; i++) { u32 k = i & 12; r[i] = times_(s[i], %d) ^ times_(s[k | (i + 1) & 3], %d) ^ times_(s[k | (i + 2) & 3], %d) ^ times_(s[k | (i + 3) & 3], %d); }"
    mixed = mixed % ((14, 11, 13, 9) if back else (2, 3, 1, 1))
    if key:
        return two(f"{what}_", c, params, f"{c} s = a, r; {mixed} return r;", '__asm__("aesimc %0.16b, %0.16b" : "+w"(a)); return a;', ARM.format("AES"))
    moved = f"{'unbox_' if back else 'sbox_'}{'(%s)' if back else '[%s]'}" % f"a[(i {'+ 16 - 4' if back else '+ 4'} * (i & 3)) & 15]"
    plain = f"{c} s, r; for (u32 i = 0; i < 16; i++) s[i] = {moved}; {'r = s;' if last else mixed} return r ^ b;"
    fast = f'{c} z = {{0}}; __asm__("aes{"d" if back else "e"} %0.16b, %1.16b{"" if last else chr(92) + "n" + chr(92) + "taes" + ("imc" if back else "mc") + " %0.16b, %0.16b"}" : "+w"(a) : "w"(z)); return a ^ b;'
    return two(f"{what}_", c, params, plain, fast, ARM.format("AES"))


class Special:
    """A part of Body: calls of these."""

    def soon(self, xs, i):
        self.put(f"SOON({xs}.p, {i});")

    def overread(self, x, want, at):
        """What stands there, also if it is poisoned: for who reads a few bytes more than there are and doesn't use them. Only `build --tried` makes a difference."""
        piece = x[2] if x[0] == "as" else x[3][0] if x[0] == "call" and x[2][0] == "name" and lanes(x[2][2]) and len(x[3]) == 1 else ("",)
        if piece[0] != "cut":
            self.fail(at, "overread takes one piece of memory as a value, as in `overread(m.bytes[at..+8] as u64)` or `overread(u8x16(m.bytes[at..+16]))`")
        t = self.what_type(x, want)
        if loan(t) or self.g.owns(t):
            self.fail(at, f"overread gives what stands there, and {say(t)} only says where something is")
        if TRIED[0]:                                        # the bytes are copied past the guard, and with the copy all is as always, also what is asked
            self.stacked("", t, at)
            (lent, c), v = self.expr(piece), self.fresh()
            c = self.hold(lent, c)
            self.put(f"u8 {v}[sizeof({self.g.c(t)})]; overread_({v}, {c}.p, {c}.len * (u64)sizeof *{c}.p < sizeof {v} ? {c}.len * (u64)sizeof *{c}.p : sizeof {v});")
            c = self.hold(lent, self.placed(f"(({self.g.c(lent)}){{({self.g.at(lent[1])} *){v}, {c}.len}})", ()))
            self.bind(f" {c}", lent, c, "read", kind="line")
            there = "name", at, f" {c}"
            x = (*x[:2], there, *x[3:]) if x[0] == "as" else (*x[:3], [there])
        return self.expr(x, want)

    def round_trip(self, op, t, x, y, at):
        """`build --tried` writes down which sums went round, and how often. The program goes on as always."""
        how = {"+%": "add", "-%": "sub", "*%": "mul"}.get(op)
        return f"ROUND({t}, {how}, {x}, {y}, {self.code(4, at)}, 0)" if TRIED[0] and how and at is not None else ""

    def went(self, stmts, empty_at=None):
        """Each arm is counted: by `run`, `ask` and `check` with a number of its own, and by `build --tried` with its line, and its number there if several begin in one."""
        if not self.g.apart:                                # there it counts nothing, and its number changes with every other function
            self.put(f"HIT({self.g.block(stmts, self.now)});")
        if TRIED[0]:
            # @ref LLP 0068.036.002#coverage-of-empty-arms — pass leaves no statement to carry the pattern's line.
            line = stmts[0][1] if stmts else self.now if empty_at is None else empty_at
            if id(stmts) not in self.arms:
                self.arms[id(stmts)] = line, min(sum(at == line for at, _ in self.arms.values()), 255)
            self.put(f"WENT({self.code(self.arms[id(stmts)][1], line)});")

    def compared(self, e, x):
        """`c -% '0' < 10` asks for two ends at once, and is meant to go round. `j -% i >= 31` of two that move was a mistake in a real loop, so it counts like any other."""
        return f"{x[:-3]} 1)" if TRIED[0] and x.startswith("ROUND(") and x.endswith(", 0)") and e[0] == "bin" and self.const(e[4]) is not None else x

    def closing(self, name, x, at):
        """Nobody may read or write here from now on, or everybody again. Only `build --tried` knows about it. In all else it is nothing, so it may only look."""
        def job():
            edits = len(self.edits)
            t, xs = self.expr(x)
            if len(self.edits) > edits:
                self.fail(at, f"what stands in `{name}` may only look, because it is there only in a build with --tried")
            if not loan(t) and not listed(t) and not (isinstance(t, tuple) and t[0] == "array"):
                self.fail(at, f"{name} takes a piece of memory, as in `{name}(m.bytes[at..+n])`, not {say(t)}")
            t, xs = self.lend(t, xs)
            return t, xs if self.settled(xs) else self.hold(t, xs)
        from once import ordered
        if tries([x]) or (out := ordered(self.g, [x])):
            self.fail(at, f"what stands in `{name}` may only look, because it is there only in a build with --tried" + ("" if tries([x]) else f", and this asks for {out[1]}"))
        if not TRIED[0]:
            self.dry(job)
            return None, ""
        t, xs = job()
        who = f', "{self.g.where(at)}"' if name == "poison" else ""
        self.put(f"{name}_({xs}.p, (u64){xs}.len * sizeof *{xs}.p{who});")
        return None, ""

    def special(self, name, args, at, want=None):
        g = self.g
        if name in ("bits16", "of_bits16"):
            from halves import call
            return call(self, name, args, at)
        if name == " next_task":                            # only tasks.py says this, so it has a name that nobody can write
            can, last = [c for _, c, _ in self.together([lambda x=x: ("u32", self.value(x, "u32")) for x in args])]
            g.helpers["next_task_u32"] = word_text(g, "next_task", "u32")
            return "u32", self.hold("u32", f"next_task_u32({can}, {last})")
        if name == "soon":                                  # a word to the memory: whatever the number is, nothing is read and nothing can go wrong
            (t, xs, _), (_, i, _) = self.together([lambda: self.expr(args[0]), lambda: ("u32", self.value(args[1], "u32"))])
            if not loan(t) and not listed(t) and not (isinstance(t, tuple) and t[0] == "array"):
                self.fail(at, f"soon takes a list or a piece, and the number of an element, not {say(t)}")
            t, xs = self.lend(t, xs)
            xs = xs if self.settled(xs) else self.hold(t, xs)
            self.soon(xs, i)
            return None, ""
        if name == "tried":                                 # so that a store can leave room behind each piece in such a build, and nowhere else
            return "bool", str(int(TRIED[0]))
        if name == "overread":
            return self.overread(args[0], want, at)
        if name in ("poison", "unpoison"):
            return self.closing(name, args[0], at)
        if name in BLOCKS:
            w, n, _ = BLOCKS[name]
            t = "vec", w, n
            cs = [c for _, c, _ in self.together([lambda x=x: (t, self.value(x, t)) for x in args])]
            if f"{name}_" not in g.helpers:
                if w == "u8":                               # each by its own name, as only what is named somewhere is written
                    g.helpers.update({n: g.helpers.get(n, c) for n, c in SBOX.items()})
                if w == "u32" and "turn_" not in g.helpers:
                    g.helpers["turn_"] = ROUND
                g.helpers[f"{name}_"] = block_text(g, name)
            return t, f"{name}_({', '.join(cs)})"
        if name in ("crc32", "crc32c"):
            (_, r, _), (t, x, _) = self.together([lambda: ("u32", self.value(args[0], "u32")), lambda: self.expr(args[1])])
            cs = [r, x]
        elif name == "secret":                              # a number that nobody can guess
            t, cs = "u64", []
        elif name == "js_i32":
            t, cs = "f64", [self.value(args[0], "f64")]
        elif name == "carryless":
            t, cs = "u64", [c for _, c, _ in self.together([lambda x=x: ("u64", self.value(x, "u64")) for x in args])]
        elif len(args) == 2:
            (t, x), (t2, y) = self.pair(*args)
            t, x, y = self.alike(t, x, t2, y, at)
            cs = [x, y]
        else:
            t, x = self.expr(args[0])
            cs = [x]
        if vec(t) and name in LANED:
            return self.lanewise(name, t, args, None, at)
        if name != "js_i32" and not (word(t) and t[0] == "u"):
            self.fail(at, f"{name} takes a word without a sign, not {say(t)}")
        what = f"{name}_{t}"
        if what not in g.helpers:
            g.helpers[what] = word_text(g, name, t)
        if name == "secret":
            return "u64", self.hold("u64", "secret_u64()")
        return {"ones": "u32", "leading": "u32", "trailing": "u32", "crc32": "u32", "crc32c": "u32", "js_i32": "i32", "carryless": ("vec", "u64", 2)}.get(name, t), f"{what}({', '.join(cs)})"
