"""`tasks:`, functions that are called again and again, each for one turn. LLP 0068.030.

The parser writes the block out as the plain loop that it means: one turn at a time, of whichever task can run, and between them what was sent goes on its way and arrives.
So everybody but `build --cores` sees an ordinary loop. There each task has a thread, and the same steps between turns are done under one lock: see tasks.h."""
import re

from names import nodes
from syntax import Parser, Wrong

HALVES = {"sender": "receiver", "receiver": "sender"}
OF_THE_LANGUAGE = {"_next_task": "$ next_task", "take": "$take"}      # also where the author has a function called so
OURS = set()                                                # where a block stands: what is written there is written by us, and `doubt` leaves it alone
MOST = 32                                                   # one bit for each task, and two for each line
# The steps of a line, once for all: the loop has them as they stand, and threads as functions. First what its own side has to know, then the step.
HAS, WANTS = "from.sent.len > 0", "to.at >= to.come.len"
LEAVE = ["var was = take(edit way.held)", "way.held = take(edit from.sent)", "from.sent = take(edit was)", "way.there = true"]
ARRIVE = ["var was = take(edit to.come)", "to.come = take(edit way.held)", "was.cut(0)", "way.held = take(edit was)", "to.at = 0", "way.there = false"]
FUNCTIONS = (("has", [("read", "from", "sender")], ["return " + HAS]), ("leave", [("edit", "from", "sender"), ("edit", "way", "way")], LEAVE),
             ("wants", [("read", "to", "receiver")], ["return " + WANTS]), ("arrive", [("edit", "way", "way"), ("edit", "to", "receiver")], ARRIVE))


def parsed(lines, at, names={}):
    """Statements in S, as if they stood at that place. `names` are trees that stand for some of their words, and what they declare gets a name that nobody else can have."""
    body = Parser("fn f():\n" + "".join(f"\t{x}\n" for x in lines), 0).declaration()[5]
    own = {x[2] for x in nodes(body) if x[0] in ("let", "var")}

    def put(x):
        if not isinstance(x, (list, tuple)):
            return x
        if not (isinstance(x, tuple) and len(x) > 1 and isinstance(x[0], str) and type(x[1]) is int):
            return type(x)(map(put, x))
        if x[0] == "name" and x[2] in names:
            return names[x[2]]
        if x[0] in ("let", "var") or x[0] == "name" and x[2] in own:
            return (x[0], at, f" {x[2]}{at}", *map(put, x[3:]))
        return ("name", at, OF_THE_LANGUAGE[x[2]]) if x[0] == "name" and x[2] in OF_THE_LANGUAGE else (x[0], at, *map(put, x[2:]))
    return put(body)


def key(e):
    """A way to a place without the numbers of lines, or None if only a run knows where it leads."""
    if e[0] == "name":
        return e[2],
    way = key(e[2]) if e[0] == "dot" or e[0] == "at" and e[3][0] == "num" else None
    return way and (*way, e[3] if e[0] == "dot" else e[3][2])


def way_there(e):
    first, *rest = key(e)
    return first + "".join(f"[{x}]" if isinstance(x, int) else f".{x}" for x in rest)


