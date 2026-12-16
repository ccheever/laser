"""Replay surviving kmutate changes against the expanded test set in scratch."""
import csv, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path as P

# The TSV has no column offsets. Try every matching operator when a line
# contains several occurrences, even if the sweep sampled only one.
for name in sys.argv[1:]:
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as td:
        root=P(td)/"copy"
        shutil.copytree(".",root)
        path=root/(name+".lsrk")
        source=path.read_text().splitlines(keepends=True)
        command=[sys.executable,"-B","oracle/focused.py",name]
        screen=name in ("refresh","config","frame","browser","transport")
        if screen:
            command=[sys.executable,"-B","oracle/screen.py","all"]
        elif name in ("session","flow","install"):
            # Include the controller traces, with the full effect interpreter.
            command=[sys.executable,"-B","oracle/run.py","replay"]
        def run():
            p=subprocess.run(command,cwd=root,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
            if screen:
                if p.returncode==0:
                    assert re.fullmatch(r"all [1-9][0-9]* passed\n",p.stdout)
                    return 0
                assert "failed test_oa_" in p.stdout,p.stdout[-600:]
                return 1
            try:
                r=json.loads(p.stdout)
            except ValueError:
                raise RuntimeError(p.stdout[-1200:])
            assert r["ok"]==(p.returncode==0)
            return r["failed"]
        assert run()==0
        seen=set()
        with open(f"oracle/sweeps/{name}.tsv") as f, open(f"oracle/sweeps/{name}.recheck.tsv","w") as output:
            print("file","line","offset","was","became","failures",sep="\t",file=output)
            for row in csv.DictReader(f,delimiter="\t"):
                if row["result"]!="SURVIVED": continue
                i=int(row["line"])-1
                line=source[i]
                assert line.strip().startswith(row["source"]),line
                old,new=row["was"],row["became"]
                pattern=re.escape(old)
                if old.isidentifier(): pattern=r"\b"+pattern+r"\b"
                matches=list(re.finditer(pattern,line))
                assert matches,line
                for match in matches:
                    key=(name,i+1,match.start(),old,new)
                    if key in seen: continue
                    seen.add(key)
                    changed=line[:match.start()]+("" if new=="(removed)" else new)+line[match.end():]
                    path.write_text("".join(source[:i]+[changed]+source[i+1:]))
                    failed=run()
                    print(*key,failed,sep="\t",file=output,flush=True)
                    if not failed: print("survived",*key,flush=True)
