"""Instructions of Arm64 in the place of a block, from the author's text to the words that the checker reads: LLP 0068.010.

    fast NAME TURNS [* MOST] arm64:         so many turns are a block, and at most MOST blocks run between `enter` and `leave`
        enter:                              once, before the first block
        keep a.16b <= done                  what is so before and after each block. `done` is how many there were
        ldr v0.q, [text, i]                 the block, in the order in which it runs
        cbnz m.x, hit
        leave:                              once, after the last block, and when one gives up
        hit:                                a way out, that ends in `return m.w`

Nothing in here has to be trusted. This file chooses registers, adds what counts the blocks, and lets clang assemble all of it. Then Lean reads the words, and what it reads is what
it judges and prints (`blocks/Blocks/Machine.lean`). `missing` looks for those words in the finished library."""
import platform
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

from lower import BITS, Beyond
from naming import NOTHING
from syntax import Wrong

BASE, VECTORS = 1000000, 31                                 # as in `blocks/Blocks/Arm.lean`
MOST = 1 << 40
HERE = sys.platform == "darwin" and platform.machine() == "arm64"
SCALAR = "bhsdq"
FREE_X = [*range(9, 18), *range(0, 9), *range(19, 29)]      # those first that nobody has to save
FREE_V = [*range(0, 8), *range(16, 32), *range(8, 16)]
CONDITIONS = set("eq ne cs hs cc lo mi pl vs vc hi ls ge lt gt le al nv".split())
WORDS = CONDITIONS | set("lsl lsr asr ror msl uxtb uxth uxtw uxtx sxtb sxth sxtw sxtx xzr wzr sp wsp".split())
READS = re.compile(r"(b\.|adc|sbc|ngc|cs|cinc|cinv|cneg|ccm)")   # these look at the flags
SETS = re.compile(r"(cmp|cmn|tst|adds|subs|negs|ands|bics|adcs|sbcs|ngcs|ccm)")
NAME = re.compile(r"'(?:\\.|[^\\'])'|(?<![\w.#])([A-Za-z_]\w*)(?:\.(\w+))?")


class No(Exception):
    """What is wrong, and in which line."""

    def __init__(self, at, what):
        self.at, self.what = at, what


def char(s):
    return {"\\n": 10, "\\t": 9, "\\r": 13, "\\0": 0, "\\\\": 92, "\\'": 39, '\\"': 34}.get(s[1:-1], ord(s[-2])) if len(s) == 3 or s[1] == "\\" else ord(s[1:-1])


