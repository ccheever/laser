"""What functions promise of their machine code, `ships no check, no call, 12 a turn`, looked at in the finished library.

Such a function is never put into its callers, and is there even if nobody calls it: ALONE in rt.h. So its code is in one place, whoever calls it, and can be found by its name. Every version of it
is looked at: each copy for other types, one for each kind of processor, and what Clang makes of it for some callers, NAME.something.

- **No check:** nothing in there can stop the program, also not in what it calls.
- **No call:** nothing is called, also not as the last thing. A check that fails goes to `stops`, which never comes back, so that is none.
- **N a turn:** from where a loop is entered, at most N instructions run until it is there again. Clang may do several turns of the author's at once, and that is one here. What is called in a turn counts. If a loop
  is around another one, or something has a loop that isn't in the library, like `memcpy`, there is no such number.

What isn't understood here is an error and never a yes. So it doesn't look at how something was compiled, only at what came out: the text of `objdump`, and the names in the library."""
import re
import subprocess as sp
from bisect import bisect_left
from functools import lru_cache

from names import BOTH, why as why_of

HEAD = re.compile(r"^(?:static |HIDDEN )?ALONE\((-?\d+), (\d), (\d), (\d+)\) (?:LEADS\([^)]*\) )?[^(]*?(\w+)\(", re.M)
LINE = re.compile(r"\s*([0-9a-f]+):\s+(\S+)\s*(.*?)\s*(?:(?:;|##|//|# ).*)?$")
FILL = re.compile(rb"(\x66*\x2e?\x0f\x1f(\x00|\x40.|\x44..|\x80.{4}|\x84.{5})|\x66*\x90)*", re.S)     # Intel's ways to do nothing
AT = re.compile(r"(?:^|[ ,])(0x[0-9a-f]+)(?: <.*>)?$")
CALLS, ENDS, TRAPS = {"bl", "call", "callq"}, {"ret", "retq", "retl", "retaa", "retab", "eret", "return"}, {"brk", "udf", "hlt", "ud2", "int3", "unreachable"}
FAR = {"blr", "blraa", "blrab", "blraaz", "blrabz", "call_indirect", "call_ref"}         # calls of what a register says
TABLES = {"br", "braa", "brab", "braaz", "brabz"}
FAR_BACK = 200                                              # how many instructions may lie between what is read from a table and the jump. Clang puts there what stays the same in a loop
LISTED = re.compile(r"(?:\[x\d+, (?:x\d+, lsl|w\d+, uxtw) #3\]|\w*\(%\w+,%\w+,8\))(?:, %\w+)?$")
READS = {"adr", "adrp", "ldr", "ldrsw", "ldrb", "ldrh", "prfm"}        # they name a place and don't go there
GONE = {"abort", "exit", "_exit", "longjmp", "_longjmp", "__stack_chk_fail"}        # of others, these never come back
QUIET = {"memcpy", "memmove", "memset", "bzero", "__bzero", "memcmp", "bcmp", "memchr", "strlen", "malloc", "calloc", "realloc", "free", "fmod", "fmodf", "pthread_getspecific"}      # and these always do
MANY = re.compile(r"rep(n?[ze])? (movs|stos|cmps|scas|lods)|memory\.(copy|fill|init)|(cpy|set[gpme])[a-z]* \[")      # one instruction, and a loop all the same


class No(Exception):
    """This promise is broken, or nobody can look at it."""


def told(command):
    done = sp.run([str(x) for x in command], capture_output=True, text=True)
    if done.returncode:
        raise No(f"nobody can look into the library: {done.stderr.strip()[:200] or command[0]}")
    return done.stdout


