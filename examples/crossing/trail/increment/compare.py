"""Compare generated proofs in completed Trail writer replays."""
# @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
from hashlib import sha256
from pathlib import Path
import re
import sys


def invariant(path):
    # Preserve every byte except the three literal lists from the K quote.
    # In particular the portable source, coverage theorem and positions
    # computed *from* the labels are part of the comparison.
    body = path.read_bytes()
    for prefix in (b"words : List Nat", b"labels : List Nat",
                   b"machineLabels : List (List Nat \xc3\x97 Nat)"):
        pattern = rb"(?m)^(def " + re.escape(prefix) + rb" := )\[[\d ,()\[\]]+\]$"
        body, n = re.subn(pattern, rb"\1[]", body)
        if n != 1:
            raise ValueError((path, prefix, n))
    return body


def compare(roots):
    if len(roots) < 2:
        raise ValueError("supply at least two replay roots")
    for module in ("ElmLoop", "FirLoop"):
        files = [d/"reopen/loops/source"/(module+".lean") for d in roots]
        reference = invariant(files[0])
        if len({p.read_bytes() for p in files}) < 2:
            raise ValueError(module+" needs two different quotes")
        for p in files[1:]:
            if invariant(p) != reference:
                raise ValueError(f"{p} differs outside K words and labels")
        print(module, len(files), "quotes, common proof", sha256(reference).hexdigest())
    base = roots[0]/"reopen/loops"
    inherited = (base/"inherited").read_bytes()
    for d in roots:
        folder = d/"reopen/loops"
        if (folder/"inherited").read_bytes() != inherited:
            raise ValueError(f"{folder} differs in inherited modules")
        for module in inherited.decode().split():
            name = module+".olean"
            if not (folder/name).samefile(base/name):
                raise ValueError(f"{folder} rebuilt {module}")
    print(len(inherited.split()), "shared objects")


if __name__ == "__main__":
    compare([Path(s) for s in sys.argv[1:]])