class Block:
    """What the author wrote for one loop. `core` is this loop in the core, and there the pieces and variables have their numbers."""

    def __init__(self, d, core, consts, own):
        _, self.at, self.name, self.k, self.most, raw, line = d
        self.core, self.consts, self.i = core, consts, core.loop[2]      # `i` is the turn, by its name inside
        self.most = self.most or MOST
        self.parts, self.keeps = {"enter": [], "": [], "leave": []}, []
        self.regs, self.kinds, self.moved = {}, {}, set()   # the register of each name, and whether it is a vector
        self.read(raw, line)
        self.inside(own)
        taken = {(m[1] == "v" or m[1] in SCALAR, int(m[2])) for _, _, args in self.every() for m in re.finditer(r"(?<![\w.])([xwvbhsdq])(\d+)\b", args)}
        self.free = [r for r in FREE_X if (False, r) not in taken], [r for r in FREE_V if (True, r) not in taken]
        self.lay()

    def inside(self, own):
        """The names of the loop, and of numbers, as they are inside: see naming.py. The instructions say them as they were written."""
        core = self.core
        mine = {w: n for w, n in own.items() if (n in core.pieces or n in core.outer or n == self.i) and w not in WORDS and w != "out" and w not in self.ways}
        if own:
            put = lambda s: re.sub(r"'(?:\\.|[^\\'])'|(?<![\w.#])(#?)([A-Za-z_]\w*)", lambda m: m[1] + (own if m[1] else mine).get(m[2], m[2]) if m[2] else m[0], s)
            self.parts = {n: [(at, op, put(args)) for at, op, args in l] for n, l in self.parts.items()}
            self.keeps = [(at, put(s)) for at, s in self.keeps]

    def every(self):
        return [x for l in self.parts.values() for x in l]

    def read(self, raw, line):
        part = None
        for n, s in enumerate(raw.split("\n")):
            at = line + n
            s = re.sub(r"('(?:\\.|[^\\'])')|\s*//.*", lambda m: m[1] or "", s)
            deep, s = len(s) - len(s.lstrip("\t")), s.strip()
            if not s:
                continue
            if deep == 1:
                part = None
                if m := re.fullmatch(r"(\w+):", s):
                    part = m[1]
                    if part not in ("enter", "leave"):
                        if part in self.parts or part == "out":
                            raise No(at, f"there are two ways out called {part}" if part != "out" else "`out` gives up, so no other way out can be called that")
                        self.parts[part] = []
                    continue
                if s.startswith("keep "):
                    self.keeps += [(at, x) for x in re.split(r"\band\b", s[5:])]
                    continue
            elif deep != 2 or part is None:
                raise No(at, "an instruction stands one tab in, or two if it belongs to `enter:`, `leave:` or a way out")
            op, _, args = s.partition(" ")
            self.parts[part or ""].append((at, op, args.strip()))
        self.ways = [n for n in self.parts if n not in ("enter", "", "leave")]
        for n in self.ways:
            if not self.parts[n] or self.parts[n][-1][1] != "return":
                raise No(self.parts[n][-1][0] if self.parts[n] else self.at, f"the way out `{n}` has to end with return")
        for at, op, _ in self.every():
            if op == "return" and not any(self.parts[n] and self.parts[n][-1][0] == at for n in self.ways):
                raise No(at, "return belongs at the end of a way out")

    # Registers
    def give(self, name, vector, at):
        if name in self.regs:
            if self.kinds[name] != vector:
                raise No(at, f"{name} is a vector in one place and not in another")
            return self.regs[name]
        free = self.free[vector]
        if not free:
            raise No(at, f"there are more names than registers: {', '.join(n for n, v in self.kinds.items() if v == vector and '#' not in n)}")
        self.regs[name], self.kinds[name] = free.pop(0), vector
        return self.regs[name]

    def register(self, at, name, kind, after=""):
        """What the assembler calls it."""
        if m := re.fullmatch(r"([xwvbhsdq])(\d+)", name):
            r, vector = int(m[2]), m[1] not in "xw"
            if not kind:
                return name
            if m[1] != "v":
                raise No(at, f"{name} is a register of the machine and says already which part of it, so give this another name")
        elif name in self.core.pieces or name == self.i:
            if kind and not (name == self.i and kind in "wx"):
                raise No(at, f"{name} is an address, so it stands alone")
            r, vector, kind = self.give(name, False, at), False, kind or "x"
        elif not kind:
            raise No(at, f"what is `{name}`? A register needs to say which part of it: {name}.w, {name}.x, {name}.16b, …")
        else:
            vector = kind not in ("w", "x")
            if name in self.core.outer and vector:
                raise No(at, f"{name} is a variable of the loop, and those are in {name}.w or {name}.x")
            r = self.give(name, vector, at)
        if kind in ("w", "x"):
            return f"{kind}{r}"
        if after == "[" or re.fullmatch(r"\d+[bhsd]", kind):
            return f"v{r}.{kind}"
        if kind in SCALAR:
            return f"{kind}{r}"
        raise No(at, f"a register has no part .{kind}")

    def words(self, at, op, args, part):
        """One instruction as the assembler wants it."""
        label = None
        if op.startswith("b.") or op in ("b", "cbz", "cbnz", "tbz", "tbnz"):
            args, _, label = args.rpartition(",") if "," in args else ("", "", args)
            label = label.strip()
            if label != "out" and (label not in self.ways or part):
                raise No(at, f"there is no way out called {label}" if not part else "a jump from here can only go to `out`")
        # The start of a piece with `i` in the brackets, or the address of its element `i`.
        def start(m):
            n = m[1]
            if n not in self.core.pieces:
                return m[0]
            size = self.core.bits(self.core.pieces[n][1]) // 8
            shift = f", lsl #{size.bit_length() - 1}" if size > 1 and m[3] != "," else m[3]
            return f"[x{self.give(n + '#', False, at)}, {self.i}{shift if m[3] == ',' else shift + ']' if size > 1 else ']'}"
        args = re.sub(rf"\[\s*(\w+)\s*,\s*({re.escape(self.i)})\s*([,\]])", start, args)
        first = args.split(",")[0].strip()

        def one(m):
            if m[0][0] == "'":
                return str(char(m[0]))
            if not m[2] and (m[1] in WORDS or op.startswith("prf") and m[1] == first):
                return m[0]
            if m[1] in self.core.pieces and (re.search(r"\[\s*$", args[:m.start()]) and re.match(r"\s*\]\s*,", args[m.end():]) or args.endswith("!") or m[1] == first) or m[1] == self.i and first == self.i:
                self.moved.add(m[1])
            return self.register(at, m[1], m[2], args[m.end():m.end() + 1])
        args = re.sub(r"#([A-Za-z_]\w*)", lambda m: f"#{self.consts(m[1])}" if self.consts(m[1]) is not None else m[0], args)
        args = NAME.sub(one, args)
        return f"{op} {args}{', ' * bool(args) if label else ''}{f'L_{label}' if label else ''}".strip()

    def lay(self):
        """All of the text, in the order that `Machine.lean` wants."""
        left, how = self.give("left#", False, self.at), self.give("how#", False, self.at)
        line = {p: [(at, self.words(at, op, args, p)) for at, op, args in l if op != "return"] for p, l in self.parts.items()}
        # What a way out returns goes into one register for all of them.
        ends = {n: self.parts[n][-1] for n in self.ways}
        back = {n: NAME.sub(lambda m: self.register(at, m[1], m[2]), v) for n, (at, _, v) in ends.items()}
        same = set(back.values())
        inputs = {self.regs[n] for n in self.regs if n in self.core.outer or n in self.core.pieces or n == self.i or "#" in n}
        only = re.fullmatch(r"[wx](\d+)", next(iter(same))) if len(same) == 1 else None
        if only and int(only[1]) not in inputs and int(only[1]) < 29 and only[1] != "18":
            self.val = int(only[1])
        else:
            self.val = self.give("val#", False, self.at)
            for n, v in back.items():
                if v and not re.fullmatch(r"[wx]\d+|#?\d+|0x[0-9a-f]+", v):
                    raise No(ends[n][0], f"it returns a word, from a .w or .x")
                line[n].append((ends[n][0], f"mov {'w' if v[:1] == 'w' else 'x'}{self.val}, {v if v[:1] in ('w', 'x') else '#' + (v or '0').lstrip('#')}"))
        for n, (_, t) in self.core.pieces.items():
            if n in self.regs and n not in self.moved:      # nobody has moved the address, so that is added
                size = self.k * self.core.bits(t) // 8
                line[""] += [(self.at, f"add x{self.regs[n]}, x{self.regs[n]}, #{part}{', lsl #12' * (part is not size and shift)}") for part, shift in ((size & 4095, 0), (size >> 12, 1)) if part]
        if self.i in self.regs and self.i not in self.moved:
            line[""].append((self.at, f"add x{self.regs[self.i]}, x{self.regs[self.i]}, #{self.k}"))
        flags = any(reads(self.parts[p]) for p in ("", "leave"))
        body = [*line["enter"], ("L_top",), *line[""],
                *([(self.at, f"sub x{left}, x{left}, #1"), (self.at, f"cbnz x{left}, L_top")] if flags else [(self.at, f"subs x{left}, x{left}, #1"), (self.at, "b.ne L_top")]),
                ("L_out",), *line["leave"], (self.at, "b L_end")]
        for n in self.ways:
            body += [(f"L_{n}",), *line[n], (self.at, f"mov w{how}, #1"), (self.at, "b L_end")]
        body += [("L_refuse",), (self.at, f"mov w{how}, #2"), ("L_end",)]
        first = len(line["enter"])
        body[:first] = [(at, re.sub(r"\bL_out\b", "L_refuse", s)) for at, s in body[:first]]
        self.lines = body
        self.sizes = first, len(line[""]), len(line["leave"]), [len(line[n]) for n in self.ways]
        self.words_ = assemble(body)
        kinds = {"left#": "left", "how#": "how"}
        self.given = [(r, kinds[n]) for n, r in self.regs.items() if n in kinds] + [(self.val, "val")]
        self.given += [(self.regs[n], f"var {k}") for n, (k, _) in self.core.outer.items() if n in self.regs]
        self.given += [(self.regs[n], f"ptr {k}") for n, (k, _) in self.core.pieces.items() if n in self.regs]
        self.given += [(self.regs[n + "#"], f"start {k}") for n, (k, _) in self.core.pieces.items() if n + "#" in self.regs]
        self.given += [(self.regs[self.i], "idx")] if self.i in self.regs else []

    # What the author says of the registers
    def term(self, at, s):
        """An expression of numbers, `done` and registers, as `(lanes, text)` with 64 bits in each."""
        s = s.strip()
        depth = 0
        for ops in ("+-", "*"):
            for j in range(len(s) - 1, 0, -1):
                depth += (s[j] == ")") - (s[j] == "(")
                if depth == 0 and s[j] in ops:
                    (n, a), (m, b) = self.term(at, s[:j]), self.term(at, s[j + 1:])
                    return max(n, m), f"{ {'+': 'add', '-': 'sub', '*': 'mul'}[s[j]]} {spread(a, n, m)} {spread(b, m, n)}"
        if s[:1] == "(" and s[-1:] == ")":
            return self.term(at, s[1:-1])
        if re.fullmatch(r"\d[\d_]*|0x[0-9a-fA-F_]+", s):
            return 1, f"lit 64 {int(s, 0)}"
        if s == "done":
            return 1, f"cut 0 64 tmp {BASE + 67}"
        m = NAME.fullmatch(s)
        r = m and m[1] and re.fullmatch(r"([wx])(\d+)|([bhsd])(\d+)|v(\d+)\.(\d+)([bhsd])", self.register(at, m[1], m[2]))
        if not r:
            raise No(at, f"keep knows registers, numbers and `done`, but not `{s}`")
        if r[1]:
            return 1, f"cut 0 64 cut 0 {32 if r[1] == 'w' else 64} tmp {BASE + int(r[2])}"
        size = "bhsd".index(r[3] or r[7])
        return int(r[6] or 1), f"cut 0 64 {'join ' * size}tmp {BASE + VECTORS + int(r[4] or r[5])}"

    def kept(self):
        out = []
        for at, s in self.keeps:
            m = re.fullmatch(r"(.*?)(<=|>=|==|!=|<|>)(.*)", s.strip())
            if not m:
                raise No(at, "keep needs a comparison")
            (n, a), (k, b) = self.term(at, m[1]), self.term(at, m[3])
            a, b, no = spread(a, n, k), spread(b, k, n), "xor lit 1 1 "
            out.append(f"{max(n, k)} " + {"<": f"lt {a} {b}", ">": f"lt {b} {a}", "<=": f"{no}lt {b} {a}", ">=": f"{no}lt {a} {b}", "==": f"eq {a} {b}", "!=": f"{no}eq {a} {b}"}[m[2]])
        return out

    def text(self):
        keep, (enter, block, leave, ways) = self.kept(), self.sizes
        still = not any(s[0] in ("set", "store") for s in self.core.body)
        return (f"arm {self.k} {self.most}\nin {len(self.given)} {' '.join(f'{r} {k}' for r, k in self.given)}\ncode {enter} {block} {leave} {len(ways)} {' '.join(map(str, ways))}\n"
                f"words {len(self.words_)} {' '.join(map(str, self.words_))}\nkeep {len(keep)}\n" + "".join(k + "\n" for k in keep) + f"early {int(still)}\n")

    def named(self, say):
        """What the checker says, with the author's names and where that is."""
        names = {VECTORS * v + self.regs[n]: n for n, v in self.kinds.items()}
        say = re.sub(r"\bregister (\d+)", lambda m: names.get(int(m[1]), f"x{m[1]}" if int(m[1]) < 31 else f"v{int(m[1]) - 31}"), say)
        say = re.sub(r"\bkeep (\d+) is", lambda m: f"`keep {self.keeps[int(m[1])][1].strip()}` is", say)
        say = re.sub(r"\bx(\d+)\b", lambda m: names.get(int(m[1]), m[0]).rstrip("#"), say)
        say = re.sub(r"^not read: (uncaught exception: )?", "", say)
        if m := re.match(r"(\d+): (.*)", say):              # about one word
            at, s = [x for x in self.lines if len(x) == 2][int(m[1])]
            return at, f"{s}: {m[2]}"
        return self.at, say


