"""The machine code that ships, beside the lines of R that it comes from, and how often each part of it ran. It reads the
assembly text that Clang writes for Arm64, where each instruction says which line it is for, through which calls it got
there, and which loop it is in."""
import re
from collections import Counter

from generic import said
from names import BOTH, why

BEGIN = re.compile(r"\s*(?:(LBB\w+):|; %bb\.\w+:)(.*)")          # a block of code that is run from its start to its end
STEP = re.compile(r"\t([a-z][\w.]*)(?:\s+([^;]*?))?\s*(?:;.*)?$")
VECTOR = re.compile(r"\.\d*[bhsd]\b|\b[qv]\d+\b")
KEPT = re.compile(r"\b(?:x19|x2[0-8]|d[89]|d1[0-5])\b")       # what a function has to give back as it was, so it saves them before it uses them
BYTES = "surrogateescape"                                    # Clang writes the bytes of some constants into a comment as they are


def marked(lines):
    """C where every line knows its line of R. One without a mark of its own goes with the one before it."""
    mark, out = "", []
    for x in lines:
        mark = x[:x.index("\n") + 1] if x.startswith("#line") else mark
        out.append(x if x.startswith("#line") else mark + x)
    return out


class Block:
    def __init__(self, name, number=None):
        self.name, self.number, self.loop, self.steps, self.stops = name, number, None, [], False


class Code:
    """One function: its blocks, in order. A step is what to do, with what, and the line of R that it is for."""

    def __init__(self, name):
        self.name, self.blocks = name, [Block("")]

    def jumps(self, block):
        """The conditional jumps of a block, and where they go."""
        return [(op, args, where, args.split(", ")[-1]) for op, args, where in block.steps if op[:2] in ("b.", "cb", "tb")]

    def finish(self, codes):
        """Which blocks do nothing but stop? A jump to one of them is a check that is still there. Clang likes to move
        what hardly ever runs into a function of its own, with `cold` in its name."""
        named, more = {b.name: b for b in self.blocks}, True
        self.away = {n: c for n, c in codes.items() if n.startswith((self.name + ".cold", "OUTLINED"))}
        while more:
            more = False
            for b, after in zip(self.blocks, [*self.blocks[1:], None]):
                if b.stops or not b.steps:
                    continue
                op, args, _ = b.steps[-1]
                on = named.get(args) if op == "b" else None if op in ("ret", "br") else after
                if op == "bl" and (args == "_stops" or args.startswith(f"_{self.name}.cold")) or not self.jumps(b) and on and on.stops:
                    b.stops = more = True
        self.checks = [(b, args, where, named[to]) for b in self.blocks for _, args, where, to in self.jumps(b) if to in named and named[to].stops and not b.stops]

    def spared(self):
        """How many registers it saves before its first branch, how short a way to the end is that calls nobody, and the calls
        on the others. None if there is no such way, or nothing is saved."""
        first = next((b for b in self.blocks if b.steps), None)
        saved = [r for op, args, _ in first.steps if op in ("stp", "str") and "[sp" in args for r in KEPT.findall(args.partition("[")[0])] if first else []
        calls = lambda b: [(args, where) for op, args, where in b.steps if op == "blr" or op == "bl" and args[1:] not in self.away or op == "b" and args[:1] == "_"]
        named, after, best, open_ = {b.name: b for b in self.blocks if b.name}, dict(zip(self.blocks, self.blocks[1:])), {}, [(first, 0)]
        while saved and open_:
            b, n = min(open_, key=lambda x: x[1])
            open_.remove((b, n))
            if b in best or b.stops or calls(b):
                continue
            best[b], last = n + len(b.steps), b.steps[-1] if b.steps else ("", "", "")
            if last[0] == "ret":
                return len(saved), best[b], [c for b in self.blocks if not b.stops for c in calls(b)]
            on = [named.get(to) for *_, to in self.jumps(b)] + [named.get(last[1]) if last[0] == "b" else None if last[0] == "br" else after.get(b)]
            open_ += [(x, best[b]) for x in on if x and x not in best]
        return None

    def rest(self, steps):
        """What these steps come to, with the parts that Clang moved away."""
        for op, args, where in steps:
            yield f"{op} {args}"
            for b in self.away[args[1:]].blocks if op in ("b", "bl") and args[1:] in self.away else []:
                yield from self.rest(b.steps)

    def why(self, check, files):
        """What a check is for: the number that `stops` is called with says it, if it is put together right there."""
        _, _, where, to = check
        steps = list(self.rest(to.steps))
        low, high = (next((int(m[1], 0) for x in steps if (m := re.match(p, x))), None) for p in (r"mov w0, #(\w+)$", r"movk w0, #(\w+), lsl #16"))
        if low is None or high is None or high >> 8 >= BOTH + 28:
            return f"a check at {where}"
        return f"{files[high & 255]}:{low}: {why(high >> 8)}"


