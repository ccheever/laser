"""The C that asks the prover about one function, with what that takes and nothing else, and how several processes write many of them side by side. LLP 0068.038.001.

A function has the same text whoever was asked about before, and whatever else there is in the program. So after a change its answer is still known if nothing of that is in there, and it is all the same
which process writes it. While functions are compiled, much is counted and collected for all of them together: the places that are looked at, facts, values that are counted, tables, blocks, and the types and
helpers, which stand in the order in which somebody first asked for them. So here each question counts anew, and its parts stand in the order in which it leads to them. What a function knows of another one in
its ring that isn't done yet hangs on who begins, so `Model` always begins with the same one."""
import re
from collections.abc import Mapping
from contextlib import suppress
from functools import cache

from beside import side_by_side
from content import NO, PLACES, machinery
from folds import folding
from guess import HEAD
from laws import HERE, types_of
from names import AT_ONCE, KINDS
from products import C as PRODUCTS
from program import BITS, CHECKED, loan, waits
from syntax import Wrong
from unseen import blind

LOUD = "#undef stops\n#define stops(at, more) ({ if (ASKED(at)) __CPROVER_assert(0, \"at \" #at \" \" #more); __CPROVER_assume(0); })"
QUIET = f"#undef stops\n#define stops(at, more) {NO}"      # a function that is seen through has its own question
ENTRY = "void question(void)"
COUNTED = [re.compile(x) for x in (                         # what has a number for the whole program
    r"(\b(?:SEEN\w*|SPOT|PUT|AGAIN|FORE|FO)\()(\d+)(?=,)",  # a place that is looked at: points.py
    r"(\bknown)(\d+)",                                      # a fact about all elements: content.py and each.py
    r"(\bV)(\d+)(?=_C_)",                                   # a value that is counted: counts.py
    r"(\bfrom_C_\w+\()([1-9]\d*)(?=\))")]                   # what is in a table, and 0 is for zeros
FEW, LOT = 100, 50                                          # so many functions one process writes sooner than several, and each of several has at least so many


@cache
def prelude():
    """Every check as a question of its own, and memory that is made of numbers."""
    L = ["#define PROVE 1", "static inline int AT(int check) { return check; }", HEAD, "#ifndef COMES_BACK\n#define COMES_BACK\n#endif\n#ifdef ROUGH\n#define ROUGHLY(any, ...) any()\n#else\n#define ROUGHLY(any, ...) (__VA_ARGS__)\n#endif", f'#include "{HERE}/rt.h"', PRODUCTS, "bool nondet_bool(void); u32 nondet_u32(void); static u32 ANY1, ANY2;",
         "#ifndef VER\n#define VER u16\n#endif",                  # the number of what an array holds. No way through a function has that many different ones
         "static bool any_bool(void) { return nondet_u64() & 1; }", "static Luck any_Luck(void) { return (Luck){0}; }",
         "u64 __CPROVER_uninterpreted_bool(VER v, u32 i); static bool get_bool(VER v, u32 i) { return v ? __CPROVER_uninterpreted_bool(v, i) & 1 : 0; }",
         "#ifdef UNSEEN\n#define ALIKE(yes, whole) ({ bool y_ = (yes); __CPROVER_assume(y_ == (whole)); y_; })\n#else\n#define ALIKE(yes, whole) (yes)\n#endif",
         "#define ix(i, n, at) ({ u64 i_ = (i), n_ = (n); if (i_ >= n_) stops(at, 0); i_; })",
         "static u8 *away_(u8 *p, u64 at) { u64 x = nondet_u64(); __CPROVER_assume(x == at); return p + x; }",      # see `unsure_of` in content.py
         "#define AWAY(t, place) ((t *)away_((u8 *)&(place) - __CPROVER_POINTER_OFFSET(&(place)), __CPROVER_POINTER_OFFSET(&(place))))"]
    for t, w in (("f32", "u32"), ("f64", "u64")):
        L.append(f"static {t} any_{t}(void) {{ return of_bits_{w}(({w})nondet_u64()); }}")
        L.append(f"{w} __CPROVER_uninterpreted_{t}(VER v, u32 i); static {t} get_{t}(VER v, u32 i) {{ return v ? of_bits_{w}(__CPROVER_uninterpreted_{t}(v, i)) : 0; }}")
        L += [f"#define to_{a}_{b}(a, at) ({{ {a} r_; if (!try_{a}_{b}(a, &r_)) stops(at, 0); r_; }})" for u in BITS for a, b in ((t, u), (u, t))]
    for t in BITS:
        L.append(f"static {t} any_{t}(void) {{ return ({t})nondet_u64(); }}")
        L.append(f"{t} __CPROVER_uninterpreted_{t}(VER v, u32 i); static {t} get_{t}(VER v, u32 i) {{ return v ? __CPROVER_uninterpreted_{t}(v, i) : 0; }}")
        L += [f"#define {op}_{t}(a, b, at) ({{ {t} r_; if (!try_{op}_{t}(a, b, &r_)) stops(at, 0); r_; }})" for op in CHECKED.values()]
        L += [f"#define to_{t}_{u}(a, at) ({{ {t} r_; if (NARROW(a, {u}, &r_)) stops(at, 0); r_; }})" for u in BITS]
    return "\n".join(L)


