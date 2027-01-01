"""Do the laws of elses.lsr notice a mistake in what stands behind `else:`? python3 -B tests/elses.py [WORD]

Each mistake goes into a copy of the tool. A law has to say no then, and one that only no longer compiles doesn't count."""
import re
import shutil
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
MISTAKES = {
    "the way out is always taken": ("body.py", 'f"goto {yes}; {no}:;"', 'f"{no}:;"'),
    "the other value gets lost": ("body.py", 'self.put(f"{c} = {self.given_up(t, v, s[1])};")', 'self.put(f"(void)({self.given_up(t, v, s[1])});")'),
    "the other value is worked out too early": ("body.py", '        self.put(f"goto {yes}; {no}:;")\n', '        if instead:\n            self.block(stmts)\n        self.put(f"goto {yes}; {no}:;")\n'),
    "the other value stays where it was, too": ("body.py", 'self.put(f"{c} = {self.given_up(t, v, s[1])};")\n        if v in self.held:', 'self.put(f"{c} = {self.given_up(t, v, s[1])};")\n        if 0:'),
    "a failure is overlooked": ("body.py", "if ({self.unheard(v + '.why')}) goto {self.orelse};", "if (0) goto {self.orelse};"),
    "a sum goes round": ("body.py", "if ({self.unheard(f'!try_{op}_{t}({x}, {y}, &{r})')}) goto {self.orelse};", "if (try_{op}_{t}({x}, {y}, &{r}), 0) goto {self.orelse};"),
    "a number is cut off": ("body.py", "if ({self.unheard(f'NARROW({c}, {t}, &{r})')}) goto {self.orelse};", "if ((void)NARROW({c}, {t}, &{r}), 0) goto {self.orelse};"),
    "a copy of another length still stops": ("body.py", "if ({self.unheard(f'{p.c}.len != {v}.len')}) {self.otherwise_stop(COPY, at)};", "if ({p.c}.len != {v}.len) {self.stop(COPY, at)};"),
    "an element that isn't there still stops": ("places.py", "if ({self.unheard(f'{x} >= {n}')}) goto {self.orelse};", "if ({x} >= {n}) {self.stop(INDEX, at)}; if (0) goto {self.orelse};"),
    "one side of a choice never says why": ("readings.py", '{{.why = {c} + 1}}', '{{.why = 0}}'),
    "one side of a choice gets lost": ("readings.py", '{{.x = {c}}}', '{{.why = 0}}'),
    "the other value never gets there": ("readings.py", '        self.s_set(("set", at, left, "=", ("call"', '        0 and self.s_set(("set", at, left, "=", ("call"'),
    "a field lies elsewhere": ("program.py", 'at, t = at + sum(before), x', 'at, t = at + sum(before[1:]), x'),
    "a vector is read before the other side is worked out": ("readings.py", 'if any(x[0] == "call" for x in nodes(e)) and self.const(e) is None:', 'if self.orelse and any(x[0] == "call" for x in nodes(e)):'),
    "only the last of several names gets it": ("syntax.py", 'return "several", [(word, x, n, t, e, None) for x, n in names]', 'return "several", [(word, x, n, t, ("num", x, 1) if n != names[-1][1] and e and e[0] == "num" else e, None) for x, n in names]'),
    "a piece that isn't there still stops": ("places.py", 's, else_ = ("loan", p.t[1]), self.fresh(), f"goto {self.orelse}" if self.orelse else', 's, else_ = ("loan", p.t[1]), self.fresh(), f"{self.stop(CUT, at)}; if (0) goto {self.orelse}" if self.orelse else'),
}


def one(name):
    with tempfile.TemporaryDirectory() as d:
        r = Path(d, "r")
        shutil.copytree(HERE.parent, r, ignore=shutil.ignore_patterns("tests", "guide", "examples", "__pycache__", "wasm", "blocks"))
        shutil.copy(HERE / "elses.lsr", d)
        if name:
            file, a, b = MISTAKES[name]
            text = (r / file).read_text()
            if text.count(a) != 1:
                return name, f"this isn't in {file} once any more"
            (r / file).write_text(text.replace(a, b))
        done = sp.run([sys.executable, "-B", r / "laser.py", "ask", "elses.lsr", "--seconds", "0.3"], capture_output=True, text=True, cwd=d)
    said = re.findall(r"^(\w+): (?!not found|always)(.*)", done.stdout, re.M)
    return name, None if bool(said) == bool(name) and (name or done.returncode == 0) else (done.stdout + done.stderr)[-600:]


if __name__ == "__main__":
    asked = [None, *(m for m in MISTAKES if all(w in m for w in sys.argv[1:]))]
    with ThreadPoolExecutor(4) as pool:
        bad = [(n, w) for n, w in pool.map(one, asked) if w is not None]
    for n, w in bad:
        print(f"{n or 'without a mistake'}: not as it should be\n{w}")
    print(f"{len(asked) - 1 - sum(bool(n) for n, _ in bad)} of {len(asked) - 1} planted mistakes seen")
    sys.exit(bool(bad))
