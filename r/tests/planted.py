"""Would the random loops notice a mistake in own.py or roomy.py? python3 -B tests/planted.py [WORD]

What the checker proves is about the turn that own.py describes. That it describes the turn of the program is only tested, by
`loops.py`. So this plants mistakes there, one at a time, and each has to be found by some random loops. It takes some minutes,
so test.py does not run it. It only asks with --places if each of them still has its place there."""
import os, shutil, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent
PROGRAMS = 40
MISTAKES = [
    # These seven were in `lower.py`, which works out types by itself, as this does.
    ("a word of the caller stays as it was", "back.append(f\"{v.p.c} = {f'({b.g.c(v.t)})' * b.g.flat(v.t)}{own};\")", "back.append(f\"{v.p.c} = {f'({b.g.c(v.t)})' * b.g.flat(v.t)}{own};\" * (v.p.c[0] != '('))"),
    ("a shift to the right knows no sign", 'if op == "<<" else f"({t})($0>>{y[2]})", x)', 'if op == "<<" else f"({t})((u{n})$0>>{y[2]})", x)'),
    ("a number too large for the word beside it is cut off", 't = want if word(want) and self.b.fits(n, want) else', 'n = n & (1 << BITS[want]) - 1 if word(want) and want[0] == "u" else n; t = want if word(want) else'),
    ("a `let` with a type has the one of its value", "        t = t or have\n        if loan(t)", "        t = have\n        if loan(t)"),
    ("a constant comes before a name of the function", "return self.g.const(e, self.here)", "return self.g.const(e)"),
    ("a called function sees the names of its caller", "return self.env.get(name) or (self.b.find(name) if self.fn is None else None)", "return self.env.get(name) or self.b.find(name)"),
    ("a name of the caller comes before one of the called function", "return self.env.get(name) or (self.b.find(name) if self.fn is None else None)", "return (self.b.find(name) if self.fn else None) or self.env.get(name) or self.b.find(name)"),
    ("the type that is wanted comes before a shift", "            t, x = self.expr(a, want)\n            if not word(t):\n                raise Beyond(\"a vector\")\n            return t, self.checked", "            t, x = (want, self.value(a, want)) if word(want) else self.expr(a, want)\n            return t, self.checked"),
    ("the type that is wanted comes before `~`", "        t, x = self.expr(x, want)\n        if real(t):", "        t, x = (want, self.value(x, want)) if word(want) else self.expr(x, want)\n        if real(t):"),
    ("a sum always fits", '{"+": (a + c, b + d)', '{"+": (a, b)'),
    ("a difference always fits", '"-": (a - d, b - c)', '"-": (a, b)'),
    ("a product always fits", ") or (min(a * c, a * d, b * c, b * d), max(a * c, a * d, b * c, b * d))", ") or (a, b)"),
    ("a number below zero fits into a word", "        if a > c:\n", "        if False:\n"),
    ("a value that was made smaller is as small as it was", "return got if got and ends(t)[0] <= got[0] and got[1] <= ends(t)[1] else ends(t)", "return got or ends(t)"),
    ("only one of two values counts", "return min(a, c), max(b, e)", "return a, b"),
    ("a turn may add to a list that has no room", "if ({most} > {x}) {most} = (near)({x});", "", "roomy.py"),
    ("a value that is added is always the first", "if value and value != i else", "if m else", "roomy.py"),
    ("a list has room for one more than its piece holds", "bytes > room * size && size ? bytes / size : room};", "bytes > room * size && size ? bytes / size + 1 : room};", "lists.h"),
    ("a loop that fills counts one turn less", "{i} += {most};", "{i} += {most} - ({most} > 0);", "roomy.py"),
    ("a `continue` in the first copy counts twice", "{names[go]}:; {i}++; {most}--;", "{names[go]}:; {i}++; {i} += {most} == 7; {most}--;", "roomy.py"),
    ("a sum that does not fit goes on", 'self.need(self.compare("<", t, r, x) if op == "+" else', 'self.compare("<", t, r, x) if op == "+" else self.need('),
    ("a difference below zero goes on", 'self.compare("<", t, x, y), n)', 'self.compare("<", t, y, y), n)'),
    ("a signed sum that does not fit goes on", '"($0&$1)<0"', '"($0&$1)<0&&0"'),
    ("a product that does not fit goes on", "else high, n, f\"u{n}\")", "else self.op(f\"u{n}\", \"$0>>1\", high), n, f\"u{n}\")"),
    ("only the largest shift stops", 'self.need(self.compare(">=", "u32", y, ("c", "u32", n)), n)', 'self.need(self.compare(">", "u32", y, ("c", "u32", n)), n)'),
    ("bits that are shifted out are lost", 'back = f"({t})($0>>{y[2]})!=$1"', 'back = f"({t})($0>>{y[2]})>$1"'),
    ("a division by zero goes on", 'bad = self.compare("==", t, y, zero)', 'bad = self.compare("==", t, y, ("c", t, 1))'),
    ("a cast that does not fit goes on", 'self.need(self.compare(">", t, x, ("c", t, b)), BITS[t])', 'self.need(self.compare(">", t, x, ("c", t, b + 1 if b + 1 <= d else b)), BITS[t])'),
    ("a cast of a number below zero goes on", 'self.need(self.compare("<", t, x, ("c", t, a)), BITS[t])', "pass"),
    ("nobody asks if the right side of `and` stops", "self.under(x if op == \"&&\" else self.flip(x), ", "self.under(NO if op == \"&&\" else self.flip(x), "),
    ("nobody asks if the right side of `or` stops", "self.under(x if op == \"&&\" else self.flip(x), ", "self.under(x if op == \"&&\" else NO, "),
    ("a sum that grew too far only stops in turns without a `continue`", 'self.step("stop", 64, self.op("bool", f"(u64)$0-', 'self.need(self.op("bool", f"(u64)$0-'),
    ("what an `if` changes is always changed", "return self.merge(t, c, x, all_)", "return self.merge(t, YES, x, all_)"),
    ("a variable is changed under any condition", "else self.merge(r.t, c, x, old)", "else self.merge(r.t, YES, x, old)"),
    ("a sum grows under any condition", 'x.adds.append((op[0], self.choice(t, self.live(), v, ("c", t, 0))))', "x.adds.append((op[0], v))"),
    ("a sum may also be read", "            if r.slot.adds:\n                raise Again((r.slot.p.root, r.slot.p.way, r.slot.p.c))\n", ""),
    ("the parts of a sum are too narrow", "self.large * sum(m for _, m in got) < 1 << b", "sum(m for _, m in got) < 1 << b"),
    ("the least of a signed sum is another one", "least, most = least + (lo if", "least, most = least + (lo + 1 if"),
    ("a sum of constants changes nothing", "or bool(v.adds)      #", "#"),
    ("variables are changed before elements are", "        self.large = SMALL if any(", "        for n, (_, x) in new.items(): self.step(\"set\", n, x)\n        self.large = SMALL if any("),
    ("what is taken away of a signed sum is for a turn less", "((u64){i} - {i}_) * (u64)", "((u64){i} - {i}_ - 1) * (u64)"),
    ("a signed sum may be anything to begin with", "half = 1 << BITS[v.t] - 2", "half = (1 << BITS[v.t] - 1) - 1"),
    ("no number is too large for a sum", '>{hi - lo}ull", x))', '>{hi - lo}ull&&0", x))'),
    ("`-=` adds", "least, most = least + (lo if sign == \"+\" else -hi)", "least, most = least + lo"),
    ("one element more than there are", 'f"((i64){n} - (i64){far})"', 'f"((i64){n} - (i64){far} + 1)"'),
    ("an array begins one element too far", "(u64){far} * sizeof *{base}", "((u64){far} + 1) * sizeof *{base}"),
    ("nobody asks if the way there fits its word", '{max(far, 0)} + (u64){{last}} <= {1 << n}ull"', '{max(far, 0)} + (u64){{last}} <= {2 << n}ull"'),
    ("the number before 0 is there", "self.low = max(self.low, -far)", "self.low = 0"),
    ("the same place under two names", 'raise Beyond("it changes something that it may also use under another name")', "pass"),
    ("a turn needs what the one before it did", 'raise Beyond("a turn needs what one before it has done")', "pass"),
    ("two elements change in one turn", 'raise Beyond("a turn changes two elements of an array")', "pass"),
    ("an element that nobody needs may be missing", "                self.touch(c)\n", "                pass\n"),
    ("a known element may be missing", '            self.settled(f"{c} < {n}")\n', ""),
    ("an assert always holds", "self.need(self.flip(self.at_hand(self.value(s[2], \"bool\"))))", 'self.value(s[2], "bool")'),
    ("a way out is missed", "return self.leave() if self.live() != NO else None", "return"),
    ("a `continue` skips nothing", "self.done[-1] = self.either(self.done[-1], self.live())\n\n    def s_return", "pass\n\n    def s_return"),
    # That a call that has ended goes on is harmless: it would then seem to end without a value, and the loop stays.
    ("a part of a record lies one byte further", "k, f = 8 * self.bytes(cell.t, way), self.c(t)", "k, f = 8 * self.bytes(cell.t, way[:1] and way[:-1]), self.c(t)"),
    ("a stored word loses its upper parts", 'self.op(whole, "$0|$1", word_, x)', "word_"),
]


