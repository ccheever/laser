"""May a function be given what `stops --inputs` shows, and does that break the check? python3 -B tests/broken.py [FILE …]. LLP 0068.038.002.

Runs look for a way to every check of these programs, whether `stops` can show it or not. Each input is then written behind the program as a law of its own, with an `assert` for what the
function needs, and with records that are made as anybody makes them, so what they say of their lists is looked at. That law has to stop at the same check.
And in broken.lsr it says behind each line what may be said of it. "C can do that" is a word that has to be true."""
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import inputs
import laser
from laws import all_of
from names import KINDS, LONG, MEMORY

FILES = ["each.lsr", "grown.lsr", "changed.lsr", "lengths.lsr", "facts.lsr", "equal.lsr", "elements.lsr", "copied.lsr", "short.lsr", "unseen.lsr", "fooled.lsr", "hunted.lsr", "doors.lsr"]


def checks(g):
    """Every check in the C of each function."""
    all_of(g)
    out, starts = {}, sorted(d[1] for d in g.decls.values())
    for d in g.fns("fn", "pub"):
        end = next((at for at in starts if at > d[1]), d[1] | 0xffff)
        codes = {int(c) for c in re.findall(r"\b\d{8,}\b", g.function(d).get("text", ""))}
        if codes := {c for c in codes if 0 < c >> 24 < len(KINDS) and c >> 24 not in (MEMORY, LONG) and d[1] <= c & 0xffffff < end}:
            out[d[2]] = {(c, 0) for c in codes}
    return out


def written(g, d, n, text):
    """The law that gives this function what the run has given it."""
    text = re.sub(r"\(_\d+: 0, |, _\d+: 0(?=[,)])", lambda m: "(" * (m[0][0] == "("), text)      # a field without a name is zero if nobody names it
    given = {n: value for n, (value, _) in inputs.given(text).items() if value != "zeros"}
    lines = g.texts[d[1] >> 16].split("\n")
    head = lines[(d[1] & 0xffff) - 1]
    types = dict(re.findall(r"(\w+): ([^,()]*(?:\([^()]*\))?[^,()]*)", head[head.index("(") + 1:head.rindex(")")]))
    out, last = [f"law replay_{n}():"], ""
    names = [p for _, p, _ in d[3]]
    for p in reversed(names):                               # `at, left: u32`: the type stands behind the last
        last = types.get(p, last)
        types[p] = last
    for (mode, p, _) in d[3]:
        if p not in given or not types[p] or "..." in given[p] or re.search(r"\b(nan|inf|_\d+:)", given[p]):
            return None
        t = types[p].strip()
        out += [f"\tvar all_{p}: {t[:-2]}[+] = {given[p]}", f"\t{'edit' if mode == 'edit' else 'read'} {p} = all_{p}"] if t.endswith("[]") else [f"\tvar {p}: {t} = {given[p]}"]
    for s in d[5]:
        if s[0] == "needs":
            need = lines[(s[1] & 0xffff) - 1].split("needs ", 1)[1].split("//")[0].strip()
            if need.startswith("each "):
                each, what = need[5:].split(": ", 1)
                if what.startswith("each "):
                    return None
                out.append(f"\tfor {each}: assert {what}")
            else:
                out.append(f"\tassert {need}")
    call = f"{d[2]}({', '.join(('edit ' if mode == 'edit' else '') + p for mode, p, _ in d[3])})"
    gives = g.function(d)["gives"]
    out.append(f"\t{'let _ = ' if gives else ''}{call}" + " else: return" * (isinstance(gives, tuple) and gives[0] == "or"))
    return "\n".join(out)


def one(file):
    path, wrong, file = HERE / file, [], Path(file).name
    text = re.sub(r"\bclock\b", "tick", re.sub(r" *//! .*", "", path.read_text()))     # C has a clock
    with tempfile.TemporaryDirectory() as folder:
        copy = Path(folder, file)
        copy.write_text(text)
        g = laser.program(copy)
        codes = checks(g)
        ways, _ = inputs.found(laser, copy, codes, lambda n: set(codes))
        found = [(code, n, given) for (code, _), by in sorted(ways.items()) for n, given in by.items() if g.decls[n][1] >> 16 == 0]
        laws = [(k, code, n, law) for k, (code, n, given) in enumerate(found) if "no memory left" not in given and "unset" not in given and (law := written(g, g.decls[n], k, given))]
        copy.write_text(text + "\n\n" + "\n\n".join(law for *_, law in laws) + "\n")
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "ask", copy, "--seconds", "0.05", *[f"replay_{k}" for k, *_ in laws]], capture_output=True, text=True)
        for k, code, n, law in laws:
            want = f"replay_{k}: {KINDS[code >> 24]}, {file}:{code & 0xffff}"
            if want not in done.stdout:
                got = re.search(rf"^replay_{k}: .*", done.stdout, re.M)
                wrong.append(f"{file}: {n} should stop with {KINDS[code >> 24]} in line {code & 0xffff}, and it says: {got[0] if got else done.stderr[-600:]}\n{law}")
                if not got:
                    break
    return len(found), len(laws), wrong


def said():
    """Is what stands behind each open check what broken.lsr says, and is nothing else open?"""
    path = HERE / "broken.lsr"
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "stops", path, "--inputs"], capture_output=True, text=True).stdout
    want = {n: line.split("//!")[1].strip() for n, line in enumerate(path.read_text().split("\n"), 1) if "//!" in line}
    got = {int(n): rest for n, rest in re.findall(r"^    broken\.lsr:(\d+): (.*)", done, re.M)}
    return [f"broken.lsr:{n}: wanted {want.get(n)}, and it says {got.get(n)}" for n in sorted(want.keys() | got.keys()) if want.get(n) is None or not got.get(n, "").endswith(want[n])] + ([] if want else ["broken.lsr says nothing"])


def page():
    """Does it say to the program in the guide what the guide says that it does?"""
    program, answer = re.search(r"^## An input that breaks it$.*?^```lsr\n(.*?)^```$.*?^```text\n(.*?)^```$", (HERE.parent / "guide/proofs.md").read_text(), re.S | re.M).groups()
    with tempfile.TemporaryDirectory() as folder:
        Path(folder, "shop.lsr").write_text(program)
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "stops", "shop.lsr", "--inputs"], cwd=folder, capture_output=True, text=True).stdout
    return [f"guide/proofs.md shows `{line.strip()}`, and that isn't said" for line in answer.splitlines() if line not in done.splitlines()]


def main():
    found = tried = 0
    wrong = [] if sys.argv[1:] else said() + page()
    for file in sys.argv[1:] or FILES:
        a, b, bad = one(file)
        found, tried, wrong = found + a, tried + b, wrong + bad
    print("\n".join(wrong[:12]))
    print(f"{found} inputs, {tried} of them written as a law, and {len(wrong)} of these don't stop where they should")
    return bool(wrong) or tried < 0.6 * found or tried < 100


if __name__ == "__main__":
    sys.exit(main())