class Code:
    """The machine code of a library. A place is a number, and what is outside is a name."""

    def __init__(self, path):
        magic = path.read_bytes()[:4]
        self.mac, self.names, self.places, self.steps, self.after, self.before = magic == b"\xcf\xfa\xed\xfe", {}, {}, {}, {}, {}
        if not self.mac and magic not in (b"\x7fELF", b"\0asm"):
            raise No("nobody here can read such a file")
        self.lists = set()                                  # the functions that have places of their own in a list
        for l in told(["nm", path]).splitlines():
            m = re.fullmatch(r"([0-9a-f]+) ([tTwWiV]) (\S+)", l.strip())
            name = m and m[3][self.mac and m[3][:1] == "_":]
            if m and not re.match(r"(asm_\w+\.\d+|\$[xdt](\.\d+)?)$", name):       # those are places in a function, and no name in C
                self.names.setdefault(int(m[1], 16), []).append(name)
                self.places.setdefault(name, []).append(int(m[1], 16))
            if m := re.fullmatch(r"[0-9a-f]+ [sSdDrR] (\S+)\.step\d+(\.\d+)?", l.strip()):        # `goto *step4[…]`
                self.lists.add(m[1][self.mac:])
        self.outside, last, inside = {}, None, False
        if self.mac:                                        # where a call of something outside goes first
            for l in told(["objdump", "--macho", "--indirect-symbols", path]).splitlines():
                inside = "stubs" in l if l.startswith("Indirect") else inside
                if inside and (m := re.fullmatch(r"0x([0-9a-f]+)\s+\d+ (\S+)", l.strip())):
                    self.outside[int(m[1], 16)] = m[2][1:]
        data = [(int(m[1], 16), int(m[1], 16) + int(m[2])) for m in re.finditer(r"^0x(\w+)\s+(\d+) \S+$", told(["objdump", "--macho", "--data-in-code", path]), re.M)] if self.mac else []
        for i, (low, high) in enumerate(data):              # and what fills up the room behind it
            raw, end = raw if i else path.read_bytes(), min((x for x in self.names if x >= high), default=high)
            data[i] = low, end if FILL.fullmatch(raw[high:end]) else high
        self.many = set()
        for l in told(["objdump", "-d", "-z", "--no-show-raw-insn", path]).splitlines():
            if m := re.match(r"([0-9a-f]+) <(.*)@plt>:", l):
                self.outside[int(m[1], 16)] = m[2]
            elif l.startswith("Disassembly"):               # what comes before doesn't run on into this section
                last = None
            elif m := LINE.match(l):
                at, op, args = int(m[1], 16), m[2], m[3].replace("\t", " ")
                if any(low <= at < high for low, high in data):         # a table, for a `match`
                    continue
                if MANY.match(f"{op} {args}"):
                    self.many.add(at)
                if op in ("notrack", "bnd", "rep", "repz", "data16", "lock"):
                    op, _, args = args.partition(" ")
                self.steps[at] = op, args
                if last is not None:
                    self.after[last], self.before[at] = at, last
                last = at
        if magic == b"\0asm":
            self.flat(path.read_bytes())
        self.pointers = "hand_" in self.places              # `at once` hands functions to others by their places
        self.known = {}

    def flat(self, data):
        """WebAssembly has blocks and no places to go to, and functions have numbers. So this says it as other processors would: where each jump goes, and where each function begins."""
        def number():
            nonlocal at
            n = shift = 0
            while True:
                byte, at = data[at], at + 1
                n, shift = n | (byte & 127) << shift, shift + 7
                if byte < 128:
                    return n
        at, starts, order, away = 8, {}, sorted(self.steps), []
        while at < len(data):
            kind, size = number(), number()
            end = at + size
            if kind == 2:                                   # what it takes from outside. The functions among that have the first numbers
                for _ in range(number()):
                    name = b""
                    for _ in range(2):
                        n = number()
                        name, at = data[at:at + n], at + n
                    what, at = data[at], at + 1
                    if what == 0:
                        away.append(name.decode())
                        number()
                    elif what == 3:
                        at += 2
                    else:
                        at += what == 1
                        more = number()
                        number(), more & 1 and number()
            elif kind == 10:
                for i in range(number()):
                    low, size = at, number()
                    starts[len(away) + i] = low, at + size
                    at += size
            at = end
        self.outside = {(1 << 40) + i: n for i, n in enumerate(away)}
        for i, (low, high) in starts.items():               # a function begins behind its variables
            mine = [x for x in order[bisect_left(order, low):bisect_left(order, high)]]
            starts[i] = mine[0]
            if low in self.names:
                self.names[mine[0]] = self.names.pop(low)
            open_, ends, other = [], {}, {}
            for x in mine:
                op = self.steps[x][0]
                if op in ("block", "loop", "if", "try_table"):
                    open_.append(x)
                elif op == "else":
                    other[open_[-1]] = x
                elif op in ("try", "catch", "catch_all", "delegate", "rethrow", "throw", "throw_ref"):
                    raise No(f"it has a `{op}`")
                elif op == "end":
                    ends[open_.pop() if open_ else None] = x
            to = lambda depth: ends[None] if depth == len(open_) else open_[-1 - depth] if self.steps[open_[-1 - depth]][0] == "loop" else ends[open_[-1 - depth]]
            for x in mine:
                op, args = self.steps[x]
                if op in ("block", "loop", "if", "try_table"):
                    open_.append(x)
                    if op == "if":
                        self.steps[x] = op, f"0x{self.after[other[x]] if x in other else ends[x]:x}"
                elif op == "else":
                    self.steps[x] = "b", f"0x{ends[open_[-1]]:x}"
                elif op == "end":
                    if not open_:
                        self.steps[x] = "ret", ""
                    else:
                        open_.pop()
                elif op in ("br", "br_if"):
                    self.steps[x] = "b" if op == "br" else op, f"0x{to(int(args)):x}"
                elif op[:3] == "br_":
                    self.steps[x] = ("br", args) if op == "br_table" else ("call_ref", args)
                elif op[:11] == "return_call":
                    raise No(f"it has a `{op}`")
                elif op == "call":
                    self.steps[x] = op, int(args)
        for x, (op, args) in self.steps.items():
            if type(args) is int:
                self.steps[x] = op, f"0x{starts[args] if args in starts else (1 << 40) + args:x}"
        self.places = {}
        for x, names in self.names.items():
            for n in names:
                self.places.setdefault(n, []).append(x)

    def name(self, at):
        """What is there, as its author knows it."""
        from generic import said
        n = self.outside.get(at) or (self.names.get(at) or [f"{at:#x}"])[0]
        return said(n[2:]) if n[:2] == "f_" else n

    def say(self, at):
        op, args = self.steps[at]
        return f"`{op} {re.sub(r' <.*>', '', args)}`".replace(" `", "`") + f" at {at:#x}"

    def stops(self, at):
        return any(n in ("stops", "stops_") for n in self.names.get(at, ()))

    def entry(self, at):
        return at in self.outside or at in self.names or at not in self.steps

    def lost(self, at):
        """Is this a place that nothing comes back from? While that is being found out, the answer is no."""
        if at in self.outside:
            return self.outside[at] in GONE
        if at not in self.known:
            self.known[at] = self.stops(at)
            if not self.known[at]:
                self.known[at] = not self.function(at).back
        return self.known[at]

    def ends(self, at):
        """Is there nothing in this place but the way to `stops`? Clang puts that apart, as NAME.cold.1. A function of the author's is a call, whatever it does."""
        if at in self.outside:
            return self.outside[at] in GONE
        if self.stops(at):
            return True
        f = self.function(at)
        return all(".cold" in n or n[:9] == "OUTLINED_" for n in self.names.get(at, ())) and not f.calls and not f.rings(f.next) and all(x != at and self.ends(x) for x in f.ways.values())

    @lru_cache(None)
    def function(self, at):
        return Function(self, at)


