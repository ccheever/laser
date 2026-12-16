# Apply each surviving kmutate fault to a copy of HEAD's crate and run
# oracle/kcheck.sh there. Every occurrence of `was` on the line is tried.
import csv, os, re, subprocess, sys, tempfile, shutil
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
L = Path("/home/ccheever/k-port/lanes/cli-governs")
S = L / "scratch"; KM = S / "kmutate"; base = S / "recheck/base"
shift = {"lib.lsrk": lambda n: n - 3 if n > 40 else n}   # op 11's three lines left
rows = []
for f in sys.argv[1:]:
    for r in csv.DictReader(open(KM / f"{f}.tsv"), delimiter="\t"):
        if r["result"] == "SURVIVED":
            rows.append(r)
def variants(r):
    file = r["file"]; n = shift.get(file, lambda n: n)(int(r["line"]))
    lines = (base / file).read_text().split("\n")
    line = lines[n - 1]
    src = r["source"].strip()
    if line.strip() != src:
        return n, None
    out = []
    for m in re.finditer(re.escape(r["was"]), line):
        a, z = m.span()
        # whole-token for words
        if r["was"].isalnum() and ((a > 0 and (line[a-1].isalnum() or line[a-1] == "_")) or (z < len(line) and (line[z].isalnum() or line[z] == "_"))):
            continue
        new = lines[:]; new[n - 1] = line[:a] + r["became"] + line[z:]
        out.append("\n".join(new))
    return n, out
def run(r):
    n, vs = variants(r)
    if vs is None:
        return r, n, "line moved"
    results = []
    for text in vs:
        d = Path(tempfile.mkdtemp(dir=S / "recheck"))
        shutil.copytree(base, d / "c")
        (d / "c" / r["file"]).write_text(text)
        p = subprocess.run(["bash", "oracle/kcheck.sh"], cwd=d / "c", capture_output=True, timeout=900,
                           env=dict(os.environ, TMPDIR=str(d)))
        results.append("SURVIVED" if p.returncode == 0 else "caught")
        shutil.rmtree(d)
    return r, n, ",".join(results) or "no occurrence"
with ThreadPoolExecutor(3) as ex:
    for r, n, res in ex.map(run, rows):
        print(f"{r['file']}\t{r['line']}->{n}\t{r['was']}\t{r['became']}\t{res}", flush=True)