def written_out(at, stmts):
    """The block as a mark, for whoever hands it to threads, and the loop that it means."""
    first = next((k for k, s in enumerate(stmts) if s[0] != "keep"), len(stmts))
    calls, halves = [], {}
    for s in stmts[first:]:
        e = s[2] if s[0] == "do" else (None,)
        if s[0] == "keep":
            raise Wrong(s[1], "what holds between all turns stands above the tasks")
        if e[0] != "call" or e[2][0] != "name":
            raise Wrong(s[1], "each line in `tasks:` is a call, as `film(edit v.camera, edit v.full.sender)`, and that is one task")
        for a in (a[3] if a[0] == "label" else a for a in e[3]):
            if a[0] == "edit" and a[2][0] == "dot" and a[2][3] in HALVES:      # a field called so is taken for the half of a line
                line, half = a[2][2], a[2][3]
                if not key(line):
                    raise Wrong(a[1], "a line of a task is one that has a name, `v.full`, because all of them are known before the first turn")
                there = halves.setdefault(key(line), (line, {}))[1]
                if half in there:
                    raise Wrong(a[1], f"a task has the {half} of this line already, and only one can have it")
                there[half] = len(calls), a[1]
        calls.append(e)
    for line, there in halves.values():
        if len(there) == 1:
            (half, (_, where)), = there.items()
            raise Wrong(where, f"no task has the {HALVES[half]} of this line, so {'nobody would take what is sent' if half == 'sender' else 'nothing would ever come'}. Lend it to one: `edit {way_there(line)}.{HALVES[half]}`. If this is no line, the field needs another name in here")
    n = len(calls) + 2 * len(halves)
    if not calls or n > MOST:
        raise Wrong(at, f"there are at most {MOST} in one block, tasks and twice the lines between them, and here {n}" if calls else "there is no task in `tasks:`")
    lines = [(line, there["sender"][0], there["receiver"][0]) for line, there in halves.values()]
    OURS.add(at)
    names, can, steps = {}, ["awake"], []
    for k, e in enumerate(calls):
        names[f"CALL{k}"] = e
        steps += [f"if now == {1 << k}:", f"\tlet got = CALL{k}", "\tmatch got:", "\t\tAgain: pass", f"\t\tRest: awake &= {~(1 << k) & 0xffffffff}"]
    for j, (line, a, b) in enumerate(lines):
        of = lambda text: re.sub(r"\b(from|way|to)\.", lambda m: f"{m[1].upper()}{j}.", text)
        names.update({f"{w}{j}": ("dot", at, line, f) for w, f in (("FROM", "sender"), ("WAY", "way"), ("TO", "receiver"))})
        for i, (when, step, who) in enumerate(((f"not way.there and {HAS}", LEAVE, a), (f"way.there and {WANTS}", ARRIVE, b))):
            bit = 1 << len(calls) + 2 * j + i
            can.append(f"({bit} if {of(when)} else 0)")
            steps += [f"if now == {bit}:", *("\t" + of(x) for x in step), f"\tawake |= {1 << who}"]
    awake, now, loop = parsed([f"var awake: u32 = {(1 << len(calls)) - 1}", "var now: u32 = 0", "while true:", "\tlet can: u32 = " + " | ".join(can), "\tif can == 0: break",
                               "\tnow = _next_task(can, now)", *("\t" + x for x in steps)], at, names)
    return "several", [awake, now, ("once", at, 1, ["tasks", calls, lines]), (*loop[:3], [*stmts[:first], *loop[3]])]


def is_tasks(s):
    return s[0] == "once" and isinstance(s[3], list) and s[3][0] == "tasks"


def outside(g, name):
    """What a function leads to that isn't written in S."""
    from generic import meant_in, plainly
    from program import called
    out, todo, seen = set(), [name], set()
    while todo:
        n = todo.pop()
        if n in seen or n not in g.decls:
            continue
        seen.add(n)
        d = plainly(g.decls[n])
        if d[0] == "extern" or n in g.raw:
            out.add(n)
        elif d[0] in ("fn", "pub"):
            todo += meant_in(g, called(d[5]))
    return out


