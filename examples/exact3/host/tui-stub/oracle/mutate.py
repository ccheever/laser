"""Run focused kmutate jobs against the same committed Rust answers."""
from pathlib import Path
import csv, os, re, shutil, subprocess, sys
dest=Path(os.environ["TMPDIR"])/"mutations"
dest.mkdir(parents=True,exist_ok=True)
vectors=Path("oracle/vectors.txt").read_text()
groups={"status":("status",),"shape":("shape",),"hot":("hot",),"metrics":("metric",),"ring":("ring",),"wake":("wake",),"labels":("labels","diagnostics")}
known={(r["file"],r["line"],r["change"]) for r in csv.DictReader(open("mutation-survivors.tsv"),delimiter="\t")}
fail=[]
for name in sys.argv[1:] or groups:
    file=Path("reload")/(name+".lsrk")
    root=dest/name
    root.mkdir(exist_ok=True)
    shutil.copyfile(file,root/file.name)
    if name=="hot": shutil.copyfile("types.lsrk",root/"types.lsrk")
    prior=Path("types.lsrk").read_text()
    if name=="hot": prior=""
    if name=="metrics": prior+=Path("vendor/base/text.lsrk").read_text()
    if name=="labels":
        prior+="\n".join(p.read_text() for p in sorted(Path('vendor').rglob("*.lsrk")))
    (root/"prior.txt").write_text(prior)
    suite=Path("oracle",file.name).read_text()
    suite+="".join(case for case in re.split("(?=pub fn test_)",vectors)
                   if any(case.startswith("pub fn test_tui_"+p) for p in groups[name]))
    (root/"expected.txt").write_text(suite)
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+=f'cat prior.txt {file.name} expected.txt > cases.lsrk && "$LASER" test cases.lsrk'
    report=dest/(name+".tsv")
    report.unlink(missing_ok=True)
    p=subprocess.run(["kmutate",file.name,"--root",".","--run",cmd,"--out",report],cwd=root)
    rows=list(csv.DictReader(report.open(),delimiter="\t"))
    assert rows and p.returncode in (0,1)
    for row in rows:
        key=(str(file),row["line"],row["was"]+" to "+row["became"])
        if row["result"]!="refused" and (row["result"]!="SURVIVED" or key not in known):
            fail.append(key)
if fail:
    raise SystemExit(str(fail))