def spread(s, n, m):
    """A number is the same in every lane."""
    return s if n >= m or s.startswith("lit ") else f"mix 1 {m} {'0 ' * m}{s} {s}"


def reads(l):
    """Does this look at flags that it hasn't set?"""
    for _, op, _ in l:
        if READS.match(op):
            return True
        if SETS.match(op):
            return False
    return False


def assemble(lines):
    """The words of these instructions. `lines` has each with its place in the source, and labels alone."""
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        s, o = Path(d, "a.s"), Path(d, "a.o")
        s.write_text("\t.text\n" + "".join(f"\t{x[1]}\n" if len(x) == 2 else f"{x[0]}:\n" for x in lines))
        done = sp.run(["clang", "-c", "-arch", "arm64", "-mcpu=apple-m1", s, "-o", o], capture_output=True, text=True)
        if done.returncode:
            m = re.search(r"a\.s:(\d+):\d+: error: (.*)", done.stderr)
            x = lines[int(m[1]) - 2] if m else (0, "")
            raise No(x[0], f"{x[1]}: {m[2]}" if m else done.stderr[:300])
        words = contents(o)
    if len(words) != sum(len(x) == 2 for x in lines):
        raise No(lines[0][0] if len(lines[0]) == 2 else 0, "one of these lines is not one instruction")
    return words


