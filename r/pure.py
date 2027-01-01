"""A function that changes nothing gives equal answers for equal arguments. So facts and laws can speak of what it gives, and nobody has to know how it works. LLP 0068.009.

For the prover its answer is a number that hangs on the arguments and on nothing else, bit by bit: 0.0 and -0.0 are two arguments, and an array is the number of its content,
where it begins and how long it is. An answer that isn't a number (NaN) is some NaN, because nobody promises which. That can't be said of numbers inside of an answer, so there
nothing is equal if anybody in the program looks at the bytes of numbers with a fraction.

It has to be so of all that it calls as well. What draws from `Luck`, asks for a `secret()` or anything `extern`, waits, looks at a word that other threads share, reads memory that is `unset`, goes on when there is no memory
left, or looks at the bytes of numbers with a fraction may give another answer the next time."""
import re

from generic import plainly
from names import all_or_none, nodes
from program import cid, listed, loan, real, vec, waits, word

CHANCE = re.compile(r"\b(SHORT\(|UNSET\(|unique_\(|secret_\w+\(|pick_\w+\(|draw_\w+\(|once_\w*\(|nondet_\w+\(|(LOAD|STORE|SWAP|SWAP_IF|ADD)_\()")
MOST = 24                                                   # so many words may the arguments have


class Pure:
    """A part of Model."""

    def pure(self, d):
        """Does this function give the same whenever it is given the same?"""
        if not hasattr(self, "pures"):
            self.pures = {}
        if d[2] not in self.pures:
            self.pures[d[2]] = False                        # while this is worked out
            self.pures[d[2]] = self.only_looks(d)
        return self.pures[d[2]]

    def only_looks(self, d):
        if d[0] not in ("fn", "pub") or d[4] is None or any(mode != "read" or self.lucky(t) for mode, _, t in self.params(d)):
            return False
        gives = self.function(d)["gives"]
        if gives is None or self.width(gives) is None and not (listed(gives) or isinstance(gives, tuple)) or any(self.width(t) is None for _, _, t in self.params(d)):
            return False
        given = gives[1] if isinstance(gives, tuple) and gives[0] == "or" else gives
        if given and not real(given) and self.with_reals(given) and self.bytes_seen():
            return False
        for n in self.under(d[2]) | {d[2]}:
            e = self.decls[n]
            made = self.plain.function(self.plain.decls[n])
            if made.get("wrong") or waits(e[5]) or CHANCE.search(made["text"]) or set(made["calls"]) & set(self.plain.externs):
                return False
            if self.sees_bytes(made, e):
                return False
        return True

    def sees_bytes(self, made, e):
        """Does this look at the bytes of a number with a fraction? Two that aren't numbers are equal arguments, and may have other bytes."""
        return made.get("bytes") or re.search(r"f(32|64)", made["text"] + made["head"]) and any(x[0] == "as" for x in nodes(e[5]))

    def bytes_seen(self):
        """Does anything in the program?"""
        if not hasattr(self, "looking"):
            all_ = {id(e): e for e in map(plainly, self.plain.decls.values()) if e[0] in ("fn", "pub", "law") and any(x[0] == "as" for x in nodes(e[5]))}.values()
            self.looking = any(e[0] == "law" or self.plain.decls[e[2]][0] == "anyfn" or self.sees_bytes(self.plain.function(e), e) for e in all_)
        return self.looking

    def lucky(self, t):
        if t == "Luck":
            return True
        if not isinstance(t, tuple) or self.flat(t):
            return False
        parts = [t[1]] if t[0] in ("array", "loan", "list", "or") else [x for _, x in self.fields(t)] if t[0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs] if t[0] == "enum" else []
        return any(map(self.lucky, parts))

    def width(self, t):
        """How many words say all of this? None if that are too many."""
        n = len(self.keys(t, "x") or [0] * (MOST + 1))
        return n if n <= MOST else None

    def keys(self, t, c):
        """C for each of these words, or None."""
        if word(t) or t == "bool" or isinstance(t, tuple) and self.flat(t):
            return [f"(u64)({c})"]
        if real(t):
            return [f"(u64)bits_{t}({c})"]
        if vec(t):
            return [k for i in range(t[2]) for k in self.keys(t[1], f"{c}[{i}]")]
        if loan(t):
            return [f"(u64){self.on('id', t[1])}({c}.v)", f"{c}.off", f"(u64){c}.len"]
        if listed(t):
            return [f"(u64){self.on('id', t[1])}({c}.v)", f"(u64){c}.len"]
        if self.vague(t):
            return [f"(u64){self.on('id', t[1])}({c}.v)"]
        if t[0] == "array":
            parts = [(t[1], f"{c}.a[{i}]") for i in range(min(t[2], MOST + 1))]
        elif t[0] == "struct":
            parts = [(x, f"{c}.{cid(n)}") for n, x in self.fields(t)]
        else:
            return None
        got = [self.keys(x, y) for x, y in parts]
        return None if None in got or len(got) > MOST else [k for ks in got for k in ks]

    def answer(self, d, gives, args):
        """C for what this function gives for these. `args` are their types and C texts."""
        keys = [k for t, c in args for k in self.keys(t, c)]
        name = f"same_{self.cname(d)}"
        if name not in self.helpers:
            with all_or_none(self.helpers):
                self.helpers[name] = ""
                ks, use = ", ".join(f"u64 k{i}" for i in range(len(keys))) or "u64 k0", ", ".join(f"k{i}" for i in range(len(keys))) or "k0"
                f, C, L = f"__CPROVER_uninterpreted_{name}", [], []
                self.one_answer(gives, "r", f, ks, use, C, L)
                self.helpers[name] = f"{' '.join(C)} static {self.c(gives)} {name}({ks}) {{ {self.c(gives)} r; {' '.join(L)} return r; }}"
                self.helpers[name] = self.helpers.pop(name)     # after those that it calls
        return f"{name}({', '.join(keys) or '0'})"

    def one_answer(self, t, c, f, ks, use, C, L):
        """The C that makes `c` what the arguments say, and what it declares."""
        w = t if word(t) else {"f32": "u32", "f64": "u64"}[t] if real(t) else "u64" if t == "bool" or self.flat(t) else "VER"
        if t[0] == "or":                                    # what went wrong, and if nothing did, what it gives
            C.append(f"u64 {f}_why({ks});")
            L.append(f"{c}.why = (u32){f}_why({use}); __CPROVER_assume({c}.why <= {len(self.cases(t[2]))});")
            return self.one_answer(t[1], c + ".x", f, ks, use, C, L) if t[1] else None
        C.append(f"{w} {f}({ks});")
        if real(t):
            L.append(f"{c} = of_bits_{w}({f}({use})); if ({c} != {c}) {{ {c} = any_{t}(); __CPROVER_assume({c} != {c}); }}")
        else:
            L.append(f"{c} = " + (f"{f}({use});" if word(t) else f"{f}({use}) & 1;" if t == "bool" else f"{f}({use}); __CPROVER_assume({c} < {len(self.cases(t))});" if self.flat(t) else f"{self.helper('see', t)}({f}({use}));"))
