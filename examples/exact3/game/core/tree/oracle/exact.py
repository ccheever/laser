"""Rebuild the faults of a kmutate sweep at their exact offsets (kmutate names
the line, not the column) and write each accepted or timed-out one as a whole mutated file.

    python3 oracle/exact.py "$(command -v kmutate)" <tree> <sweep.tsv> <out-dir> [seed] [max]

The seed and max must be those of the sweep (oracle/faults.sh: 1 and 30)."""
import sys, random, csv, os
from importlib.machinery import SourceFileLoader
from importlib.util import spec_from_loader, module_from_spec
kpath, tree, tsv, out = sys.argv[1:5]
seed = int(sys.argv[5]) if len(sys.argv) > 5 else 1
cap = int(sys.argv[6]) if len(sys.argv) > 6 else 30
loader = SourceFileLoader("kmutate", kpath); spec = spec_from_loader("kmutate", loader)
km = module_from_spec(spec); loader.exec_module(km)
rows = list(csv.DictReader(open(tsv), delimiter="\t"))
rel = rows[0]["file"]
src = open(os.path.join(tree, rel)).read()
rng = random.Random(seed); picked = []
for cls in (1, 2, 3):
    group = [f for f in km.faults(src) if f[0] == cls]; rng.shuffle(group); picked += group
picked = picked[:cap]
made = []
for i, (cls, s, e, rep) in enumerate(picked):
    ln = src.count("\n", 0, s) + 1
    made.append((ln, i, cls, s, e, rep))
made.sort(key=lambda m: m[0])  # kmutate sorts its rows by line, stably
assert len(made) == len(rows), (len(made), len(rows))
os.makedirs(out, exist_ok=True)
for (ln, i, cls, s, e, rep), row in zip(made, rows):
    assert str(ln) == row["line"] and src[s:e].strip() == row["was"], (ln, row)
    if row["result"] not in ("SURVIVED", "timeout"): continue
    text = src[:s] + rep + src[e:]
    name = f"{rel.replace('/','_')}.{ln}.{i}"
    open(os.path.join(out, name), "w").write(text)
    line = text.splitlines()[ln - 1].strip()
    print(f"{name}\t{rel}\t{row['source']}\t=>\t{line}")
