"""What all turns of a loop `at once` may do to one thing: add to it, and nothing else. LLP 0068.011.

`sum += x`, `counts[x] += 1`, `best = max(best, x)` and `seen[k] |= bit` have no order that anybody could see, as long as no turn reads what is there. So each core adds to
a copy of its own that starts at nothing, and at the end these are added to the real one. Nobody writes that: the compiler finds it in the plain loop.

A turn that changes nothing of its own may also lead out of the loop, with `return` or `break`. Then what the first one of them says counts, and the turns after it have never
happened. So the plain loop stays as it was written, and the cores only go ahead of it: they do as many turns as have the same outcome, and it goes on from there. If a turn
leads out, or a check in it fails, or a sum might not fit, the plain loop is what does it. So whatever goes wrong is told in the plain order, by the plain code."""
import re

from generic import edits_in, leads_to, meant_in, plain_word, plainly, said
from lists import MOVES
from names import INDEX, MEMORY, PLACES, SUM, Quiet, Wrong, free, line_in, nodes, tries, uses
from program import BITS, called, listed, loan, long_, real, say, word

OPS = {"+=": "+", "-=": "+", "+%=": "+%", "-%=": "+%", "*%=": "*%", "|=": "|", "&=": "&", "^=": "^"}
FORMS = {"+": "+", "+%": "+%", "*%": "*%", "|": "|", "&": "&", "^": "^", "||": "or", "&&": "and"}
SAID = {"+": "`+=`", "+%": "`+%=`", "*%": "`*%=`", "|": "`|=`", "&": "`&=`", "^": "`^=`", "min": "`min`", "max": "`max`", "or": "`or`", "and": "`and`"}
WIDE, FULL = 1 << 32, 1 << 31                               # no loop at once has more turns than this, and no list more elements
LO, HI = "once$lo", "once$hi"
CHANGES = ": a turn that runs at once with others changes only its own element, or adds to something: `n += 1`, `best = max(best, x)`"


def same(a, b):
    from program import bare
    return bare(a) == bare(b)


def root_of(e):
    while e[0] in PLACES and e[0] != "name":
        e = e[2]
    return e[2] if e[0] == "name" else None


def still(e):
    """Working this out twice gives the same twice, and changes nothing."""
    return not any(x[0] in ("call", "make", "try", "edit") for x in nodes(e))


class Target:
    """One thing that turns add to: a word, or the elements of a list."""

    def __init__(self, k, base, at):
        self.k, self.base, self.at, self.how, self.list, self.lent = k, base, at, None, None, False
        self.name = f"once$a{k}"                            # what the function with the turns calls it
        self.own = f" own{k}"                               # and the word in there that starts at nothing
        self.sites, self.pos, self.neg, self.down = {}, {}, {}, False      # where it is added to, how often, and how far up and down at most each time
        self.t, self.asked = None, False                    # is it known before the first turn that all of it fits?

    def said(self):
        return shown(self.base)


def shown(e):
    """A place as its author wrote it."""
    return e[2] if e[0] == "name" else f"{shown(e[2])}.{e[3]}" if e[0] == "dot" else f"{shown(e[2])}[{e[3][2] if e[3][0] == 'num' else '…'}]" if e[0] == "at" else "this"


def may_stop(e):
    """Can working this out stop the program, or ask for memory? This only knows what surely doesn't."""
    return any(x[0] not in ("name", "num", "bool", "text", "dot", "pick", "bin", "un") or x[0] == "bin" and x[2] in ("+", "-", "*", "/", "%", "<<", ">>") or x[0] == "un" and x[2] == "-" for x in nodes(e))


def named(body):
    """What each name in a turn stands for: a place, or None for anything else that has a name. Two branches may each have one that is spelled the same."""
    def words(x):
        return [x] if isinstance(x, str) else [w for y in x for w in words(y)] if isinstance(x, list) else []
    out = {}
    for x in nodes(body):
        if x[0] == "place":
            out.setdefault(x[3], []).append(x[4])
        elif x[0] not in ("name", "dot", "call", "label", "make", "bin", "un", "set", "num", "str", "real", "bool", "as", "size"):      # these only use names
            for w in {w for y in x[2:] for w in words(y)}:
                out.setdefault(w, []).append(None)
    return out


