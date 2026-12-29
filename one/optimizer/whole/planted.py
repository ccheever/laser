"""Twelve wrong rules. Each has to be refused by the proof: planted.py [N...]"""
import re, subprocess as sp, sys, os, shutil, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
here = Path(__file__).resolve().parent; TOOL = here.parents[2] / "r/laser.py"; S = Path(tempfile.mkdtemp())
W = [
 ("a guard is dropped whatever shape is known", "checked", " and now.k == low(i.k) and now.k != NONE\n", "\n", "effect_right sees_right"),
 ("a guard is dropped for another object", "checked", "now.kind == HAS_SHAPE and now.a == i.a and now.k == low", "now.kind == HAS_SHAPE and now.k == low", "effect_right"),
 ("a load takes what is known of another field", "checked", " and now.k == u32(i.k & 3) and now.b == j.a", " and now.b == j.a", "effect_right"),
 ("a store to the same field of another object forgets nothing", "checked", "(i.op != STORE or later.k & 3 != u32(i.k & 3))", "(i.op != STORE or later.k & 3 != u32(i.k & 3) or later.a != i.a)", "known_right"),
 ("a call forgets nothing", "checked", "if later != now or i.op == CALL: return false", "if later != now: return false", "known_right"),
 ("another shape for some object forgets nothing", "checked", "return i.op != SHAPE        //", "return i.op != SHAPE or later.a != i.a        //", "known_right"),
 ("a value that is made again in a loop forgets nothing", "checked", "	if new and later.a == n: return false", "	if new and later.a == n and now != later: return false", "known_right"),
 ("whole numbers are added although one operand is none", "checked", "ADD: return h == INT and j.op == ADDI and j.a == i.a and j.b == i.b and ha == INT and hb == INT", "ADD: return h == INT and j.op == ADDI and j.a == i.a and j.b == i.b and ha == INT", "effect_right"),
 ("a shift for a product with something else", "checked", " and a.k == u64(1) << u32(j.k)", " and a.k == u64(j.k)", "effect_right"),
 ("a call whose value nobody wants is dropped", "checked", "	if h == GONE and has_value(i.op) and i.op != CALL: return j.op == NOP or j == i", "	if h == GONE and has_value(i.op): return j.op == NOP or j == i", "effect_right"),
 ("what the first program needs after leaving isn't kept", "checked", " and kept(i, how[n], how[i.a], how[i.b])", "", "itself_fits"),
 ("nobody checks what is known where a jump goes", "checked", "if may_jump(i.op) and (i.c >= p.len or not follows(know[n], i, n, know[i.c]))", "if may_jump(i.op) and i.c >= p.len", "goes_on"),
]
def one(k):
    what, f, a, b, fns = W[k]
    at = S / str(k); at.mkdir()
    for x in here.glob("*.lsrr"): shutil.copy(x, at)
    s = (at / f"{f}.lsrr").read_text(); assert s.count(a) == 1, (k, s.count(a)); (at / f"{f}.lsrr").write_text(s.replace(a, b))
    p = sp.run(["python3", "-B", str(TOOL), "stops", "theorem.lsrr", *fns.split(), "--seconds", "20"], cwd=at, capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(at / "k")}).stdout
    no = re.findall(r"^\s+(\S+:\d+: .*)$", p, re.M); return k + 1, what, no or p[-300:]
missed = 0
with ThreadPoolExecutor(4) as pool:
    for k, what, no in pool.map(one, [int(x) - 1 for x in sys.argv[1:]] or range(len(W))):
        print(k, "REFUSED" if isinstance(no, list) else "NOT NOTICED", what, "|", "; ".join(no)[:150] if isinstance(no, list) else no, flush=True)
        missed += not isinstance(no, list)
shutil.rmtree(S)
sys.exit(bool(missed))
