"""Why a program stops, what a name stands for, the ways to places, and what can be said about a block without looking further."""
import os
import re
from contextlib import contextmanager
from functools import lru_cache
from pathlib import Path

from syntax import Wrong, nodes

WAITS = 64 << 10                                            # so much more stack may a thread need that helps others while it waits: NEAR in once.h
AT_ONCE = [os.cpu_count() or 8]                             # how many laws or questions at the same time
ANEW = [False]                                              # --whole: does a build leave alone what is known from before?
NOTES = [False]                                             # does what ships say what `note` says? Only with --notes, for somebody who looks for a mistake
TRIED = [False]                                             # --tried: does `poison` do anything? In what ships it is nothing
CORES = [False]                                             # may what ships use several cores for `at once`? Only if a build asks for it, because each attack so far found a mistake in there
TWO_WORDS, COMMENT = re.compile(r"\bat\s+once\b|^\s*tasks:\s*(?:$|//|(?!fn\b)\w+\()", re.M), re.compile(r"^[^\"\n]*?//(.*)$", re.M)


def add_file(g, name, text):
    """A place in the program is one number of 24 bits, and 16 of them count lines. So a longer file has several numbers in a row, and its lines count on through all of them. Gives the first."""
    first, many = len(g.files), 1 + (text.count("\n") + 1 >> 16)
    g.files += [name] * many
    g.texts += [text] * many
    g.first += [first] * many
    return first


def in_c(name):
    """The name of a file as it stands in a text of C, without the quotes. A $ belongs to the marks of units.py."""
    return re.sub(r'["\\$?\x00-\x1f\x7f]', lambda m: f"\\{ord(m[0]):03o}", name)


def line_in(g, at):
    return at - (g.first[at >> 16] << 16)


def by_cores(texts):
    """Does a program say `at once` or `tasks:`? What it says in a comment doesn't count."""
    return any(("once" in x or "tasks:" in x) and TWO_WORDS.search(COMMENT.sub(lambda m: m[0][:m.start(1) - m.start()], x)) for x in texts)


WROTE = [re.compile(rb"(?m)^(?:\xef\xbb\xbf)?" + x) for x in (rb"// [^`\n]*`laser\.py build(?: --\w+)?` wrote this[.:]", rb"#ifdef __clang__ +// what a program has written needs no advice on style\b")]   # headers and the rest, and C


def written_here(p):
    """Did `build` write this file? Whatever it says then isn't the program's own."""
    with open(p, "rb") as f:
        return bool(WROTE[p.suffix == ".c"].search(f.read()))       # also behind a licence that somebody has put in front


def its_c(p):
    """The file in C beside a program that has its `extern` functions, if there is one. What `build` has put there under this name is none."""
    c = p.with_suffix(".c")
    return c if c.is_file() and not written_here(c) else None


# Why a program stops. The number goes along with the place, so that whoever reads it knows which check it was.
KINDS = ["", "the assert is false", "there is no such element", "there is no such piece", "the result does not fit", "the number does not fit",
         "two names for one place, and one may change it", "the function ends without a value", "these bytes cannot be seen like that",
         "the lengths differ", "does not end", "it was over", "C handed over something wrong", "a `try` failed", "it draws more than there is room for",
         "this is called without what it needs", "this is not what it gives", "this is not kept", "there is no memory left", "some memory is left over, which is a mistake in the tool",
         "an element would not be as its record says", "this is not so when it fails",
         *(f"C handed over something wrong: {x}" for x in ("a null", "two things that overlap, and one may change", "a number that is no case of the sum", "a piece with more than 2147483647 elements or 4000000000 bytes")),
         "what C or Rust is lent begins at no multiple of its size, and may not be read there"]
ASSERT, INDEX, CUT, SUM, FIT, TWO, VALUE, VIEW, COPY, LONG, OVER, HOST, TRY, MANY, NEEDS, GIVES, KEEP, MEMORY, LEFT, EACH, FAILS, NULL, OVERLAP, NO_CASE, TOO_LONG, UNEVEN = range(1, len(KINDS))
# A door also says which of the things it was handed: 64 + i is a null for the i-th, and from 72 on it is two that overlap, 1 and 0, 2 and 0, 2 and 1, and so on. See DOORS in rt.h.
EIGHT, BOTH = 64, 72


def why(kind):
    """What the number of a kind means."""
    return KINDS[NULL if EIGHT <= kind < BOTH else OVERLAP if BOTH <= kind < BOTH + 28 else kind]


FACTS = {"needs": NEEDS, "gives": GIVES, "keep": KEEP, "fails": FAILS}
PLACES = ("name", "dot", "at", "cut", "as")


class Quiet(Wrong):
    """Something that follows from an error that has been told already."""