class Function:
    """What can run after `start` in this function: `next` has where each instruction may go on. `calls` are what it calls and comes back from, `ways` what it goes on in, `halts` where it stops the program."""

    def __init__(self, code, start):
        self.code, self.start, self.next, self.calls, self.ways, self.halts, self.back, self.table, self.came = code, start, {}, {}, {}, [], False, None, {start: None}
        mine = [n + "." for n in code.names.get(start, ())]
        todo = [start]
        while todo:
            at = todo.pop()
            if at in self.next:
                continue
            if at not in code.steps:
                raise No(f"it goes to {at:#x}, and there are no instructions")
            op, args = code.steps[at]
            m, on = AT.search(args), []
            to, falls = int(m[1], 16) if m and op not in READS else None, True
            if op in ENDS:
                self.back, falls = True, False
            elif op in TRAPS or op == ".long" or "unknown" in op:
                self.halts.append(at)
                falls = False
            elif op in TABLES or op[:3] == "jmp" and to is None:
                if code.pointers and self.hands() or not any(n[:2] == "f_" and n.split(".")[0] in code.ours for n in code.names.get(start, ())) or not self.tabled(at, args):
                    raise No(f"{code.say(at)} goes to a place that nobody can tell")
                self.table, falls = self.table or at, False      # a `match`, whose arms are all in here
                on = self.whole()
            elif op in FAR or op in CALLS and to is None:
                self.calls[at] = None
            elif op in CALLS:
                if code.stops(to):
                    self.halts.append(at)
                    falls = False
                elif code.lost(to):
                    falls = False
                    self.ways[at] = to
                else:
                    self.calls[at] = to
            elif to is not None:
                falls = op not in ("b", "jmp", "jmpq")
                if code.stops(to):
                    self.halts.append(at)
                elif to != start and code.entry(to) and not any(n.startswith(tuple(mine)) for n in code.names.get(to, ()) if mine):
                    self.ways[at] = to
                    self.back |= not code.lost(to)
                else:
                    on = [to]
            if falls:
                after = code.after.get(at)
                if after is None or after != start and after in code.names:
                    raise No(f"it runs on into {code.name(after) if after else 'nothing'} after {code.say(at)}")
                on = [after, *on]
            self.next[at] = on
            for x in on:
                self.came.setdefault(x, at)
            todo += on

    def hands(self):
        """Is there anything in here of `at once`, which gives places of functions to others? Then a jump by a register may go to one of them."""
        for at in self.whole():
            op, args = self.code.steps[at]
            m = AT.search(args)
            names = (self.code.outside.get(int(m[1], 16), ""), *self.code.names.get(int(m[1], 16), ())) if m else ()
            if op in FAR or any(("once" in n or "hand" in n) and n[:2] != "f_" or n[:7] == "pthread" for n in names):
                return True
        return False

    def tabled(self, at, args):
        """Does this jump go to an arm of a `match`? Then its place was added to where a table lies, or it comes from a list of places that belongs to this function. What was loaded from elsewhere may be any function."""
        if args[:1] in "{0123456789":                       # WebAssembly says so itself
            return True
        lists, register = any(n in self.code.lists for n in self.code.names.get(self.start, ())), args.lstrip("*")
        if register[:1] not in "%x":
            return lists and bool(LISTED.fullmatch(register))
        for _ in range(FAR_BACK):
            at = self.code.before.get(at)
            if at is None or at < self.start:
                return False
            op, args = self.code.steps[at]
            parts = args.split(", ")
            if register == (parts[-1] if register[:1] == "%" else parts[0]):
                return op[:3] == "add" and self.loaded(at, {x.lstrip("%xw") for x in (parts if register[:1] == "%" else parts[1:3])}) or lists and op in ("ldr", "movq") and bool(LISTED.search(args))
        return False

    def loaded(self, at, registers):
        """Does one of these come from memory just before? What an arm of a `match` is away from its table is read there, and other sums may lead anywhere."""
        for _ in range(FAR_BACK):
            at = self.code.before.get(at)
            if at is None or at < self.start:
                return False
            op, args = self.code.steps[at]
            parts = args.split(", ")
            if (parts[-1] if args.count("%") else parts[0]).lstrip("%xw") in registers and (op in ("ldrsw", "ldrb", "ldrh") or op[:4] in ("movs", "movz") and "(" in args):
                return True
        return False

    def whole(self):
        """All instructions up to the next function, without what only fills up the room before it, or is a table there: on Arm64, `udf` is a small number."""
        out, at = [], self.start
        while at is not None and (at == self.start or at not in self.code.names):
            out.append(at)
            at = self.code.after.get(at)
        while self.code.steps[out[-1]][0][:3] in ("nop", "int", "udf") or self.code.steps[out[-1]] == ("xchg", "%ax, %ax"):      # whoever gets there from an instruction still finds it
            out.pop()
        return out

    def rings(self, nodes, without=None):
        """The loops among these instructions, each as all that is in it: what can come back to itself. Tarjan's way, without calling itself."""
        low, number, stack, on, out = {}, {}, [], set(), []
        for first in nodes:
            if first in number or first == without:
                continue
            todo = [(first, iter(self.next[first]))]
            number[first] = low[first] = len(number)
            stack.append(first), on.add(first)
            while todo:
                at, more = todo[-1]
                for x in more:
                    if x == without or x not in nodes:
                        continue
                    if x not in number:
                        number[x] = low[x] = len(number)
                        stack.append(x), on.add(x)
                        todo.append((x, iter(self.next[x])))
                        break
                    if x in on:
                        low[at] = min(low[at], number[x])
                else:
                    todo.pop()
                    if todo:
                        low[todo[-1][0]] = min(low[todo[-1][0]], low[at])
                    if low[at] == number[at]:
                        ring = set()
                        while not ring or x != at:
                            x = stack.pop()
                            on.discard(x), ring.add(x)
                        if len(ring) > 1 or at in self.next[at] and at != without:
                            out.append(ring)
        return out

    def most(self, nodes, start, ends):
        """The longest way from `start` through these, which have no loop, to where `ends` says yes. What is called on the way counts."""
        far, todo = {}, [(start, False)]
        while todo:
            at, after = todo.pop()
            if after:
                on = [far[x] for x in self.next[at] if x in nodes and far.get(x) is not None and x != start]
                more = self.cost(at) if on or ends(at) else 0
                on = max([0, *on]) if on or ends(at) else None
                far[at] = None if on is None else 1 + (max(more, on) if at in self.ways and self.next[at] else more + on)      # who goes on elsewhere only sometimes does one or the other
            elif at not in far:
                far[at] = None
                todo += [(at, True), *((x, False) for x in self.next[at] if x in nodes and x not in far and x != start)]
        return far[start]

    def cost(self, at):
        """How many instructions run in what is called here."""
        to = self.calls.get(at, self.ways.get(at, 0))
        if to == 0:
            return 0
        if to is None or to in self.code.outside:
            raise No(f"in a turn {self.code.say(at)} calls {self.code.name(to) if to else 'what a register says'}, and nobody can tell how much that is")
        if self.code.lost(to):
            return 0
        f = self.code.function(to)
        if f.rings(f.next) or f.table:
            raise No(f"in a turn {self.code.say(at)} calls {self.code.name(to)}, which has a loop of its own or a jump by a table")
        return f.most(f.next, to, lambda x: not f.next[x] or x in f.ways) or 0

    def turn(self, ring):
        """The most instructions from where this loop is entered until it is there again. If there are several such places, that has to hold for each."""
        doors, got = sorted({x for at, on in self.next.items() if at not in ring for x in on if x in ring} | {self.start} & ring), []
        for at in doors:
            if self.rings(ring, at):                        # some way in there never comes by, so it can take any number of turns before
                raise No(f"there is a loop around another loop, from {self.code.say(min(ring))} to {self.code.say(max(ring))}, so a turn of the outer one has no most. Give the inner one a function of its own")
            got.append((self.most(ring, at, lambda x: at in self.next[x]), at))
        return max(got)

    def under(self):
        """This function and all that it calls or goes on in, and which calls lead out of the library."""
        seen, out, todo = {self.start: self}, [], [self]
        while todo:
            f = todo.pop()
            for at, to in {**f.calls, **f.ways}.items():
                if to is None or to in self.code.outside:
                    out.append((f, at, to))
                elif to not in seen:
                    seen[to] = self.code.function(to)
                    todo.append(seen[to])
        return list(seen.values()), out

    # The three promises. Each says what is wrong, or nothing.
    def check(self, _, why):
        every, out = self.under()
        f, at = next(((f, f.halts[0]) for f in every if f.halts), (None, None))
        if f:
            way, x, before = [at], at, {y: x for x, on in f.next.items() if len(on) == 1 for y in on}
            while (x := before.get(x) if f.table is not None and f.came[x] == f.table else f.came[x]) is not None and not (len(f.next[x]) > 1 or f.code.steps[x][0] in CALLS):       # the jump that leads there
                way.append(x)
            where = f" in {f.code.name(f.start)}" * (f is not self)
            return f"there is one: {why(f.code, way[::-1])}. Look at {f.code.say(x if x is not None else at)}{where}"
        for f, at, to in out:
            if to is None:
                raise No(f"{self.code.say(at)} calls what a register says, and nobody can tell what that is")
            if to in self.code.outside and self.code.outside[to] not in QUIET:
                name = self.code.outside[to]
                if name in GONE:
                    return f"there is one: `{name}` ends the program. Look at {self.code.say(at)} in {self.code.name(f.start)}"
                raise No(f"{self.code.say(at)} calls {name}, which isn't in this library")

    def call(self, *_):
        for at, to in self.calls.items():
            return f"it calls {self.code.name(to) if to else 'what a register says'}: {self.code.say(at)}"
        for at, to in self.ways.items():
            if self.code.lost(to) and not self.code.ends(to):
                return f"it calls {self.code.name(to)}, and it doesn't matter that nobody comes back from there: {self.code.say(at)}"
            if not self.code.lost(to):
                return f"it goes on in {self.code.name(to)}, which is a call in its place: {self.code.say(at)}"

    def turns(self, most, _):
        every, out = self.under()
        for f, at, to in out:
            if to is None or not self.code.lost(to):
                raise No(f"{self.code.say(at)} calls {self.code.name(to) if to else 'what a register says'}, and whether a loop is in there, nobody can tell")
        loops = [(f, ring) for f in every for ring in f.rings(f.next)]
        if any(at in self.code.many for f in every for at in f.next):
            raise No(f"{self.code.say(next(at for f in every for at in f.next if at in self.code.many))} is a loop in one instruction")
        if any(f.table for f in every):
            raise No("a jump by a table may go anywhere")
        calls = {f.start: {to for to in (*f.calls.values(), *f.ways.values()) if to not in self.code.outside} for f in every}
        while quiet := [x for x, on in calls.items() if not on & calls.keys()]:
            for x in quiet:
                del calls[x]
        for x in sorted(calls):
            again = set(calls[x])
            while more := {z for y in again & calls.keys() for z in calls[y]} - again:
                again |= more
            if x in again:
                raise No(f"{self.code.name(x)} calls itself, and that is a loop, too, which nobody can count")
        if not loops and "." not in self.code.name(self.start):
            raise No("there is no loop left in its machine code")
        n, at, f = max(((*f.turn(ring), f) for f, ring in loops), key=lambda x: x[0], default=(0, 0, self))
        if n > most:
            return f"a turn has {n} instructions, from {self.code.say(at)} on" + f" in {self.code.name(f.start)}" * (f is not self)