def contents(path):
    """The words of the code in a file, as another tool reads them."""
    said = sp.run(["otool", "-X", "-t", path], capture_output=True, text=True, check=True).stdout
    return [int(w, 16) for l in said.splitlines() if l[:1] in "0123456789abcdef" for w in l.split()[1:] if len(w) == 8]


def missing(blocks, path):
    """Those of these whose code in the finished library is not what was judged, word for word. `blocks` has names of functions, and for each its machine codes by their names in C. There may be
    several copies of one. Each has a label in front, and there every word has to be right."""
    here = [l.split() for l in sp.run(["nm", "-n", path], capture_output=True, text=True, check=True).stdout.splitlines()]
    said = sp.run(["otool", "-X", "-t", path], capture_output=True, text=True, check=True).stdout
    code, first = contents(path), next(int(l.split()[0], 16) for l in said.splitlines() if re.match(r"[0-9a-f]{16}\s", l))
    bad = []
    for name, codes in blocks.items():
        for label, words in codes.items():
            places = [(int(l[0], 16) - first) // 4 for l in here if len(l) == 3 and re.fullmatch(rf"_asm_{label}\.\d+", l[2])]
            if not places or any(p < 0 or code[p:p + len(words)] != words for p in places):
                bad.append(name)
    return sorted(set(bad))


def judged(g, name, blocks, ask):
    """The loop in `name` with its instructions, and with these blocks for what they leave over: `(core, C)` after a yes, and what there is to say. What is not proved is left out, and the
    others are asked again."""
    from lower import Program as Core
    todo, said = sorted(g.asm[name], key=lambda d: -d[3]), []
    if not HERE:
        return None, []                                     # another processor gets the plain loop, or other blocks
    if len({d[3] for d in todo}) < len(todo):
        return None, [(todo[0][1], "two blocks of instructions have the same size, so it ships without any")]
    without = "it ships without these instructions"
    while todo:
        try:
            core = Core(g, g.decls[name], blocks)
            if core.first:
                raise Beyond("instructions for a loop that looks back")
            whole = core.text()                             # which finds a list that it can't describe
        except Beyond as e:
            return None, [*said, (todo[0][1], f"{without}: the core has no place for {e}")]
        except (Wrong, LookupError, TypeError, ValueError, AttributeError) as e:      # as in `proved` in judge.py
            return None, [*said, (todo[0][1], f"{without}: there is a mistake in the loop, or in the compiler: {e!r}")]
        made, texts = {}, {}
        for d in todo:
            try:
                b = Block(d, core, lambda n: number(g, n), own(g, d[1]))
                texts[d[3]] = b.text()                      # which finds more that is wrong
                made[d[3]] = b
            except No as e:
                said.append((e.at, f"{without}: {e.what}"))
        todo = [d for d in todo if d[3] in made]
        if not todo:
            break
        say, _, c = ask(whole + "".join(texts.values()), name=f"loop_{name}")
        if c:
            g.code[name] = {f"more{j}_loop_{name}" if j else f"loop_{name}": b.words_ for j, b in enumerate(made.values())}
            return (core, c), said
        m = re.search(r"\barm64 (\d+): ", say)
        if m:
            b = made[int(m[1])]
            at, why = b.named(core.named(say.replace(m[0], "")))
            said.append((at, f"{without}: {why}"))
            todo = [d for d in todo if d[3] != int(m[1])]
        elif blocks:                                        # one of the others is wrong, and `proved` in laser.py says so as well
            blocks = []
        else:
            return None, [*said, (todo[0][1], f"{without}: {say}")]
    return None, said


def own(g, at):
    """What the words of the file around `at` are called inside."""
    return g.views.get(g.first[at >> 16], NOTHING).own


def number(g, n):
    d = g.decls.get(n, " ")
    return g.const(d[4], want=d[3]) if d[0] == "const" else None
