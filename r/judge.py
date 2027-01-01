"""Is a block right? The checker in `blocks/` writes the questions, a solver looks for answers, and the checker judges them.

Nothing here is trusted: the checker says yes only if each certificate is one.

A certificate can take 40 MB. So all of that is in a temporary folder, and what stays in LASER_CACHE is what the checker said about this very text, with the
C that it gave: a few KB. What lies in `blocks/kept` came along with the compiler, and nobody writes there. Whoever could write a wrong yes into one of them could change the compiler as well. To keep the certificates, for somebody who wants
to judge them again elsewhere, say where: LASER_PROOFS=folder."""
import hashlib, os, subprocess as sp, tempfile
from concurrent.futures import ThreadPoolExecutor
from contextlib import suppress
from pathlib import Path

from clock import WALL, limited
from disk import cache, keep

BUILD = "the checker is not built, or older than this compiler. Run `lake build` in r/blocks"
HERE = Path(__file__).resolve().parent / "blocks"
TOOL = HERE / ".lake/build/bin/blocks"
NOT = {}                                                    # what it did not say yes to since this started: `build` may ask twice
KEPT = os.environ.get("LASER_BLOCKS")                       # for somebody who wants them all in a folder of their own, without a limit


def solver():
    return Path(sp.run(["lean", "--print-prefix"], cwd=HERE, capture_output=True, text=True, check=True).stdout.strip()) / "bin/cadical"


def proved(g, name, blocks):
    """Blocks of turns for the one loop in a function: they ship if the checker says that the loop does what it does without them. If
    not, it says why."""
    from lower import Beyond, Program
    from syntax import Wrong
    try:
        core = Program(g, g.decls[name], [(b[3], b[4]) for b in blocks])
        text = core.text()
    except Beyond as e:
        return f"the core has no place for {e}"
    except (Wrong, LookupError, TypeError, ValueError, AttributeError) as e:      # nobody has looked at the program yet. If the mistake is there, it is told of when the plain loop is compiled
        return f"there is a mistake in it, or in the compiler: {e!r}"
    say, _, c = ask(text, name=f"loop_{name}")
    if not c:
        return core.named(say)
    g.shown[name] = core, c


def ask(text, seconds=20, at=None, eager=False, name="loop"):
    """`yes`, or why not: `differs` and in what, or `no answer`. Then the folder with it all, and after a yes the C, a function with this name.
    With `eager` one difference is enough."""
    if not TOOL.exists() or b"only reads there" not in (tool := TOOL.read_bytes()):      # what it says since 2026-12-31, see `Read.strays` in Main.lean
        return BUILD, None, ""
    if at:
        return answer(text, seconds, Path(at), eager, name)
    key = hashlib.sha256(b"\0".join([text.encode(), tool, name.encode()])).hexdigest()[:32]
    said, proofs = Path(KEPT or cache()) / f"{key}.yes", os.environ.get("LASER_PROOFS")
    for f in () if proofs else (said, HERE / "kept" / said.name):
        with suppress(OSError):
            say, _, c = f.read_text().partition("\n")
            with suppress(OSError):
                os.utime(f)                                 # what was used longest ago goes first
            return say, None, c
    if proofs:
        return answer(text, seconds, Path(proofs) / key, eager, name)
    if key in NOT:
        return NOT[key], None, ""
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        say, _, c = answer(text, seconds, Path(d), eager, name)
    if say.startswith("yes") and c:
        if KEPT:
            said.parent.mkdir(parents=True, exist_ok=True)
            new = said.with_suffix(f".{os.getpid()}")
            new.write_text(f"{say}\n{c}")
            new.replace(said)                               # all of it or nothing
        else:
            keep(said, f"{say}\n{c}".encode())
    if not c:
        NOT[key] = say
    return say, None, c


def answer(text, seconds, at, eager, name):
    program = at / "program"
    at.mkdir(parents=True, exist_ok=True)
    program.write_text(text)
    done = sp.run([TOOL, "ask", program, at], capture_output=True, text=True)
    if done.returncode:
        return f"not read: {done.stderr.strip()}", at, ""
    n, *about = done.stdout.splitlines()
    cadical, n = solver(), int(n)

    def run(k, form, seconds):
        return sp.run(limited([cadical, "--unsat", "--lrat", "--quiet", "--shrink=0", "--binary=0", "-t", str(WALL * seconds), at / f"{k}.{form}", at / f"{k}.lrat"], seconds), capture_output=True, text=True).returncode

    def trim(k, form):
        """Keep the steps of a certificate that lead to its end. What is left out was never needed."""
        path = at / f"{k}.lrat"
        steps, order, last = {}, [], None
        for line in path.read_text().splitlines():
            first, _, rest = line.partition(" ")
            if rest.startswith("d"):
                continue
            lits, _, hints = rest.partition(" 0 ") if not rest.startswith("0 ") else ("", "", rest[2:])
            steps[first] = line, hints.split()[:-1]
            order.append(first)
            if not lits:
                last = first
                break
        keep = {last}
        for n in reversed(order):
            if n in keep:
                keep.update(h.lstrip("-") for h in steps[n][1])
        with open(at / f"{k}.{form or 'cnf'}") as f:       # the judge counts on: after the clauses of the question comes the first step
            now = int(f.readline().split()[3])
        new, out = {}, []
        for n in order:
            if n in keep:
                now += 1
                new[n] = str(now)
                lits = steps[n][0].partition(" ")[2]
                lits = lits[:lits.index(" 0 ") + 3] if not lits.startswith("0 ") else "0 "
                out.append(f"{now} {lits}{' '.join(('-' if h[0] == '-' else '') + new.get(h.lstrip('-'), h.lstrip('-')) for h in steps[n][1])} 0\n")
        path.write_text(form + "".join(out))

    def one(k):
        if not (at / f"{k}.cnf").exists():                  # `Sums.lean` can tell by itself
            return 20
        try:
            return shown(k)
        finally:                                            # they are as large as the proofs
            (at / f"{k}.cnf").unlink()
            (at / f"{k}.alone").unlink()

    def shown(k):
        """Most of what is asked about values needs nothing that is known, and is easier without it."""
        if eager and 10 in found:
            return 20
        if run(k, "alone", max(1, seconds // 10)) == 20:
            trim(k, "alone")
            return 20
        got = run(k, "cnf", seconds)
        found.add(got)
        if got == 20:
            trim(k, "")
        return got

    found = set()
    with ThreadPoolExecutor(8) as pool:
        got = list(pool.map(one, range(n)))
    if 10 in got:
        return f"differs. {about[got.index(10)]}", at, ""
    if any(r != 20 for r in got):
        return f"no answer after {seconds} s. {next(a for a, r in zip(about, got) if r != 20)}?", at, ""
    return judged(program, at, name)


def judged(program, at, name):
    say, _, c = sp.run([TOOL, "judge", program, at, name], capture_output=True, text=True).stdout.partition("\n")
    return (f"yes, but {c.strip()}", at, "") if c.startswith("no C") else (say or "the checker broke", at, c)
