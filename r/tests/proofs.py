"""What `check` says of the laws in proofs.lsrr, and what the prover says if it is asked alone: runs find most mistakes first, and would hide one of its own.

Behind each law stands what is true of it: `proved`, `open` (it is so, and nobody has shown it), `wrong` (some input breaks it), `hidden` (the same, but no run finds that input) or `nothing` (nothing gets to
what it asserts). A `wrong`, `hidden` or `nothing` that comes back as proved is a mistake in the prover, and an `open` one has to be marked anew."""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import laser  # noqa: E402
import stops  # noqa: E402

SECONDS = 60


def alone(path, laws):
    """The laws that the prover has nothing against, nor against anything under them."""
    x = stops.look(laser.CBMC, path, [], (), SECONDS, room=None, laws=sorted(laws))
    return {n for n in laws if n not in x.told and not any(k in x.told for k in x.g.under(n))}


def main(names):
    import subprocess as sp
    bad = 0
    for name in names or ["proofs.lsrr"]:
        path = HERE / name
        want = dict(re.findall(r"^law (\w+)\(.*//! (proved|open|wrong|hidden|nothing)\b", path.read_text(), re.M))
        if odd := [n for n in re.findall(r"^law (\w+)\(.*//!", path.read_text(), re.M) if n not in want]:
            sys.exit(f"{name}: nobody here knows what stands behind {', '.join(odd)}")
        got = alone(path, want)
        said = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "check", path, "--seconds", str(SECONDS)], capture_output=True, text=True).stdout
        words = {n: re.search(rf"^{n}: (.*)", said, re.M) for n in want}
        if "a mistake in the tool" in said:
            bad = 1
            print(f"{name}: {said}")
        for n, is_ in want.items():
            word = words[n][1] if words[n] else "nothing at all"
            fine = {"proved": word[:6] == "proved", "open": n not in got and word[:9] in ("not found", "all cases"), "hidden": n not in got and word[:9] == "not found", "wrong": n not in got and word[:3] not in ("pro", "all", "not"),
                    "nothing": word[:3] == "not" and "o run got to" in word}[is_]
            if not fine:
                bad = 1
                print(f"{name}: {n} is {is_}, and the prover {'takes it' if n in got else 'does not take it'}. `check` says: {word}")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
