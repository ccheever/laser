"""Runs the list in `blocks.py`, which was written before the checker and stays as it is. python3 -B tests/check_blocks.py [WORD …]"""
import re, sys, tempfile, time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import blocks, judge, lower
from program import Program

TEXT = (HERE / "blocks.lsrr").read_text()


def asked(what):
    """What the checker says about one block in a text."""
    name, k, text, eager = what
    start = time.time()
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "p.lsrr")
        p.write_text(text)
        g = Program(p)
        if g.errors:
            return f"NOT A PROGRAM: {g.errors[0].what}", 0
        turns, block = next((b[3], b[4]) for b in g.turned[name] if k in (None, b[3]))
        try:
            p = lower.Program(g, g.decls[name], [(turns, block)])
            say = judge.ask(p.text(), 20, Path(d, "at"), eager)[0]
            say = p.named(say) + ", early" * (say == "yes" and p.early)
        except lower.Beyond as e:
            say = f"NOT IN THE CORE: {e}"
    return say, time.time() - start


def changed(m):
    head, old, new, _ = m
    name, k = head.split()
    before, block = TEXT.split(f"\nfast {name} {k}:\n")
    end = min((i for i in (block.find("\n" + w) for w in ("pub fn", "fast", "record", "//", "fn", "\n")) if i >= 0), default=len(block))
    assert old in block[:end + 1], m
    return name, int(k), f"{before}\nfast {name} {k}:\n{block[:end + 1].replace(old, new, 1)}{block[end + 1:]}", True


if __name__ == "__main__":
    todo = [(f"{n} {k}", (n, k, TEXT, False), "yes, early" if n in blocks.EARLY else "yes") for n, k in blocks.RIGHT]
    todo += [(f"{m[0]}: {m[3] or 'the same: ' + m[2].strip()}", changed(m), "yes" if m[3] is None else "differs") for m in blocks.WRONG]
    todo += [(n, (re.search(r"^fast (\w+)", t, re.M)[1], None, t, True), "differs") for n, t in blocks.WHOLE.items()]
    todo, bad = [t for t in todo if not sys.argv[1:] or any(w in t[0] for w in sys.argv[1:])], 0
    with ProcessPoolExecutor(4) as pool:
        for (what, _, want), (say, took) in zip(todo, pool.map(asked, [t[1] for t in todo])):
            ok = say == want if want == "yes, early" else say.startswith(want) and (want != "yes" or "early" not in say or "find" in what)
            bad += not ok
            print(f"{'' if ok else 'WRONG '}{what}: {say} ({took:.1f} s)", flush=True)
    print(f"{len(todo) - bad} of {len(todo)} as they should be")
    sys.exit(bad > 0)
