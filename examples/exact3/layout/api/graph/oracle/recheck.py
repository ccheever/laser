"""Re-run the recorded kmutate survivors against added regressions."""
import json, csv, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

os.environ["GRAPH_API"]=str(Path.cwd().parent)
for group in sys.argv[1:]:
    # For damaged allocation metadata, stop at the very first allocation.
    # Following the corrupted chain in a later test can loop indefinitely.
    os.environ["GRAPH_FOCUS"]="growth" if group=="lifetime" else group
    out=Path(os.environ["CARGO_TARGET_DIR"])/"graph"
    out.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=out) as td:
        root=Path(td)/"graph"
        shutil.copytree(".",root)
        def run():
            p=subprocess.run([sys.executable,"-B","oracle/mutant.py"],cwd=root,capture_output=True,text=True,timeout=60)
            data=json.loads(p.stdout)
            assert data["ok"] or data["failed"]>0, (p.stdout,p.stderr)
            print(data)
            return p
        assert run().returncode==0
        with Path(os.environ.get("GRAPH_REPORT","oracle/km.tsv")).open() as f:
            for row in csv.DictReader(f,delimiter="\t"):
                if row["file"]!=group+".lsrk" or row["result"]=="refused": continue
                path=root/row["file"]
                lines=Path(row["file"]).read_text().splitlines(True)
                n=int(row["line"])-1
                src=lines[n]
                assert src.strip()==row["source"] and row["was"] in src
                for m in re.finditer(re.escape(row["was"]),src):
                    lines[n]=src[:m.start()]+row["became"]+src[m.end():]
                    path.write_text("".join(lines))
                    print(group,n+1,lines[n].strip())
                    result=run()
                    assert result.returncode!=0, "SURVIVED"
                    print("rejected")
                path.write_text(Path(row["file"]).read_text())