def question(g, d):
    """The C that asks about one function, with only what it takes. Or why it cannot be asked."""
    if waits(d[5]):
        raise Wrong(d[1], "a proof does not know what happens while it waits")
    made, calls, todo = g.function(d), [], [g.cname(d)]
    while todo:
        name = todo.pop()
        why = g.made[name].get("why")
        if why:
            raise Wrong(d[1], why)
        calls.append(name)
        todo += [n for n in sorted(g.made[name]["calls"]) if n not in calls and n not in todo]
    lost = g.lost(d)
    if lost:
        raise Wrong(d[1], f"the question lost this check: {g.where(min(lost) & 0xffffff)}: {KINDS[min(lost) >> 24]}. That is a mistake in the tool")
    given, args = [], []
    for mode, n, t in g.params(d):
        given.append(f"{g.c(t)} p_{n} = {g.helper('any', t)}();")
        args.append(f"p_{n}" if loan(t) or g.small(t) and mode == "read" else f"&p_{n}")
    text = "\n".join([QUIET, *blind(g, g.bodies(calls[1:])), LOUD, f"static {made['head']} {{\n{made['text']}\n}}",
                      f"{ENTRY} {{ ANY1 = any_u32(); ANY2 = any_u32(); __CPROVER_assume(ANY1 <= MOST && ANY2 <= MOST); choose(); //CHOOSE\n{' '.join(given)} {g.cname(d)}({', '.join(args)}); COMES_BACK }}"])
    text, head, middle, last = folding(g, text, lambda: zeros(g, text))
    more = machinery(g, text)
    text = text.replace("//CHOOSE", "FOLD(0, choose_folds();)" if last else "")
    need = led_to(g, text, more, middle, last)
    types, consts, helpers = ([x for n, x in need.items() if n in group] for group in (types_of(g), g.consts, g.helpers))
    # What folds need stands after the types, and before what is done to a content.
    return "\n".join([prelude(), anew("\n".join([f"//KNOWN {more}", PLACES.rstrip(), head, *types, middle, *consts, *helpers, text, last]))]) + "\n"


@cache
def words(text):
    return tuple(dict.fromkeys(re.findall(r"\w+", text)))


def led_to(g, *texts):
    """The types, constants and helpers that these texts take, by their names: in the order in which they ask for them, and each behind those that it takes itself."""
    parts, seen, out = {**types_of(g), **g.consts, **g.helpers}, set(), {}

    def take(names):
        for n in names:
            if n in parts and n not in seen:
                seen.add(n)
                take(words(parts[n]))
                out[n] = parts[n]
    for x in texts:
        take(re.findall(r"\w+", x))
    return out


def zeros(g, text):
    """Does anything in this question begin as zeros?"""
    return "{0}" in text or any("{0}" in x for x in led_to(g, text).values())


def anew(text):
    """With numbers that count what is in this text. Those of blocks and of who is called say something only in a run."""
    for x in COUNTED:
        now = {}
        text = x.sub(lambda m: f"{m[1]}{now.setdefault(m[2], len(now) + 1)}", text)
    return re.sub(r"\b(HIT|CALL)\(\d+", r"\1(0", text)


class Asked(Mapping):
    """The questions by the names of their functions. One that another process has written, and whose answer was there already, is written again if somebody wants to read it."""

    def __init__(self, g):
        self.g, self.texts = g, {}

    def __getitem__(self, n):
        if self.texts[n] is None:
            self.texts[n] = question(self.g, self.g.decls[n])
        return self.texts[n]

    def __contains__(self, n):
        return n in self.texts

    def __iter__(self):
        return iter(self.texts)

    def __len__(self):
        return len(self.texts)


def checks(text):
    """The checks of the function that this question is about, each with its number and that of the fact that it is about, or 0. What has a number of the kind 0 is a call, and no check. How deep calls go
    that come back to their function is no check either, and `stands.depth` tells of it. What a fold calls comes after the function, and has its own question."""
    own = text[text.index(LOUD) + len(LOUD):text.index(ENTRY)]
    return tuple(dict.fromkeys((int(a), int(b or 0)) for a, b in re.findall(r'"deep [^"]*"|\bAT\((\d+)\)(?:, AT\((\d+)\))?', own) if a and int(a) >> 24))


def written(g, fns, there, keep=None, look=False):
    """For each of these functions its question, what is known about that from before, its checks, and why it cannot be asked. `there(text)` looks for an answer, for a few functions only if `look` says so.
    Of a question that has one the text is left out."""
    def one(d):
        try:
            text = question(g, d)
        except Wrong as e:
            return None, None, (), f"cannot be asked, because {e.what}"
        if keep:
            keep.mkdir(exist_ok=True)
            (keep / f"{d[2]}.c").write_text(text)
        return text, None, checks(text), None

    def all_of(lot):
        out = []
        for text, _, its, why in map(one, lot):
            got = text and there(text)
            out.append((None if got and got[1] else text, got, its, why))
        return out
    # @ref LLP 0068.038.001#what-changes — nothing guesses from the source which questions a change can have touched, so all are written, and quickly
    many = min(12, AT_ONCE[0], len(fns) // LOT)
    if len(fns) < FEW or many < 2:
        return all_of(fns) if look else list(map(one, fns))
    for d in fns:                                           # in a large program nearly each leads to all the others, so each process would have to compile them
        with suppress(Wrong):                               # `one` says that
            None if waits(d[5]) else g.function(d)
    lots = side_by_side(all_of, [fns[k::many] for k in range(many)])
    return [lots[i % many][i // many] for i in range(len(fns))]