class Sites:
    """Goes through the statements of a turn, and writes them anew: each target gets the name that it has in there."""

    edits = False                                           # do the turns change something of their own?

    def __init__(self, g, body, outside, elem=None, out=None, seen=(), edits=False, type_of=lambda name: None):
        """`outside` says of a name if it belongs to all turns, and `type_of` what it is, or None. `elem` is the piece that a turn has of a list, and `out` the number of the turn, if one may lead out."""
        self.g, self.outside, self.elem, self.out, self.seen = g, outside, elem, out, seen
        self.type_of, self.places = type_of, named(body)
        self.targets, self.leads, self.edits, self.guesses = {}, out is not None and tries(body), edits, []
        self.ahead = ()
        self.body = self.walk(body, (1, False), 0)
        lists = [t for t in self.targets.values() if t.list]
        if any(x[0] == "dot" and len(x) == 4 and x[3] == "len" and any(same(t.base, x[2]) for t in lists) for x in nodes(self.body)):
            self.ahead, self.targets, self.guesses = lists, {}, []       # `counts.len` stands in front of the first `counts[…] += 1`, so once more, now that this is known
            self.body = self.walk(body, (1, False), 0)

    def target(self, base, at, how, is_list):
        root = root_of(base)
        for t in self.targets.values():
            if same(t.base, base):
                break
        else:
            t = self.targets[len(self.targets)] = Target(len(self.targets), base, at)
            t.how, t.list, t.asked = how, is_list, self.edits
        if t.how != how or t.list != is_list:
            raise Wrong(at, f"all turns add to {t.said()} in one way, and here it is {SAID[how]} after {SAID[t.how]}")
        return t

    def split(self, e):
        """The list and the number of the element, or the word itself. None if this is another kind of place."""
        def plain(b):
            return b[0] == "name" and self.outside(b[2]) or b[0] == "dot" and plain(b[2]) or b[0] == "at" and b[3][0] == "num" and plain(b[2])
        if e[0] == "at" and plain(e[2]) and not (e[3][0] == "num" and e[2][0] == "at"):
            return e[2], e[3]
        return (e, None) if plain(e) else None

    def adding(self, s):
        """What a statement adds, if that is all it does: how, the list or word, which element, what, and whether it takes away. The last one says if the target stands in front."""
        _, at, left, op, e = s
        got = self.split(left) if left[0] in PLACES else None
        if not got:
            return None
        if op in OPS:
            return OPS[op], *got, e, op[0] == "-", None
        if op != "=" or got[1] and not still(got[1]):
            return None
        if e[0] == "call" and e[2][0] == "name" and len(e[3]) == 2 and (word_ := plain_word(self.g, e[2][2], at)) in ("min", "max"):
            how, a, b = word_, *e[3]
        elif e[0] == "bin" and e[2] in FORMS:
            how, a, b = FORMS[e[2]], e[3], e[4]
        else:
            return None
        first = same(a, left)
        if not first and not same(b, left) or got[1] and any(edits_in(self.g, e)):
            return None
        return how, *got, b if first else a, False, first

    def times(self, x, now):
        """How often what stands in this loop is done, at most: in one turn, or in all of them together."""
        much, all_ = now
        if x[0] != "for" or much is None:
            return None, all_
        lo, hi = x[3], x[4]
        if hi[0] == "dot" and hi[3] == "len" and (of := self.what(hi[2])) and (listed(of) or of[0] in ("loan", "array") and not long_(of)):       # a record may have a field with that name
            if not (lo[0] == "num" and lo[2] >= 0 or word(low := self.what(lo) if lo[0] in PLACES else None) and low[0] == "u"):
                return None, all_                           # it may begin below zero, and then there are more turns than elements
            if self.elem and hi[2] == ("name", hi[2][1], self.elem) and much == 1 and not all_:
                return 1, True                              # all pieces together have as many elements as the list
            return much * FULL, all_
        return (much * max(0, hi[2] - lo[2]), all_) if lo[0] == hi[0] == "num" else (None, all_)

    def what(self, e):
        """The type of a place, as far as it can be told before the turn is compiled, or None."""
        if e[0] == "name":
            if e[2] not in self.places:
                return self.type_of(e[2])
            got = [p and self.what(p) for p in self.places[e[2]]]
            return got[0] if all(t == got[0] for t in got) else None
        t = self.what(e[2]) if e[0] in ("dot", "at", "cut") else None
        if not isinstance(t, tuple) or e[0] == "dot" and t[0] != "struct" or e[0] != "dot" and t[0] not in ("list", "loan", "array"):
            return None
        return dict(self.g.fields(t)).get(e[3]) if e[0] == "dot" else t[1] if e[0] == "at" else ("loan", t[1])

    def walk(self, x, times, inner):
        if isinstance(x, list):
            out, ask = [], []
            for y in x:
                y = self.walk(y, times, inner)
                if isinstance(y, tuple) and y[:1] == ("once",):
                    ask.append((len(out), y[2]))
                out += [y, ("continue", y[1])] if isinstance(y, tuple) and y[:1] == ("adds",) and y[2] == "out" else [y]      # nothing goes on behind it
            for k, many in reversed(ask):                   # what adds to something of ours goes on in this thread
                if any(n[0] == "adds" or n[0] == "name" and n[2][:6] == "once$a" or n[0] == "name" and n[2][:4] == " own" for n in nodes(out[k + 1:k + 1 + many])):
                    del out[k]
            return out
        if not isinstance(x, tuple) or not x:
            return x
        if x[0] == "adds" and x[2] == "out" and self.out or self.out and len(x) > 1 and type(x[1]) is int and (x[0] == "return" or x[0] == "break" and not inner):
            self.leads = True
            return "adds", x[1], "out", self.out
        if x[0] == "check" and x[2][0] == "set" and self.adding(x[2]):
            raise Wrong(x[1], "whether this adds something can depend on which turns are done before it, so no `else` can stand behind it. Ask with `if` in front")
        if x[0] == "set" and len(x) == 5 and (got := self.adding(x)):
            return self.added(x, got, times)
        if x[0] == "dot" and x[3] == "len" and (t := self.known(x[2])) and t.list:
            return "dot", x[1], ("name", x[1], t.name), "len"
        if x[0] == "call" and len(x) == 4 and x[2][0] == "name":
            return *x[:3], [self.lent(x[2][2], k, y, id(x)) or self.walk(y, times, inner) for k, y in enumerate(x[3])]
        if x[0] == "call" and len(x) == 4 and x[2][0] == "dot" and x[2][3] not in MOVES and len(names := meant_in(self.g, ["." + x[2][3]])) == 1:      # `counts.tally(x)` is `tally(edit counts, x)`
            name, args = *names, [("edit", x[1], x[2][2]), *x[3]]
            got = [self.lent(name, k, y, id(x)) for k, y in enumerate(args)]
            if got[0]:
                return "call", x[1], ("name", x[1], name), [y or self.walk(z, times, inner) for y, z in zip(got, args)]
        if x[0] in ("for", "while") and len(x) > 3:
            more = self.times(x, times)
            return tuple(self.walk(y, more, inner + 1) if isinstance(y, list) else self.walk(y, times if x[0] == "for" else more, inner) for y in x)
        return tuple(self.walk(y, times, inner) for y in x)

    def lent(self, name, k, a, site):
        """A list that is lent to a function which only adds to it."""
        label, e = (a[:3], a[3]) if a[0] == "label" else ((), a)
        if e[0] != "edit" or not (got := self.split(e[2])) or got[1] or not (hows := adds_only(self.g, name, k, self.seen)) or len({h for h, _ in hows}) > 1:
            return None
        (how, down), *more = sorted(hows)
        t = self.target(got[0], e[1], how, True)
        t.lent, t.down = True, t.down or down or bool(more)
        t.sites[site, k] = None, False
        lent, want, have = ("name", e[1], t.name), plainly(self.g.decls[name])[3][k], self.what(got[0])
        if want[2][0] == "list":                            # it only writes to elements, or `adds_only` would have said no
            raise Wrong(e[1], f"`{name}` is lent the elements of {t.said()} here, and not a list that could grow. So write `edit {want[1]}: {want[2][1]}[]` there")
        if want[2][0] == "array" and have and have[0] == "array":      # the copy is as long as the array, so this is one again
            lent = "as", e[1], lent, have
        e = "edit", e[1], lent
        return (*label, e) if label else e

    def known(self, e):
        return next((t for t in (*self.targets.values(), *self.ahead) if e[0] in PLACES and same(t.base, e)), None)

    def added(self, s, got, times):
        how, base, idx, e, down, first = got
        t, at = self.target(base, s[1], how, idx is not None), s[1]
        if first and how in ("or", "and") and (self.edits or any(edits_in(self.g, e))):
            raise Wrong(at, f"what stands behind `{how}` isn't worked out if {t.said()} already says so, and that depends on which turns are done. So write it in front: `{t.said()} = … {how} {t.said()}`")
        if root_of(base) in uses(e) | uses(idx or ()) and not self.lens_only(base, (e, idx)):
            raise Wrong(at, self.reads(t))
        t.sites[id(s)], t.down = times, t.down or down
        if first and how in ("or", "and"):
            self.guesses.append((how, t.said(), called(e), may_stop(e)))
        e = self.walk(e, times, 0)
        if idx is None and how != "+":
            own = "name", at, t.own
            form = {"min": lambda a, b: ("call", at, ("name", at, "$min"), [a, b]), "max": lambda a, b: ("call", at, ("name", at, "$max"), [a, b]), "or": lambda a, b: ("bin", at, "||", a, b), "and": lambda a, b: ("bin", at, "&&", a, b)}.get(how)
            return "set", at, own, "=" if form else s[3] if s[3] in OPS else how + "=", form(*((own, e) if first else (e, own))) if form else e
        return "adds", at, "add", t, None if idx is None else self.walk(idx, times, 0), e, down, first, id(s)

    def lens_only(self, base, parts):
        """Is the only other use of it how long it is?"""
        root, n = root_of(base), 0
        for x in nodes(parts):
            n += (x[:1] == ("name",) and x[2] == root) - (x[:1] == ("dot",) and x[3] == "len" and same(x[2], base))
        return n == 0

    def reads(self, t):
        return f"a turn adds to {t.said()}, so none may read it or change it in another way: what is there depends on which turns are done"

    def check(self):
        """Nothing else in a turn may look at what it adds to."""
        for t in self.targets.values():
            root = root_of(t.base)
            for x in nodes(self.body):
                if x[:1] == ("name",) and x[2] == root and self.outside(root):
                    raise Wrong(x[1], self.reads(t))