def reason(g, units):
    """What a check is for, if the number that `stops` is given says it. `units` has the places of each C file, if there are several."""
    def why(code, way):
        said, to = number(code, way), AT.search(code.steps[way[-1]][1])
        if said is not None and units and to:               # it counts from where a declaration begins, and the `stops` of that C file says which file it is
            starts = units.get(number(code, sorted(code.function(int(to[1], 16)).next)), [])
            said = starts[said >> 14 & 1023] + (said & 16383) + (said >> 24 << 24) if (said >> 14 & 1023) < len(starts) else None
        if said is None or said >> 24 >= BOTH + 28 or (said >> 16 & 255) >= len(g.files):
            return "a check"
        return f"{why_of(said >> 24)}, {g.where(said & 0xffffff)}"
    return why


def number(code, way):
    """The word that is given to what these instructions call."""
    got = None
    for at in way:
        op, args = code.steps[at]
        if m := re.match(r"w0, #(-?\w+)$|\$(-?\w+), %edi$", args):
            if op in ("mov", "movl", "orr"):
                got = int(m[1] or m[2], 0) & 0xffffffff
        elif (m := re.match(r"w0, #(\w+), lsl #16$", args)) and op == "movk" and got is not None:
            got = got & 0xffff | int(m[1], 0) << 16
        elif op == "xorl" and args == "%edi, %edi":
            got = 0
        elif op == "i32.const":
            got = int(args) & 0xffffffff
    return got