def read(text, files):
    """The functions in an assembly text."""
    out, code, where, number = [], None, "", 0
    for line in text.splitlines():
        if m := re.match(r'_([\w.]+):\s*; @(\1|"\\01_\1")( |$)', line):
            code, where = Code(m[1]), ""
            out.append(code)
        elif code is None or "endproc" in line or line.startswith("\t.cfi"):
            if "endproc" in line:
                code = None
        elif m := BEGIN.match(line):
            code.blocks.append(Block(m[1] or "", number))
            loop(code.blocks[-1], m[2])
            number += 1
        elif re.match(r"\s*;\s*(=>|Parent Loop|Child Loop| {2,})", line):       # more about the block that just began
            loop(code.blocks[-1], line)
        elif line.startswith("\t.loc"):
            frames = re.findall(r"([\w.]+):(\d+):\d+", line.partition(";")[2])
            where = next((f"{f}:{n}" for f, n in frames if f in files and n != "0"), where)
        elif m := STEP.match(line):
            code.blocks[-1].steps.append((m[1], (m[2] or "").replace("\t", " "), where))
    named = {c.name: c for c in out}
    for c in out:
        c.finish(named)
    return [c for c in out if c.name != "stops" and ".cold." not in c.name and not c.name.startswith(("OUTLINED", "__GLOBAL", "_GLOBAL"))]


def loop(block, text):
    if "=>" in text and "Loop Header" in text:
        block.loop = block.name
    elif m := re.search(r"in Loop: Header=(BB\w+)", text):
        block.loop = "L" + m[1]


def count(steps):
    calls = [args[1:] for op, args, _ in steps if op == "bl" and args != "_stops"]
    names = ", ".join(f"{n}{f' ({calls.count(n)} times)' if calls.count(n) > 1 else ''}" for n in sorted(set(calls), key=said))
    vector = sum(bool(VECTOR.search(f"{op} {args}")) for op, args, _ in steps)
    return f"{len(steps)} instructions" + (f", {vector} on vectors" if vector else "") + (f", calls {names}" if calls else "")


def summary(code, files, named=False):
    working = [s for b in code.blocks if not b.stops for s in b.steps]
    stack = sum([int(m[1]) << (12 if m[2] else 0) for op, args, _ in working if op == "sub" and (m := re.match(r"sp, sp, #(\d+)(, lsl #12)?$", args))] +
                [int(m[1]) for op, args, _ in working if (m := re.search(r"\[sp, #-(\d+)\]!", args))])
    many = lambda checks: f", {len(checks) or 'no'} check{'s' * (len(checks) != 1)} left"
    saved, way, calls = code.spared() or (0, 0, [])
    more = (f", {stack} bytes of stack" if stack else "") + (f", saves {saved} registers also where nothing is called" if calls else "")
    yield f"{code.name}: {count(working)}{many(code.checks)}{more}"
    if calls and named:
        names = list(dict.fromkeys(f"{args[1:] if args[:1] == '_' else 'one that is looked up'} ({where})" for args, where in calls))
        yield f"  the shortest way without a call has {way} instructions. The calls: {', '.join(names[:4])}{f', and {len(names) - 4} more' if names[4:] else ''}"
        yield "    if they are rare, move their arm into a function of its own that `ships`, and call that last"
    for head in dict.fromkeys(b.loop for b in code.blocks if b.loop):
        mine = [b for b in code.blocks if b.loop == head and not b.stops]
        steps, checks = [s for b in mine for s in b.steps], [c for c in code.checks if c[0].loop == head]
        lines = sorted({w for _, _, w in steps if w}, key=lambda w: (w.split(":")[0], int(w.split(":")[1])))
        yield f"  a loop at {lines[0] if lines else '?'}{f' to {lines[-1]}' if lines[1:] else ''}: {count(steps)}{many(checks)}"
        yield from (f"    may stop at {why}" for why in dict.fromkeys(code.why(c, files) for c in checks))