def adds_only(g, name, k, seen=()):
    """How a function adds to this list that it is lent, if it does nothing else with it."""
    d = plainly(g.decls.get(name, " "))
    if d[0] not in ("fn", "pub") or (name, k) in seen or k >= len(d[3]):
        return None
    mine, hows = d[3][k][1], set()
    types = {n: t for _, n, t in g.params(d)} if g.decls[name] is d else {}      # one for many types doesn't say them. Only how often it adds depends on them
    try:
        s = Sites(g, [x for x in d[5] if x[0] not in ("needs", "gives")], lambda n: n == mine, seen=(*seen, (name, k)), type_of=types.get)
        s.check()
    except Wrong:
        return None
    for t in s.targets.values():
        if t.base[0] != "name" or not t.list:
            return None
        hows.add((t.how, t.down))
    return hows


def lost(g):
    """A turn that is thrown away gives nothing back, so nothing that it calls may have a list of its own. That can only be seen when all of these are compiled, also the function where the loop stands,
    because a turn may call that one again."""
    while g.thrown:
        at, fn, *guess = g.thrown.pop()
        has_memory = lambda n: any(re.search(r"\bdrop_|\bown\d", x["text"]) for x in g.written([g.cname(g.decls[n])]).values())
        if guess:                                           # the other cores don't know yet what the first turns say, so they ask what nobody would have asked
            how, said_, names, stops = guess
            if stops and has_memory(fn):                 # a turn that is stopped loses its lists, and the plain loop would never have stopped there
                g.errors.append(Wrong(at, f"what stands behind `{how}` isn't worked out if {said_} already says so, but another core may not know that yet. If it stops there, the lists of its turn are lost. "
                                          f"So write it in front: `{said_} = … {how} {said_}`"))
                continue
            for n in leads_to(g, fn):
                if (g.copies.get(n, (n,))[0] in names or any(x[0] == "." and n in g.ends_in.get(x[1:], ()) or x[0] == "." and g.copies.get(n, (n,))[0] in g.ends_in.get(x[1:], ()) for x in names)):
                    endless = any(m in leads_to(g, m) or any(x[0] == "while" for x in nodes(g.decls[m][5])) for m in {n} | leads_to(g, n))
                    if endless or has_memory(n):
                        g.errors.append(Wrong(at, f"what stands behind `{how}` isn't worked out if {said_} already says so, but another core may not know that yet. And {said(n)} "
                                                  f"{'has a loop that may never end' if endless else 'has a list, which would be lost if it stops'}. So write it in front: `{said_} = … {how} {said_}`"))
                        break
        elif has_memory(fn):
            g.errors.append(Wrong(at, "a turn may lead out of this loop, and then those after it have never happened. So what they have asked for would be lost: there can't be lists in here"))