class Name:
    """What a name stands for: its type, its C text, how it may be used, and the variable and the way to the place itself.
    `more` has the other places that it may be, if a run chooses between pieces."""

    direct = False                                          # a piece whose elements have the numbers of what it is cut from
    span, fields, apart = None, None, False                 # which elements of the array around it this is: see content.py
    lane = False                                            # one lane of a vector, which lies nowhere
    made_of = None                                          # the place in the text that it is a name for: see `begins_at` in share.py
    into, put = (), None                                    # the records with facts that the way goes through: see each.py
    whole = None                                            # two C pointers to one place. C knows nothing of the first, which whoever moves all of it has to take: see `as_a_whole`
    moves, until = "", False                                # what a part of a device is called if it changes by itself, and a place that is only shared until a block ends: see raw.py and within.py

    def __init__(self, t, c, mode, root=None, way=(), kind="local", more=()):
        self.t, self.c, self.mode, self.root, self.way, self.kind, self.more = t, c, mode, root or c, way, kind, tuple(more)

    def step(self, t, c, k):
        """A place in this one."""
        q = Name(t, self.known(c) if isinstance(t, str) else c, self.mode, self.root, (*self.way, k), more=[(r, (*w, k)) for r, w in self.more])
        q.into, q.whole, q.until = self.into, self.whole, self.until
        q.moves = self.moves and self.moves + (f".{k}" if isinstance(k, str) else "")
        return q

    def known(self, c):
        """The same place, and C knows where it is. That is right for a single word, which is never moved onto a part of itself."""
        return c.replace(f"(*{self.whole[0]})", f"(*{self.whole[1]})", 1) if self.whole else c

    def places(self):
        return [(self.root, self.way), *self.more]


@contextmanager
def all_or_none(notes):
    """Some things are noted before they are done, for what leads back to them. If they are refused, none of these notes stays, so whoever asks next is told as well."""
    had = len(notes)
    try:
        yield
    except BaseException:
        for n in [*notes][had:]:
            del notes[n]
        raise


@contextmanager
def only_looks(whom, stays=()):
    """Somebody only wants to see what something would give. So nothing of what happens here stays in any of them, but for what has these names."""
    was = [(x, {k: (v, v.copy() if isinstance(v, (dict, list, set)) else v) for k, v in vars(x).items() if k not in stays}) for x in whom]
    try:
        yield
    finally:
        for x, had in was:
            for k in [k for k in vars(x) if k not in had and k not in stays]:
                delattr(x, k)
            for k, (v, old) in had.items():
                setattr(x, k, v)
                if old is not v:                            # somebody further out may hold this very list
                    v.clear()
                    (v.extend if isinstance(v, list) else v.update)(old)


class Frame:
    """A block and how far we are in it, or a loop and where its `break` and `continue` go."""

    def __init__(self, stmts=None, loop=None, at=0, names=None, labels=None):
        self.stmts, self.loop, self.at, self.names, self.labels = stmts, loop, at, dict(names or {}), labels
        self.own = []                                       # what ends with this block: C variables that have lists, and their types
        self.turns = False                                  # is it done again and again, although it is no loop of the program?
        self.past = 0                                       # `at once` has done all before this one
        self.outs, self.again = [], []                      # which names are over at each `break` and `continue`
        self.undo, self.kept, self.opens = [], [], None     # calls that undo what a `with` began with, what instructions keep until then, and where the C of that begins: see within.py
        self.torn = None                                    # the record that need not be whole in here: see change.py
        self.top = 0, []                                    # where the C of one turn begins, and what comes first in all but the first
        self.last = None                                    # the loop at the end of this one, whose turns end in a `match`: see `leaves_two`

    def copy(self):
        return Frame(self.stmts, self.loop, self.at, self.names, self.labels)


def meet(a, b):
    """May two ways from one variable lead to the same place? `None` stands for a number that only a run can know. A tuple
    is a piece or a view, so what follows it counts from somewhere else."""
    sure = True
    for x, y in zip(a, b):
        if isinstance(x, tuple) and isinstance(y, tuple) and x[0] == y[0] == "in":      # two elements of a list
            x, y = x[1], y[1]
        if x != y and (isinstance(x, tuple) or isinstance(y, tuple)):
            return "perhaps"
        if x is None or y is None:
            sure = False
        elif x != y:
            return "no"
    return "yes" if sure else "perhaps"


def leaves(stmts):
    """Does this block never go on to what follows it?"""
    if not stmts:
        return False
    s = stmts[-1]
    if s[0] == "if":
        return leaves(s[3]) and leaves(s[4])
    if s[0] == "match":
        return all(leaves(b) for _, b in s[3])
    if s[0] == "while":
        return s[2][:1] == ("bool",) and s[2][2] and not breaks(s[3])
    if s[0] in ("change", "with"):
        return leaves(s[-1])
    return s[0] in ("return", "break", "continue") or s[0] == "assert" and s[2][:1] == ("bool",) and not s[2][2]


