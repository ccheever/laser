"""Rerun only selected survivors, with positive controls."""
from pathlib import Path
import csv, os, subprocess, json
from row_sweep import assemble, stripped, complete
laser=os.environ["LASER"]
d=Path(os.environ["TMPDIR"])/"ks-color-survivors"
d.mkdir(exist_ok=True)
def test(unit,src,empty,negative):
    p=d/"style.lsrk"
    p.write_text(src)
    if empty:
        subprocess.run([laser,"build",p,"--release","--emit-abi",d,"--static-lib",d/"libstyle.a","--json"],check=True,stdout=subprocess.DEVNULL)
        subprocess.run(["rustc","--edition=2021","--crate-type=rlib",d/"style.rs","-Lnative="+str(d),"-lstatic=style","--out-dir",d],check=True)
        subprocess.run(["rustc","--edition=2021","oracle/scope_empty.rs" if unit=="scopes" else "oracle/empty.rs","--extern","style="+str(d/"libstyle.rlib"),"-o",d/"empty"],check=True)
        r=subprocess.run([d/"empty"],text=True,capture_output=True)
        assert (r.returncode!=0)==negative, r.stderr
        if negative: assert "panicked" in r.stderr, r.stderr
        return "empty ABI rejected" if negative else "empty ABI passed"
    result=subprocess.run([laser,"test",p,"--json"],capture_output=True,text=True,timeout=350)
    report=json.loads(result.stdout)
    assert (result.returncode!=0)==negative,report
    complete(report,[p],negative)
    return [t["name"] for t in report["entries"][0]["tests"] if t["status"]==("failed" if negative else "passed")]

for unit in os.environ.get("KS_RECHECK","holders registry lifetime traversal marks scopes declarations").split():
    body=assemble(unit)
    p=Path(unit+".lsrk")
    raw=p.read_text()
    tested=set()
    for r in csv.DictReader((Path(os.environ["S"])/(unit+".tsv")).open(),delimiter="\t"):
        if r["result"]!="SURVIVED":continue
        empty=(unit,r["line"]) in (("declarations","11"),("scopes","23"))
        if empty not in tested:
            print(unit,"control",test(unit,body,empty,False),flush=True)
            tested.add(empty)
        lines=raw.splitlines(True)
        i=int(r["line"])-1
        assert lines[i].strip()==r["source"] and r["was"] in lines[i]
        # TSV identifies a line. Exercise every occurrence if ambiguous.
        import re
        original=lines[i]
        for m in re.finditer(re.escape(r["was"]),original):
            lines[i]=original[:m.start()]+r["became"]+original[m.end():]
            new=body.replace(stripped(p),re.sub('^from .* import .*$', '', ''.join(lines), flags=re.M))
            assert new!=body
            print(unit,r["line"],r["was"],r["became"],test(unit,new,empty,True),flush=True)