def loops(r, k):
    """Two random programs, without optimization: this isn't about Clang."""
    return sp.run([sys.executable, "-B", r / "tests/loops.py", str(k), str(k + 2)], capture_output=True, text=True, env={**os.environ, "PLANTED": "1", "LASER_AT": str(r)})


def noticed(one):
    name, old, new, file = (*one, "own.py")[:4]
    with tempfile.TemporaryDirectory() as d:
        r = Path(d, "r")
        shutil.copytree(HOME, r, ignore=lambda _, names: [n for n in names if n in (".lake", "__pycache__")])
        os.symlink(HOME / "blocks/.lake", r / "blocks/.lake")
        text = (r / file).read_text()
        if text.count(old) != 1:
            return name, f"there are {text.count(old)} places for it"
        (r / file).write_text(text.replace(old, new))
        for k in range(0, PROGRAMS, 2):
            done = loops(r, k)
            if done.returncode:
                said = [x for x in (done.stdout + done.stderr).splitlines() if x.startswith(("program", "loop")) or "Error" in x]
                return name, f"found by program {k} or {k + 1}: {(said or ['?'])[-1][:150]}"
        return name, None


if __name__ == "__main__":
    if sys.argv[1:] == ["--places"]:
        lost = [m[0] for m in MISTAKES if (HOME / (*m, "own.py")[3]).read_text().count(m[1]) != 1]
        print(f"{len(MISTAKES) - len(lost)} of {len(MISTAKES)} have one place", *lost, sep="\n")
        sys.exit(bool(lost))
    if (done := loops(HOME, 0)).returncode:                 # then all of them would seem to be found
        sys.exit(f"the loops are wrong with nothing planted:\n{(done.stdout + done.stderr)[-1500:]}")
    wanted = [m for m in MISTAKES if not sys.argv[1:] or sys.argv[1] in m[0]]
    with ThreadPoolExecutor(4) as pool:
        bad = 0
        for name, how in pool.map(noticed, wanted):
            bad += how is None or how.startswith("there are")
            print(f"{name}: {how or 'NOBODY NOTICES'}", flush=True)
    print(f"{len(wanted) - bad} of {len(wanted)} are found")
    sys.exit(bool(bad))