class Tasks:
    """A part of Body."""

    def tasks(self, at, what, loop):
        """What a block has to be so that its tasks can have threads, and the threads if this is to have some."""
        _, calls, lines = what
        ends = [self.line_type(line) for line, _, _ in lines]
        got, theirs = [], []
        for e in calls:
            here = e[1]
            if self.g.decls.get(e[2][2], " ")[0] not in ("fn", "pub", "anyfn"):
                self.fail(here, f"a task is a function in Laser S. Write one that calls {e[2][2]}")
            for a in (a[3] if a[0] == "label" else a for a in e[3]):
                self.lent_to_a_task(a)
            later = self.later = []
            try:
                self.call(self.g, e[2][2], e[3], here)
            finally:
                self.later = None
            d, params, texts, lent, gives, x = later[0]
            self.gives_a_turn(here, d, gives)
            for i, other in enumerate(theirs):
                if other and (mine := outside(self.g, d[2])):
                    self.fail(here, f"{min(mine)} isn't written in Laser S, and {calls[i][2][2]} leads to {min(other)}, which isn't either. Only one task of a block may lead out, so that no two are out there at once")
            theirs.append(outside(self.g, d[2]))
            got.append((d, params, texts, lent, gives, x, here))
        steps = []
        for j, ((line, a, b), t) in enumerate(zip(lines, ends)):
            for name, params, text in FUNCTIONS:
                n = f"{self.d[2]}_{name}{j}_{at & 65535}_{self.fresh('at')}"
                self.g.decls[n] = "fn", at, n, [], "bool" if text[0][:6] == "return" else None, parsed(text, at)
                self.g.given[n] = [(mode, p, t[half]) for mode, p, half in params]
                later = self.later = []
                try:
                    self.call(self.g, n, [(mode, at, ("dot", at, line, half)) if mode == "edit" else ("dot", at, line, half) for mode, _, half in params], at)
                finally:
                    self.later = None
                steps.append(later[0])
        ways = [x for _, _, _, lent, *_ in steps for x in lent if x[0] and x[3] == "way"]
        self.lie_apart(got, ways)
        changed = [x for _, _, _, lent, *_ in got for x in lent if x[0]] + ways
        for e in calls:                                     # a number is worked out once for a thread, and in every turn of the loop. So nobody may change it, not even this task
            for a in (a[3] if a[0] == "label" else a for a in e[3]):
                self.sees(a, changed, True)
        if self.sure or not self.g.hands:
            return
        all_ = [(d[2], params, texts, gives, x) for d, params, texts, _, gives, x, *_ in [*got, *steps]]
        run, given = self.given_to(f"{self.d[2]}_tasks{at & 65535}_{self.fresh('at')}", all_, 0)
        ways = ", ".join(f"{a}, {b}" for _, a, b in lines)
        there = ", ".join(self.value(("dot", at, ("dot", at, line, "way"), "there"), "bool") for line, _, _ in lines)
        gave = ", ".join(f"(u8 *)&{x}" if x else "0" for *_, x in all_)
        self.put(f"if (!tasks_once_({run}, &{given}, {len(calls)}, {len(lines)}, (const u8[]){{{ways or 0}}}, (const bool[]){{{there or 0}}}, (u8 *const[]){{{gave}}})) {{")
        self.s_while(loop)
        self.put("}")

    def of_a_line(self, t):
        """What the library calls this type, `Line` or a part of one, or None."""
        name = self.g.copies.get(t[1], " ")[0] if isinstance(t, tuple) and t[0] == "struct" else " "
        return re.sub(r".*_", "", name) if name in self.g.decls and self.g.files[self.g.decls[name][1] >> 16] == "std/line.lsrr" else None

    def line_type(self, line):
        """The types of its three parts, if this is a line."""
        t = self.type_of(line)
        if self.of_a_line(t) != "Line":
            self.fail(line[1], "only a `Line` of the library, `use line`, has a sender and a receiver that `tasks:` can carry between")
        return dict(self.g.fields(t))

    def lent_to_a_task(self, a):
        """It is lent once for all turns. So its place is known before, and a value is one that no turn changes."""
        e = a[2] if a[0] in ("edit", "shared") else a
        if a[0] == "shared":
            self.fail(a[1], "a task shares nothing with others: it gives and takes messages")
        if e[0] in ("name", "dot", "at") and not key(e) or a[0] == "edit" and not key(e) or e[0] not in ("name", "dot", "at", "num", "bool", "real", "str"):
            self.fail(a[1], "what a task is lent is worked out once, before the first turn, so give it a name above `tasks:`")
        if key(e) and (e[0] != "name" or self.find(e[2])):
            t = self.type_of(e)
            if self.has_line(t) and not (a[0] == "edit" and self.of_a_line(t) in ("Sender", "Receiver") and e[0] == "dot"):
                self.fail(a[1], "there is a line in here, and nobody would carry what is sent. Lend each task one half of it, `edit v.full.sender`")

    def has_line(self, t):
        if not isinstance(t, tuple):
            return False
        if t[0] == "struct":
            return bool(self.of_a_line(t)) or any(self.has_line(x) for _, x in self.g.fields(t))
        if t[0] == "enum":
            return any(self.has_line(x) for _, fs in self.g.cases(t) for _, x in fs)
        return any(self.has_line(x) for x in t[1:] if isinstance(x, tuple))

    def gives_a_turn(self, at, d, gives):
        cases = [(n, len(parts)) for n, parts in self.g.cases(gives)] if isinstance(gives, tuple) and gives[0] == "enum" else []
        if cases != [("Again", 0), ("Rest", 0)]:
            self.fail(at, f"a task gives a `Turn`: `Turn.Again` if there may be more to do at once, and `Turn.Rest` if there is nothing until something arrives or leaves. {d[2]} doesn't")

    def lie_apart(self, got, ways):
        """What one of them may change no other one is lent, and nothing is worked out from it. Here that has to be sure before the program runs. The middle of a line is changed between turns, so nobody is lent that."""
        from names import along, meet
        same = lambda x, y: x[1] == y[1] and (meet(x[2], y[2]) != "no" or along(x[2], y[2]))
        for k, (d, _, _, lent, _, _, at) in enumerate(got):
            for x in lent:
                if any(same(x, w) for w in ways):
                    self.fail(at, f"{x[3]} of {d[2]} has to do with what is on its way in a line, and that changes between turns. Nobody is lent that")
                for d2, _, _, lent2, _, _, at2 in (y for i, y in enumerate(got) if i != k and x[0]):
                    for y in lent2:
                        if same(x, y):
                            self.fail(max(at, at2), f"{x[3]} of {d[2]} and {y[3]} of {d2[2]} are the same thing, or one lies in the other, and {d[2]} may change it")
