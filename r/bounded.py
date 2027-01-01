"""`--prove N`: one law and all that it calls as they are, for the prover, with every loop written out as often as it can turn.

That is a proof if a law is given only words, records and arrays of a fixed size. A list or a piece of any length is looked at up to N elements, and then
the answer is *all cases up to N*. What holds for every length is for stops.py and lawful.py to say.

A prover follows memory best that has one size and is nobody else's. So the elements of a list are inside of the list here, room for some of them,
and if a list gets longer than that, the question is asked again with more. That took `nothing_else_is_utf8` from no answer in 60 s to half a second. LLP 0068.009."""
import re
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

from clock import worked
from names import AT_ONCE
from program import listed, loan, word

HERE = Path(__file__).resolve().parent


def finite(g, t):
    """Does the prover get every value of this type? Of what grows, and of a very long array that a run draws mostly alike, it gets only some."""
    if loan(t) or listed(t):
        return False
    if not isinstance(t, tuple) or g.flat(t):
        return True
    if t[0] == "array":
        return (t[2] <= 4096 or word(t[1])) and finite(g, t[1])
    if t[0] == "struct":
        return not g.story(t) and all(finite(g, x) for _, x in g.fields(t))
    if t[0] == "enum":
        return all(finite(g, x) for _, fs in g.cases(t) for _, x in fs)
    return t[0] == "vec"


def whole(g, law):
    """Is every case there is among those that the prover looks at?"""
    d = g.decls.get(law) or g.decls[re.sub("_(never_stops|as_before|fast_as_plain)$", "", law)]
    return all(finite(g, t) for _, _, t in g.params(d))


def outside(g, calls):
    """The functions under a law that are not written in Laser S. The prover knows nothing of what they do."""
    out, todo = set(), sorted(calls)
    while todo:
        n = todo.pop()
        if n not in out:
            out.add(n)
            todo += g.made.get(n, {}).get("calls", ())
    return sorted(out & set(g.externs))


LIST = re.compile(r"typedef struct \{ ([\w ]+?) \*p; u32 len, room; \} (\w+);")


def inside(text):
    """The same C, with the elements of a list inside of it. If a list holds lists of its own kind, it stays as it is."""
    seen, order = {m[2] for m in LIST.finditer(text)}, set()
    for m in re.finditer(r"^typedef .*?(\w+)( __attribute__\(\(.*\)\))?;$", text, re.M):
        got = LIST.match(m[0])
        if got and got[1].split()[-1].rstrip("_") not in order | {"u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64", "bool", "Luck"}:
            return text                                     # C needs to know how large an element is
        order.add(m[1])
    if not seen:
        return text
    text = LIST.sub(r"typedef struct { \1 p[ROOM_]; u32 len, room; } \2;", text)
    text = re.sub(r"if \(a->room\) free_\(a->p[^;]*; a->p = 0;", "", text)
    return re.sub(r'(#include "[^"]*lists\.h")', "#define INSIDE 1\n\\1", text)


def choices(trace):
    """What the prover chose, as the tape of a run: words, and arrays that it chose as a whole. Before a float stands which way to draw one takes any bits: see `draw_f64` in rt.h."""
    for kind, v in re.findall(r"nondet_(\w+)=(.+)", trace):
        yield from {"real_u64": ["8"], "real_u32": ["7"]}.get(kind, [])
        bits = int(re.search(r"\d+$", kind).group())
        yield from (str(int(x) & (1 << bits) - 1) for x in re.findall(r"-?\d+", v[:v.index("}")] if v[0] == "{" else v.split()[0]))


def failures(said):
    return sorted(set(re.findall(r"\] (?:line \d+ )?(.*): FAILURE", said)))


def bounded(cbmc, code, name, n, seconds=60):
    """What the prover says of one law: *always*, *endless*, *late*, *gave up* or *fails*, how many turns that took, and more words about it."""
    left = seconds
    known = [f"{f}.0:{int(k) + 1}" for f, k in re.findall(r"\b(draw_A(\d+)_\w+)\(void\) \{ A", code)]
    longest = max(map(int, re.findall(r"memcmp\(a, b, (\d+)\)", code)), default=0)
    code = inside(code)
    with tempfile.TemporaryDirectory() as d:
        c = Path(d, "law.c")
        c.write_text(code)
        for most in (n + 2, 10, 34, 130, 514):              # how often a loop may turn is not known, so it starts small and grows as long as that is all that is missing
            room = max(16, 2 * most) if most < 100 else 1024

            def asks(*more):
                nonlocal left
                done, took = worked([str(cbmc), str(c), "--object-bits", "16", f"-DPROVE={n}", f"-DROOM_={room}", "--function", f"law_{name}", "--unwind", str(most), "--unwindset", ",".join([*known, f"memcmp.0:{max(longest, 2 * room) + 1}"]),
                               "--unwinding-assertions", "--no-self-loops-to-assumptions", "--no-standard-checks", "--sat-solver", "cadical", *more], max(1, left))
                left -= took
                return done
            try:
                done = asks("--slice-formula")
                failed = failures(done.stdout)
                if failed and all("unwinding" in f for f in failed):
                    continue
                if failed:                                  # and what was chosen, which is only told of all of it
                    done = asks("--trace")
                    failed = failures(done.stdout) or failed
            except sp.TimeoutExpired as e:
                return "late", most, "" if e.timeout == max(1, left) else "by the clock on the wall"
            if "PARSING ERROR" in done.stdout + done.stderr:    # a mistake in here, and nobody would notice it if it only gave up
                raise RuntimeError(f"the prover can't read the question about {name}: {done.stderr[:600]}")
            if "VERIFICATION SUCCESSFUL" not in done.stdout and not failed:
                return "gave up", most, (done.stderr.strip() or done.stdout[-200:] or f"exit {done.returncode}").splitlines()[-1]
            if missing := [f for f in failed if f.startswith("no body for ")]:
                print(f"a mistake in the tool, so less is shown of {name} than could be: {missing[0]}", file=sys.stderr)
                return "gave up", most, missing[0]
            return ("fails", most, done.stdout) if failed else ("always", most, "")
    return "endless", most, ""


def prove(cbmc, g, law, c, exe, n):
    """The same, in words, and whether the law is broken. An answer that breaks it is played again here before anybody hears of it."""
    start, code, (name, _, calls) = time.perf_counter(), c.read_text(), law
    if others := outside(g, calls):
        return f"{name}: the prover does not know what {', '.join(others)} does, because that is not written here\n", False
    how, most, more = bounded(cbmc, code, name, n)
    took = f"({time.perf_counter() - start:.1f} s)"
    if how == "always":
        return f"{name}: always{'' if whole(g, name) else f', for arrays up to {n}'} {took}\n", False
    if how == "fails":
        for trace in more.split("\nTrace for")[1:]:
            junk = ["11400714819323198485"] if "#define JUNK" in code else []       # which is not in the trace
            again = sp.run([exe, "0", "0", name, *junk, *choices(trace)], capture_output=True, text=True)
            if again.returncode == 1:
                return again.stdout + f"  {took}\n", True
        return f"{name}: the prover says that it can fail ({'; '.join(failures(more)[:3])}), but a run with what it chose doesn't, so the input isn't known {took}\n", True
    return f"{name}: " + {"late": f"the prover is still going after 60 s, with loops of up to {most} turns", "gave up": f"the prover gave up on loops of up to {most} turns: {more}",
                          "endless": f"the prover sees no end to a loop, even after {most} turns"}[how] + (f" {took}" if how == "endless" else "") + "\n", False