def breaks(stmts):
    """Does this end the loop that it stands in?"""
    return any(s[0] == "break" or s[0] in ("change", "with") and breaks(s[-1]) or s[0] == "if" and (breaks(s[3]) or breaks(s[4])) or s[0] == "match" and any(breaks(b) for _, b in s[3])
               or s[0] in ("let", "var", "open", "check") and breaks(s[-1] or []) for s in stmts)


@lru_cache(None)
def own_in_c():
    """What our own C calls its functions, types, variables and macros. `extern` after `static` is no mistake in C: then it is ours that is called, and nobody hears of it."""
    stands = {"t": r"[uif]\d+", "w": r"[uif]\d+", "from": r"[uif]\d+", "op": r"[a-z]+", "n": r"\d*"}        # what our macros put there
    names = {"names", "spots", "words", "reals", "kinds", "files", "main", "BLOCKS", "REALS", "WORDS", "SLOW", "MANY", "LEFT"}      # what laws.py writes beside
    names |= set(re.findall(r"(\w+)\[\] = ", Path(__file__).with_name("laws.py").read_text()))
    for h in sorted(Path(__file__).parent.glob("*.h")):
        text = re.sub(r"//.*", "", h.read_text())
        names |= {n for n in re.findall(r"\bstatic\b(?:__attribute__\(\(.*?\)\)|[^;{}()=])*?([\w#]+)\(", text)}
        if "wasm" in h.name:                                # these have what C has elsewhere, like `fmod`
            continue
        text = re.sub(r"\\\n", " ", text)
        names |= {n for line in re.findall(r"^\s*#\s*(?:define|undef|if|ifdef|ifndef|elif)\b(.*)", text, re.M) for n in re.findall(r"\b[A-Z]\w*", line)} | set(re.findall(r"^\s*#\s*define\s+(\w+)", text, re.M))
        text = re.sub(r"^\s*#.*$", "", text, flags=re.M)
        names |= {x for m in re.findall(r"\benum\b[^{;]*\{([^}]*)\}", text) for x in re.findall(r"\w+(?=\s*(?:=|,|$))", m)}
        while re.search(r"\{[^{}]*\}", text):               # nothing that stands in a function or a record can be meant by others
            text = re.sub(r"\{[^{}]*\}", ";", text)
        while re.search(r"\([^()]*\)", text):
            text = re.sub(r"\([^()]*\)", "@", text)
        names |= set(re.findall(r"\b[A-Za-z_]\w*(?=\s*(?:@|\[[^\]]*\]|\s)*[;=,])", text))
    return re.compile("|".join(["(?:f|old|run|door)_.*", "_[A-Z_].*", r"[uif]\d+_", *("".join(stands.get(x, x) for x in n.split("##")) if "##" in n else n for n in sorted(names))]))


@lru_cache(None)
def ends_like_a_part():
    """Macros of our C that end with a `_`, as the parts of records do there, and that don't need a `(`. They are here without it."""
    return {"LEVEL", *(n for h in Path(__file__).parent.glob("*.h") for n in re.findall(r"^[ \t]*#[ \t]*define[ \t]+(\w+?)_(?![\w(])", h.read_text(), re.M))}


@lru_cache(None)
def c_names():
    """Names that the headers of a Mac have already. `tests/names.py --headers` looks whether some are missing."""
    return frozenset(Path(__file__).with_name("c_names.txt").read_text().split("\n", 1)[1].split())


# What the compiler calls the types, functions, tables and loops that it makes for a program, and its helpers
MADE = re.compile(r"(?:own|end|spots|loop|asm|rest|more\d*|next_task)_.*|[A-Z]\d*_.*|\w+_(?:[TSG]|[AOV]\d+)_\w+|[a-z]\w*_(?:[uif]\d+|bool)|\w+_|order_of|front_of|of_bits\w+|TASKS_NEXT")


def plain(n):
    """Whether a `pub` function can have its own name in our C. Another one with the linker's name beside it does the same, but on a Mac LTO takes the two for different
    functions: a call from somebody else's C stays a call, and as one module nothing links."""
    from bind import CPP
    return not (n in c_names() or n in CPP or own_in_c().fullmatch(n))


def facts(stmts, kind):
    """The lines of this kind that a block starts with. They say what is true, for a proof to go on from."""
    out = []
    for s in stmts or []:
        if s[0] not in FACTS and s[0] != "undone":
            break
        out.append(s)
    return [s for s in out if s[0] == kind]


