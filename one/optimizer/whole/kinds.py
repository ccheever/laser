"""The example with M more kinds of instructions, each with a cheaper twin and a rule: kinds.py M FOLDER"""
import sys, shutil
from pathlib import Path
M, at = int(sys.argv[1]), Path(sys.argv[2])
shutil.rmtree(at, ignore_errors=True); at.mkdir()
for n in "small checked sums right both theorem".split(): shutil.copy(Path(__file__).resolve().parent / f"{n}.lsrr", at)
def edit(n, *pairs):
    s = (at / f"{n}.lsrr").read_text()
    for a, b in pairs:
        assert s.count(a) == 1, a; s = s.replace(a, b)
    (at / f"{n}.lsrr").write_text(s)
arms = "".join(f"\t\t{19 + k}: return u64((low(x) +% low(y)) ^ {7 * k + 5})\n\t\t{19 + M + k}: return u64({7 * k + 5} ^ (low(y) +% low(x)))\n" for k in range(M))
edit("small", ("		_: return i.k\ninline fn low", arms + "		_: return i.k\ninline fn low"))
rules = "".join(f"\t\t{19 + k}: return h == SAME and j.op == {19 + M + k} and j.a == i.b and j.b == i.a and ha == SAME and hb == SAME\n" for k in range(M))
edit("checked", ("	if i.op >= ADDI or j.op == K or j.op > SHIFT or", f"	if i.op >= ADDI and (i.op < 19 or i.op >= {19 + M}) or j.op == K or j.op >= {19 + 2 * M} or"),
     ("op == ADDI or op == LESSI\n", "op == ADDI or op == LESSI or op >= 19\n"), ("		_: return false\n// What is known", rules + "		_: return false\n// What is known"))