def heads(g, text):
    """The functions that promise something in this C, one text or the units of a library: their names there, and the line and the promises of each."""
    if isinstance(text, str):
        found = [(m, g.made[m[5]]["at"]) for m in HEAD.finditer(text)]
    else:
        ships = [text[0].parts.functions[n] for u in text for n, how in u.pieces if how == "mine" and n in text[0].parts.functions]
        found = [(HEAD.match(x["head"]), x["at"]) for x in ships if x["head"].startswith("ALONE")]
    return {m[5]: (at + int(m[1]), int(m[2]), int(m[3]), int(m[4])) for m, at in found}


def theirs(files):
    """What the C files beside a program call `f_…`, also in what they include and by their macros. None if nobody can tell."""
    out = set()
    for p in files:
        seen = sp.run(["clang", "-E", "-P", str(p)], capture_output=True, text=True, errors="replace")
        if seen.returncode:
            return None
        out |= set(re.findall(r"\bf_\w+", seen.stdout))
    return out


def broken(g, text, path, versions=1, others=()):
    """What is wrong with the promises in this library, a line for each. `text` is its C, or its units, and `others` are the C files that go with it."""
    from generic import plainly, said
    from program import promise
    made, copies, L = heads(g, text), g.all_copies(), []
    there = {copies.get(n[2:], (n[2:],))[0] for n in made} | {copies.get(n[2:], (n[2:],))[0] for n in (g.gone if isinstance(text, str) else text[0].parts.to)}      # `gone`: see fold.py
    for d in g.alone():
        if d[2] not in there and any(promise(plainly(d))[1:4]):
            L.append(f"{g.where(d[1])}: {said(d[2])} promises something of its machine code, and {'it is for many types, but nothing here uses it for one' if d[0] == 'anyfn' else 'there is none in this library'}")
    if not made:
        return L
    if path.suffix == ".c":
        return L                                            # nobody can look at that in C, and `promised` in laser.py says so
    try:
        code = Code(path)
        same = theirs(others)                               # one that is called like ours may be meant, so neither is taken for ours
        code.ours = set() if same is None else (set(re.findall(r"\bf_\w+", text)) if isinstance(text, str) else set(text[0].parts.functions)) - same      # a C file beside the program may call something of its own `f_…`, too
    except No as e:
        return [f"{g.where(at)}: {said(n[2:])} promises something of its machine code, but {e}" for n, (at, *_) in made.items()]
    why = reason(g, {u.number: list(u.starts) for u in text if u.number} if not isinstance(text, str) else {})
    for n, (at, *what) in made.items():
        mine = code.places.get(n, [])
        every = [*mine, *(p for m, ps in code.places.items() if m.startswith(n + ".") and not re.search(r"\.cold\b", m) for p in ps)]
        for much, look, words in zip(what, (Function.check, Function.call, Function.turns), ("no check", "no call", f"{what[2]} a turn")):
            if not much:
                continue
            try:
                if len(mine) != versions:
                    raise No(f"it is in the library {len(mine)} times, and there should be {versions}")
                bad = next((x for p in every if (x := look(code.function(p), much, why))), None)
                bad = bad and f"{said(n[2:])} ships {words}, but {bad}"
            except No as e:
                bad = f"{said(n[2:])} ships {words}, and that can't be looked at: {e}"
            if bad:
                L.append(f"{g.where(at)}: {bad}")
    return L