def ends_with(d):
    """What holds when a function has done its work, and what holds when it fails."""
    return facts(d[5], "gives") + facts(d[5], "fails")


def bound(s):
    """The names that a statement gives to what follows it."""
    return {s[2]} if s[0] in ("let", "var") else {s[3]} if s[0] == "place" else set(s[4]) if s[0] == "open" else bound(s[2]) if s[0] == "check" else set()


def inside(body):
    """All names that these statements declare anywhere."""
    out = set()
    for s in body:
        k = s[0]
        out |= bound(s)
        if k in ("if", "for", "while", "match", "change", "check", "let", "var", "open", "with"):
            out |= {s[2]} if k == "for" else set()
            for b in [s[3], s[4]] if k == "if" else [s[5]] if k == "for" else [s[3]] if k in ("while", "change", "check") else [s[2], s[4]] if k == "with" else [b for _, b in s[3]] if k == "match" else [s[5] or [] if k != "open" else s[6]]:
                out |= inside(b)
            if k == "match":
                out.update(n for cases, _ in s[3] for c in cases if c[0] == "case" for n in c[3])
    return out


def free(body):
    """The names that these statements use and do not declare."""
    out, have = set(), set()
    for s in body:
        if s[0] == "if":
            got = uses(s[2]) | free(s[3]) | free(s[4])
        elif s[0] == "while":
            got = uses(s[2]) | free(s[3])
        elif s[0] == "for":
            got = uses(s[3]) | uses(s[4]) | (free(s[5]) - {s[2]})
        elif s[0] == "match":
            got = uses(s[2]).union(*(free(b) - {n for c in cases if c[0] == "case" for n in c[3]} for cases, b in s[3]))
        elif s[0] == "change":
            got = uses(s[2]) | free(s[3])
        elif s[0] == "check":
            got = free([s[2]]) | free(s[3])
        elif s[0] == "with":
            got = free([*s[2], *(("do", s[1], u) for u in s[3]), *s[4]])
        elif s[0] in ("let", "var", "open"):
            got = uses(s[4] if s[0] != "open" else s[5]) | free(s[5] or [] if s[0] != "open" else s[6])
        else:
            got = uses(s[2:])
        out |= got - have
        have |= bound(s)
    return out


def uses(e):
    if isinstance(e, tuple) and e[:1] == ("name",):
        return {e[2]}
    return set().union(*(uses(x) for x in e)) if isinstance(e, (tuple, list)) and e else set()


def tries(e):
    return isinstance(e, (tuple, list)) and (e[:1] == ("try",) or any(tries(x) for x in e))


# Ways that lead into lists. Whoever changes a list ends the names behind it.
def dies(k):
    """Is this a step into the elements of a list, or into a part of a sum? What lies behind it goes when that changes."""
    return isinstance(k, tuple) and (k[0] in ("in", "of") or k[-1] == "in")


ALL = "all", "in"                                           # all elements of a list, lent as a piece
MORE = "more", "in"                                         # what comes behind them, when a list only grows


def piece(k):
    """Is this a step to some elements, or to the same bytes seen as something else?"""
    return isinstance(k, tuple) and k[0] not in ("in", "of")


def even(way):
    """The same way with one step for each element, also if it goes over a piece first. Only so do two ways go side by side."""
    out = []
    for k in way:
        if out and piece(out[-1]) and not isinstance(k, str):
            inside = out[-1][-1] == "in"
            out[-1] = ((k[0], "in") if inside else k) if isinstance(k, tuple) else ("in", None) if inside else None
        else:
            out.append(k)
    return out


def along(a, b):
    """May the longer of two ways that begin at one variable lead through the place that the shorter one leads to?"""
    for x, y in zip(even(a), even(b)):
        if x == y:
            continue
        if isinstance(x, str) or isinstance(y, str):
            return not (isinstance(x, str) and isinstance(y, str))      # two fields, or a field and bytes seen as something else
        if isinstance(x, tuple) and isinstance(y, tuple) and x[0] == y[0]:
            if x[0] == "of":                                # two parts of one case are two places
                return x[1] != y[1]
            if None not in (x[1], y[1]):
                return False
        elif isinstance(x, int) and isinstance(y, int):
            return False
    return True


def far(way):
    """A way as somebody else can know it: which element it was is not told, and it ends where the names of fields do, or after six steps. What is shorter covers more."""
    out = []
    for k in way[:6]:
        if not isinstance(k, str) and not (isinstance(k, tuple) and len(k) == 2 and k[0] == "in"):
            break
        out.append(k if isinstance(k, str) else ("in", None))
    return tuple(out)


def below(way, w):
    """What this way has in front of it once it has gone as far as the other one."""
    return even(w)[len(even(way)):]