def listing(code, texts, counts):
    last, often = None, lambda b: f"{counts[b.number]:12,}  " if counts and b.number is not None else ""
    for b in code.blocks:
        if b.stops:
            continue
        if b.name:
            yield f"{b.name}:"
        for op, args, where in b.steps:
            if where != last:
                yield f"{where:<16} {texts.get(where, '')}"
                last = where
            yield f"{often(b) or '      '}{op:<10}{args}"


def counted(text, out):
    """The same code with a counter in each of its blocks, and what C has to add. The numbers go to the file `out` when the
    program ends. Whoever runs the library can call `count_from_here` to forget what was before."""
    lines, n, inside = [], 0, False
    for line in text.splitlines():
        inside = (inside or bool(re.match(r"_[\w.]+:\s*; @", line))) and "endproc" not in line
        lines.append(line)
        if inside and BEGIN.match(line):                    # flags and registers stay as they are, and so does what is below the stack
            lines += ["\tstp\tx16, x30, [sp, #-160]!", f"\tbl\t_count_{n}", "\tldp\tx16, x30, [sp], #160"]
            n += 1
    lines += ["\t.section\t__TEXT,__text,regular,pure_instructions", "\t.p2align 2"]
    for k in range(n):
        lines += [f"_count_{k}:", "\tstr\tx17, [sp, #16]", "\tadrp\tx16, _counts@PAGE", "\tadd\tx16, x16, _counts@PAGEOFF", f"\tadd\tx16, x16, #{k >> 9}, lsl #12",
                  f"\tldr\tx17, [x16, #{k % 512 * 8}]", "\tadd\tx17, x17, #1", f"\tstr\tx17, [x16, #{k % 512 * 8}]", "\tldr\tx17, [sp, #16]", "\tret"]
    lines += ["\t.globl _counts", f"\t.zerofill __DATA,__common,_counts,{8 * n},3"]
    return "\n".join(lines) + "\n", f"""#include <stdio.h>
#include <string.h>
extern unsigned long long counts[];
void count_from_here(void) {{ memset(counts, 0, {8 * n}); }}
__attribute__((destructor)) static void tell(void) {{ FILE *f = fopen("{out}", "wb"); if (f) fwrite(counts, 8, {n}, f), fclose(f); }}
"""


def heat(codes, counts, files, texts):
    """Where the instructions of a run went."""
    owner, name = {}, ""
    for where, line in texts.items():
        m = re.match(r"(?:pub |inline )*fn (\w+)", line)
        owner[where] = name = m[1] if m else name
    lines, functions, checks = Counter(), Counter(), Counter()
    for c in codes:
        for b in c.blocks:
            for _, _, where in b.steps if b.number is not None else []:
                lines[where] += counts[b.number]
                functions[owner.get(where, c.name)] += counts[b.number]
        for check in c.checks:
            checks[c.why(check, files)] += counts[check[0].number]
    every = sum(lines.values()) or 1
    yield f"{every:,} instructions ran, and {sum(checks.values()):,} checks among them"
    for title, table in ("In functions:", functions), ("For lines:", lines), ("Checks:", checks):
        yield title
        yield from (f"{k:14,} {100 * k / every:5.1f}%  {key:<18} {texts.get(key, '')}".rstrip() for key, k in table.most_common(16) if k)


def show(text, files, sources, names, counts=None):
    """`files` are the names of the files of R, `sources` their texts, and `counts` how often each block ran."""
    texts = {f"{f}:{i}": line.strip() for f, t in zip(files, sources) for i, line in enumerate(t.split("\n"), 1)}
    codes = read(text, files)
    if counts and not names:
        yield from heat(codes, counts, files, texts)
        return
    wanted = [c for c in codes if not names or c.name in names or c.name[:2] == "f_" and c.name[2:] in names]
    for c in wanted:
        yield from summary(c, files, bool(names))
        if names:
            yield from listing(c, texts, counts)
    for n in names:
        if not any(c.name in (n, "f_" + n) for c in wanted):
            yield f"{n} is not there by itself. It became part of whoever calls it, or nobody does"