class Adds:
    """A part of Body."""
    turn_out = None                                         # the number of the turn, in a function with turns that may lead out

    # Inside of a turn.
    def s_adds(self, s):
        getattr(self, "adds_" + s[2])(*s[1:2], *s[3:])

    def adds_start(self, at, t):
        """The word that starts at nothing."""
        if t.how == "+":
            t.mark = len(self.out)
            return self.put(f"UP{t.k}")                     # written once it is known how large it may get
        c = self.fresh("own_word")
        self.put(f"{self.g.c(t.t)} {c} = {nothing(t.how, t.t)};")
        self.bind(t.own, t.t, c, "var")

    def adds_add(self, at, t, idx, e, down, first, site):
        g, w = self.g, t.t
        if not idx:
            v = self.value(e, w)
            pos, neg = self.reach(e, w)
            pos, neg = (neg, pos) if down else (pos, neg)
            t.pos[site], t.neg[site] = pos, neg
            v = v if self.settled(v) else self.hold(w, v)
            up, dn = (f"DN{t.k}", f"UP{t.k}") if down else (f"UP{t.k}", f"DN{t.k}")
            if w[0] == "u":
                return self.put(f"ADDS_{up}({v});")
            return self.put(f"ADDS_{up}({v} > 0 ? (u64){v} : 0); ADDS_{dn}({v} < 0 ? 0 - (u64)(i64){v} : 0);")
        ptr = None
        left = "at", at, ("name", at, t.name), idx
        if first:                                           # its number is looked at before the value is worked out
            ptr = self.spot(left)
        v = self.value(e, w)
        if first is None and not self.settled(v) and not self.dry(lambda: (self.place(left), list(self.out))[1]):
            ptr = self.spot(left)                           # `s_set` asks in this order, so the same check is the first that fails
        v = v if self.settled(v) else self.hold(w, v)
        ptr = ptr or self.spot(left)
        if down and t.how == "+%":
            v = self.hold(w, self.wrapped("-%", w, "0", v))
        c, one = f"(*{ptr})", self.find("once$one")
        if t.how == "+":
            pos, neg = self.reach(e, w)
            pos, neg = (neg, pos) if down else (pos, neg)
            t.pos[site], t.neg[site] = pos, neg
            plain = f"ADDS{t.k}_({w}, {ptr}, {v}, {'sub' if down else 'add'}, {self.code(SUM, at)});"
            both = f"ADDS{t.k}_ONE({w}, {ptr}, {v}, {'sub' if down else 'add'}, {self.code(SUM, at)});"
        else:
            plain, both = f"{c} = {joined(t.how, w, c, v)};", shared(t.how, w, ptr, v)
        self.put(f"if ({one.c}) {{ {both} }} else {{ {plain} }}" if one and not t.lent else plain)

    def spot(self, left):
        """The element, looked at once. A byte always leads somewhere if there are 256 of them, and C asks for that before the loop and not in it."""
        p, x = self.place(left[2]), self.fresh("spot")
        t = self.dry(lambda: self.expr(left[3], "u32"))[0]
        i = self.index(left[3], left[1])
        i = i if self.settled(i) else self.hold(t, i)
        look = f"{self.near}ix({i}, {p.c}.len, {self.code(INDEX, left[1])})"
        self.put(f"{self.g.at(p.t[1])} *{x} = &{p.c}.p[{f'{p.c}.len > {full(t)[0]}u ? {i} : {look}' if t in ('u8', 'u16') else look}];")
        return x

    def adds_out(self, at, turn):
        """This turn leads out of the loop. What it says is for the plain loop to work out."""
        _, c = self.expr(turn)
        self.ends(reversed(self.path))
        self.put(f"ended_((u32)({c}));")

    def adds_end(self, at, targets, turns):
        """Hand over what these turns have added. Only now is it known how much that may be."""
        for t in targets:
            c = f"p_{t.name}"
            if t.how == "+":
                up, dn = most(t, t.pos, turns), most(t, t.neg, turns)
                u, over = "u32" if max(up, dn) < WIDE else "u64", max(up, dn) >= 1 << 64
                fits = up < 1 << BITS[t.t] and not dn and not t.lent or t.asked or t.down or t.t[0] == "i"      # see `bounds`
                for i, text in enumerate(self.out):         # one by one, because a mark for its line belongs to each
                    text = re.sub(rf"^(\s*)UP{t.k}$", rf"\1{u} up{t.k} = 0, dn{t.k} = 0;{f' bool over{t.k} = 0;' if over else ''}", text, flags=re.M)
                    text = re.sub(rf"\bADDS_(UP|DN){t.k}\(", lambda m: f"ADDS_{'OVER' if over else 'WORD'}({m[1].lower()}{t.k}, over{t.k}, ", text)
                    self.out[i] = re.sub(rf"\bADDS{t.k}_(ONE)?\(", lambda m: f"ADDS_{'WRAP' if fits else 'CHECK'}{'_ONE' if m[1] else ''}(", text)
                if not t.list:
                    self.put(f"*(Sum_ *){c} = (Sum_){{up{t.k}, dn{t.k}, {f'over{t.k}' if over else 0}}};")
            elif not t.list:
                self.put(f"*{c} = {self.find(t.own).c};")

    def adds_may(self, at, turn):
        """In here a turn may lead out, also by a `try`."""
        self.turn_out = turn

    def reach(self, e, w):
        """How far above and below zero this may be."""
        n = self.const(e)
        if n is not None:
            return max(n, 0), max(-n, 0)
        if e[0] == "pick":
            a, b = self.reach(e[3], w), self.reach(e[4], w)
            return max(a[0], b[0]), max(a[1], b[1])
        if e[0] == "bin" and e[2] == "&" and word(t := self.dry(lambda: self.expr(e, w))[0]) and t[0] == "u":      # its own type, and not the one that it is turned into
            return min(self.reach(e[3], t)[0], self.reach(e[4], t)[0]), 0
        if e[0] == "call" and e[2][0] == "name" and word(e[2][2]) and len(e[3]) == 1 and e[2][2] not in self.g.decls:
            a, b = self.reach(e[3][0], e[2][2]), full(e[2][2])
            return min(a[0], b[0]), min(a[1], b[1])
        t = self.dry(lambda: self.expr(e, w))[0]
        return (1, 0) if t == "bool" else full(t) if word(t) else full(w)

    # Around the turns.
    def ahead(self, at, about):
        """A loop whose turns change nothing of their own. What comes back is where the plain loop has to go on."""
        b, name = lambda op, x, y: ("bin", at, op, x, y), lambda n: ("name", at, n)
        lo, hi, g = name(LO), name(HI), self.g
        if about[0] == "list":
            _, x, i, xs, by, start, loop, body = about
            t = self.find(xs[2]).t
            if t == "?":                                    # that has been told already
                raise Quiet(at, "")
            if not (loan(t) or isinstance(t, tuple) and t[0] == "array" or listed(t)):
                self.fail(at, f"`for` goes through a list, not {say(t)}")
            self.g.piecemeal(t, at)
            size = self.value(("dot", at, xs, "len"), "u32")
            size = size if self.settled(size) else self.hold("u32", size)
            piece, turn = name("once$xs"), name("once$k" if by else i)
            if by:
                n = self.value(by, "u32")
                turns = self.hold("u32", f"{size} / {n} + ({size} % {n} != 0)")
                first = [("let", at, i, None, b("*%", turn, by), None), ("place", at, "read", x, ("cut", at, piece, name(i), ("call", at, name("$min"), [by, b("-", ("dot", at, piece, "len"), name(i))]), True))]
            else:
                turns, first = size, [("place", at, "read", x, ("at", at, piece, name(i)))] * (x != "_")
            top, last = lo, hi
            given, args = [("read", "once$xs", ("loan", t[1]))], [xs]
            checks = [] if by else [("assert", at, b("<=", hi, ("dot", at, piece, "len")))]
            mine, counted, elem, from_ = {x, i, xs[2]}, turn[2], x if by else None, None
        else:
            loop = about[1]
            _, _, i, first_, last_, body = loop
            body, by, first = [s for s in body if s[0] != "keep"], None, []
            t, x, y = self.span(loop)
            if not word(t) or t[0] != "u":
                self.fail(at, f"`at once` counts with a word without a sign, not {say(t)}")
            from_, to = x if self.settled(x) else self.hold(t, x), y if self.settled(y) else self.hold(t, y)
            turns = self.hold("u32", f"COUNT_({from_}, {to})")
            counted = i if i != "_" else " count"
            here, turn = name("once$from"), b("-%", name(counted), name("once$from"))
            as_t = lambda e: e if t == "u32" else ("call", at, name("$" + t), [e])
            top, last = b("+%", here, as_t(lo)), b("+%", here, as_t(hi))
            given, args = [("read", "once$from", t)], [name(" from")]
            checks = [("assert", at, b("<=", last, last_))] if last_[0] == "dot" and last_[3] == "len" and still(last_) else []      # so that C sees which elements are there
            mine, elem = {i}, None
            self.path[-1].names[" from"] = self.a_word(t, from_)
        element = {x: ("loan", t[1]) if by else t[1]} if about[0] == "list" else {}
        sites = Sites(g, body, lambda n: n not in mine and self.known_here(n), elem, turn, type_of=lambda n: element.get(n) or (v := self.find(n)) and v.t)
        sites.check()
        self.in_order(at, body)
        lie = lambda e: {root for n in uses(e) if (v := self.find(n)) for root, _ in v.places()}
        checks = [c for c in checks if not lie(c[2]) & {root for t in sites.targets.values() for root in lie(t.base)}]      # what turns add to is lent for that alone
        lent = {n: f"{n.strip()}$once" if n[0] == " " else n for n in sorted((free([*checks, *sites.body]) | uses(by or ())) - mine - {LO, HI, "once$xs", "once$from"}) if self.known_here(n)}
        from once import under
        if checks and about[0] != "list":
            checks = under(checks, lent)
        inner = [*[("adds", at, "may", turn)] * sites.leads, *checks, ("for", at, counted, top, last, [*under(first, lent), *under(sites.body, lent)])]
        fn = f"{self.d[2]}_once{line_in(self.g, at)}_{self.fresh('at')}"
        later, overlap, targets = self.compiled(at, fn, given, args, lent, sites, inner, "read", WIDE if about[0] != "list" else FULL)
        if sites.leads:
            g.thrown.append((at, fn))
        g.thrown += [(at, fn, *x) for x in sites.guesses]
        if self.sure:                                       # this only looks whether the rules hold
            return
        from once import price
        done = self.go_ahead(at, fn, later, overlap, targets, turns, price(g, body), sites.leads, size if about[0] == "list" else None) or "0"
        if by:                                              # the plain loop goes on with the first turn that is left
            at_ = self.find(start).c
            self.put(f"{at_} = {done} < {turns} ? {done} * {n} : {size};")
            again = loop
        else:
            from_ = from_ or "0"
            self.path[-1].names[" start"] = self.a_word(t if about[0] != "list" else "u32", self.hold(t if about[0] != "list" else "u32", f"({t if about[0] != 'list' else 'u32'})({from_} + {done})"))
            self.path[-1].names[" stop"] = self.a_word(t if about[0] != "list" else "u32", to if about[0] != "list" else size)
            again = "for", at, loop[2], name(" start"), name(" stop"), loop[5]
        g.kept.append(again)                                # its number is looked at, so nobody else may get it
        self.s_for(again)

    def known_here(self, n):
        got = self.find(n)
        return bool(got) and got.t != "?"

    def a_word(self, t, c):
        from names import Name
        self.fixed.add(c)
        return Name(t, c, "let")

    def compiled(self, at, fn, given, args, lent, sites, inner, mode, turns):
        """The function with the turns: it is compiled like any other, and the call is looked at like any other call. So nothing that is added to can be read under another name."""
        g, targets = self.g, list(sites.targets.values())
        name = lambda n: ("name", at, n)
        for t in targets:
            have = self.type_of(t.base)
            t.t = have[1] if t.list and isinstance(have, tuple) and have[0] in ("array", "loan", "list") else None if t.list else have
            if t.t is None or not (word(t.t) or real(t.t) or t.t == "bool" and not t.list):
                self.fail(t.at, f"a turn adds to a word, or to the elements of a list of words. {t.said()} is {say(have)}")
            if real(t.t) and t.how not in ("min", "max"):
                self.fail(t.at, f"what floats add up to depends on the order. Add up each piece by itself, `for part, at in xs by 4096`, and then what the pieces gave")
        one = any(t.list and not t.lent for t in targets)
        body = [*(("adds", at, "start", t) for t in targets if not t.list), *inner, ("adds", at, "end", targets, turns)]
        g.decls[fn], g.turns_of[fn] = ("fn", at, fn, [], None, body), g.turns_of.get(self.d[2], self.d[2])
        g.given[fn] = [*given, ("read", LO, "u32"), ("read", HI, "u32"), *((mode, c, self.find(n).t) for n, c in lent.items()),
                       *(("edit", t.name, ("loan", t.t) if t.list else t.t) for t in targets), *[("read", "once$one", "bool")] * one]
        later, self.overlap, told = [], [], len(g.errors)
        self.later, none = later, self.fresh("none")
        was, self.out, self.orelse = (self.out, self.orelse), [], none      # where it adds to is only looked for if several cores begin, and if it isn't there they don't: a turn that gets there stops
        try:
            self.call(g, fn, [*args, ("num", at, 0), ("num", at, 0), *(name(n) if mode == "read" else ("edit", at, name(n)) for n in lent), *(("edit", at, t.base) for t in targets), *[("bool", at, False)] * one], at)
        except Wrong as e:
            if isinstance(e, Quiet) or not re.search(r"\bonce\$a(\d+)\b", e.what):
                raise
            t = targets[int(re.search(r"\bonce\$a(\d+)\b", e.what)[1])]
            self.fail(at, f"a turn adds to {t.said()}, and that lies in something that the turns read or add to under another name. Give what they need a name before: `let` for a word, `read` for another list")
        finally:
            overlap, self.overlap, self.later = self.overlap, None, None
            ways, (self.out, self.orelse) = self.out, was
            for e in g.errors[told:]:
                e.what += CHANGES * bool(re.search(r"may not change($|, because)", e.what))
        if not later or g.function(g.decls[fn]).get("wrong"):
            raise Quiet(at, "")
        self.by_value(at, lent, later[0][3])
        return (*later[0][1:3], ways, none), overlap, targets

    def go_ahead(self, at, fn, later, overlap, targets, turns, cost, leads, size, edit=False):
        """C that lets the cores do as many turns as they can. Gives the name of how many those are, or nothing if one core has to do all."""
        g, (params, texts, ways, none) = self.g, later
        if edit and any(t.how == "+" and None in (most(t, t.pos, WIDE, None), most(t, t.neg, WIDE, None)) for t in targets):
            return None                                     # nobody can say before that it will fit, and afterwards the elements have changed
        many, had = {t.name: t for t in targets}, set(g.helpers)
        fields, values, out, lines, ends, ok, commit, when = [], [], [], [], [], [], [], list(overlap)
        for k, ((mode, n, t), c) in enumerate(zip(params, texts)):
            if n in (LO, HI):
                out.append("from" if n == LO else "to")
            elif n == "once$one":
                out.append(" || ".join(f"g->c{t.k}.one" for t in targets if t.list and not t.lent))
            elif n in many and many[n].list:
                x = many[n]
                fields.append(f"Copies_ c{x.k};")
                values.append(f"copies_({c}.p, {c}.len, sizeof({x.t}), {nothing(x.how, x.t, bits=True)}, (u64){turns} * {max(1, (cost or 4000) // 4)}, {int(x.lent)})")
                lines.append(f"{g.c(t)} c{x.k} = {{({g.at(x.t)} *)copy_take_(&g->c{x.k}, {self.code(MEMORY, at)}), g->c{x.k}.len}};")
                ends.append(f"copy_back_(&g->c{x.k}, c{x.k}.p);")
                out.append(f"c{x.k}")
                when.append(f"{c}.len * (u64)sizeof({x.t}) <= (u64){turns} * {cost or 4000}")
                check = x.how == "+" and x.t[0] == "u" and not x.down
                ok.append(f"{self.join(x, check)}(&g.c{x.k})")
                commit.append(f"{self.join(x, check)}_into(&g.c{x.k});")
                if x.how == "+" and (not check or edit):
                    when += self.bounds(x, turns, size, f"LEAST_({x.t}, {c})", f"MOST_({x.t}, {c})")
            elif n in many:
                x, slot = many[n], "Sum_" if many[n].how == "+" else g.c(many[n].t)
                fields.append(f"{slot} r{x.k};")
                values.append("{0}" if x.how == "+" else nothing(x.how, x.t))
                lines.append(f"{slot} s{x.k};")
                out.append(f"({g.at(x.t)} *)&s{x.k}")
                ends.insert(0, f"SUM_JOIN(g->r{x.k}, s{x.k});" if x.how == "+" else f"g->r{x.k} = {joined(x.how, x.t, f'g->r{x.k}', f's{x.k}')};")
                was = f"(*{c})"
                if x.how == "+":
                    ok.append(f"SUM_FITS({was}, g.r{x.k}, {', '.join(ends_of(x.t))})")
                    commit.append(f"{was} = ({x.t})((u64){was} + g.r{x.k}.up - g.r{x.k}.dn);")
                    if edit:
                        when += self.bounds(x, turns, size, was, was)
                else:
                    commit.append(f"{was} = {joined(x.how, x.t, was, f'g.r{x.k}')};")
            else:
                place = not g.small(t) or mode == "edit" and not loan(t)
                fields.append(f"{'const ' if place and mode == 'read' else ''}{g.at(t) if place else g.c(t)} {'*' if place else ''}a{k};")
                values.append(f"({g.at(t)} *){c}" if place and mode == "edit" else c)
                out.append(f"g->a{k}")
        if None in when:                                    # then nobody needs these, and what they stand on isn't there
            for h in [h for h in g.helpers if h[:5] == "join_" and h not in had]:
                del g.helpers[h]
            return None
        g.adds = g.adds or any(t.list for t in targets)
        order = sorted(range(len(fields)), key=lambda j: fields[j][:8] != "Copies_ ")      # the runtime wants to find the lists
        fields, values = [fields[j] for j in order], [values[j] for j in order]
        given, run, back = f"Given_{fn}", f"run_{fn}", [x for x in ends if x[:4] == "copy"]
        g.types.append(f"typedef struct {{ {' '.join(fields)} u32 lock; }} {given};")
        merge = [x for x in ends if x[:4] != "copy"]
        text = f"    {given} *g = given; {' '.join(lines)}\n    {g.cname(g.decls[fn])}({', '.join(out)});\n    " + (f"adds_lock_(&g->lock); {' '.join(merge)} adds_open_(&g->lock);" if merge else "") + " ".join(back)
        g.made[run] = {"gives": None, "record": [], "places": {}, "at": self.now, "calls": {g.cname(g.decls[fn])}, "text": text, "head": f"void {run}(void *given, u32 from, u32 to)"}
        self.calls.add(run)
        from once import CHEAP
        sure, a, done = max(1, CHEAP // max(cost, 1)) if cost is not None else 1, self.fresh("given"), self.fresh("done")
        when = [f"{turns} > ONCE_LEAST({sure})", *when]
        lists = [t for t in targets if t.list]
        self.put(f"u32 {done} = 0;")
        if ways:
            self.put(f"if (CORES_ && {when[0]}) {{")
            self.out += ways
            self.put(f"if ({' && '.join(when[1:]) or 1}) {{")
        else:
            self.put(f"if (CORES_ && {' && '.join(when)}) {{")
        self.put(f"{given} g = {{{', '.join([*values, '0'])}}}{', was = g' if targets and not edit else ''};")
        if edit:
            self.put(f"once_({run}, &g, {turns}, {sure}); {done} = {turns};")
        else:
            self.put(f"{done} = ahead_once_({run}, &g, {'&was' if targets else '0'}, sizeof g, {len(lists)}, {turns}, {sure}, {int(leads)});")
        if targets:
            self.put(f"if ({done} && {' & '.join(ok) or 1}) {{ {' '.join(commit)} }} else {done} = 0;")
            for t in lists:
                self.put(f"copies_end_(&g.c{t.k});")
        self.put("} }" if ways else "}")
        if any(f"goto {none};" in x for x in ways):
            self.put(f"{none}:;")
        self.fixed.add(done)
        return done

    def bounds(self, x, turns, size, low, high):
        """That it fits whatever the turns add, asked before they do."""
        out = []
        for amounts, was, end in (x.pos, high, 1), (x.neg, low, 0):
            parts = []
            for site, much in amounts.items():
                times, all_ = x.sites[site]
                if much and (times is None or times * much >= 1 << 64):
                    return [None]
                if much:
                    parts.append(f"(__int128){size if all_ else turns} * {times * much}ull")
            if any(times is None for times, _ in x.sites.values()):
                return [None]
            if parts:
                out.append(f"(__int128){was} {'+' if end else '-'} {f' {chr(43) if end else chr(45)} '.join(parts)} {'<=' if end else '>='} {ends_of(x.t)[end]}")
        return out

    def join(self, x, check):
        """The C that adds up the copies of a list, and says whether that and the real one fit. And the C that puts it there."""
        name, a = f"join_{ {'+': 'add', '+%': 'add', '*%': 'mul', '|': 'or', '&': 'and', '^': 'xor'}.get(x.how, x.how)}_{x.t}{'_fits' if check else ''}", self.g.at(x.t)
        if name not in self.g.helpers:
            each = lambda to, from_: f"for (u32 i = 0; i < n; i++) {{ {x.t} v = {joined(x.how, x.t, f'{to}[i]', f'{from_}[i]')};{f' over |= v < {to}[i];' if check else ''} {to}[i] = v; }}"
            self.g.helpers[name] = (f"static bool {name}(Copies_ *c) {{ u32 n = c->len; Copy_ *a = c->all; ANEW_; if (!a) return 1; {x.t} *to = COPY_OF(a), over = 0;\n"
                                    f"    for (Copy_ *b = a->all; b; b = b->all) {{ const {x.t} *from = COPY_OF(b); {each('to', 'from')} }}\n"
                                    + (f"    const {a} *real = c->real; for (u32 i = 0; i < n; i++) over |= ({x.t})(real[i] + to[i]) < to[i];\n" if check else "") + "    return !over; }")
            self.g.helpers[name + "_into"] = f"static void {name}_into(Copies_ *c) {{ ANEW_; if (!c->all) return; {a} *real = c->real; const {x.t} *from = COPY_OF(c->all); u32 n = c->len; for (u32 i = 0; i < n; i++) real[i] = {joined(x.how, x.t, 'real[i]', 'from[i]')}; }}"
        return name


def most(t, amounts, turns, unknown=1 << 200):
    """No more than this is added in all turns together, or taken away."""
    n = 0
    for site, (times, all_) in t.sites.items():
        much = amounts.get(site, full(t.t)[0] if times is None else 0)
        if much and times is None:
            return unknown
        n += much * (times or 0) * (FULL if all_ else turns)
    return n


def full(w):
    """How far above and below zero a word goes."""
    n = BITS[w]
    return ((1 << n) - 1, 0) if w[0] == "u" else ((1 << n - 1) - 1, 1 << n - 1)


def ends_of(w):
    """The lowest and the highest value of a word, for C."""
    up, down = full(w)
    return f"-(__int128){down}ull" if down else "0", f"{up}ull"


def nothing(how, t, bits=False):
    """What adds nothing: 0, or the largest one for `min`. With `bits` as a number."""
    if t == "bool":
        return "1" if how in ("and", "&") else "0"
    if how in ("min", "max") and real(t):
        text = f"{'-' if how == 'max' else ''}INF_{t}"
        return f"raw_{t}({text})" if bits else text
    if how in ("+", "+%", "|", "^") or how == "max" and t[0] == "u":
        return "0"
    up, down = full(t)
    n = {"*%": 1, "&": (1 << BITS[t]) - 1, "min": up, "max": 1 << BITS[t] - 1}[how]
    return f"{n}ull" if bits else f"({t}){n}ull"


def joined(how, t, a, b):
    """C for two of them as one."""
    if how in ("min", "max"):
        return f"{how}_{t}({a}, {b})"
    if t == "bool":
        return f"({a} {how[0] if how in '|&^' else {'or': '|', 'and': '&'}[how]} {b})"
    wide = "u64" if BITS[t] == 64 else "u32"
    return f"({t})(({wide}){a} {how[0]} ({wide}){b})"


def shared(how, t, ptr, v):
    """The same for an element that other cores add to right now."""
    if how in ("min", "max"):
        better = f"now_ {'<' if how == 'min' else '>'} was_" if word(t) else f"!alike_{t}(&now_, &was_)"
        return (f"{{ {t} *to_ = ({t} *){ptr}, was_; __atomic_load(to_, &was_, __ATOMIC_RELAXED); for (;;) {{ {t} now_ = {how}_{t}(was_, {v}); if (!({better}) || __atomic_compare_exchange(to_, &was_, &now_, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) break; }} }}")
    if how == "*%":
        wide = "u64" if BITS[t] == 64 else "u32"
        return f"{{ {t} *to_ = ({t} *){ptr}, was_ = __atomic_load_n(to_, __ATOMIC_RELAXED); while (!__atomic_compare_exchange_n(to_, &was_, ({t})(({wide})was_ * ({wide}){v}), 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)); }}"
    return f"__atomic_fetch_{ {'+%': 'add', '|': 'or', '&': 'and', '^': 'xor'}[how]}(({t} *){ptr}, {v}, __ATOMIC_RELAXED);"
