"""Replay the same traces in each independent kmutate copy."""
import csv, os, subprocess, tempfile
from pathlib import Path

def run():
    root=Path.cwd()
    out=Path(tempfile.mkdtemp(dir=os.environ["TMPDIR"],prefix="checks-audit-"))
    print(out,flush=True)
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; python3 oracle/check.py mutant'
    expected=set()
    with open("mutation-survivors.tsv") as f:
        for r in csv.DictReader(f,delimiter="\t"):
            assert r["reason"]
            expected.add((r["file"],r["line"],r["was"],r["became"]))
    seen=set()
    for name in Path("sources.txt").read_text().splitlines():
        log=out/(name+".timeout")
        path=out/(name+".tsv")
        r=subprocess.run(["kmutate",name,"--root",".","--max","40","--seed","1","--jobs","1",
                          "--run",cmd,"--out",path],env=dict(os.environ,CT_TIMEOUTS=str(log)))
        assert r.returncode in (0,1) and path.is_file()
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
        if name=="terms.lsrk" and not rows:
            assert r.returncode==0
            subprocess.run([os.sys.executable,"oracle/check.py","literal-audit"],check=True)
            print(name,"0 kmutate edits, 11 literal suffix edits rejected",flush=True)
            continue
        assert rows and all(t["result"] in ("SURVIVED","refused") and t["file"]==name for t in rows)
        kept=[(t["file"],t["line"],t["was"],t["became"]) for t in rows if t["result"]=="SURVIVED"]
        seen.update(kept)
        print(name,len(rows),"seeded",len(kept),"survived",len(log.read_text().splitlines()) if log.exists() else 0,"timeouts",flush=True)
    assert seen==expected,(seen-expected,expected-seen)
if __name__=="__main__":run()
