"""The optimizer in one/optimizer/whole. Its theorem is proved with nothing kept, a few wrong rules are refused, and random programs do the same before and after: optimizer.py [all]
`all` also plants the other wrong rules, which takes minutes."""
import os, re, subprocess as sp, sys, tempfile
from pathlib import Path
R = Path(__file__).resolve().parents[1]; AT = R.parent / "one/optimizer/whole"
def laser(*args, k):
    p = sp.run([sys.executable, "-B", str(R / "laser.py"), *args], cwd=AT, capture_output=True, text=True, env={**os.environ, "LASER_CACHE": k}); return p.returncode, p.stdout + p.stderr
bad = ""
with tempfile.TemporaryDirectory() as k:
    code, out = laser("stops", "theorem.lsrr", "--in", "small,checked,sums,right,both,theorem", "--seconds", "60", k=k)
    m = re.search(r"(\d+) of (\d+) functions fail no check", out)
    if not m or m[1] != m[2] or int(m[2]) < 60: bad += "the theorem isn't shown:\n" + out[-1500:]
    code, out = laser("ask", "tried.lsrr", k=k)
    if code: bad += "random programs:\n" + out[-1500:]
p = sp.run([sys.executable, "-B", str(AT / "planted.py"), *([] if sys.argv[1:] == ["all"] else ["4", "7", "11"])], capture_output=True, text=True)
if p.returncode: bad += "a wrong rule isn't noticed:\n" + p.stdout + p.stderr
print(bad or "ok"); sys.exit(bool(bad))
