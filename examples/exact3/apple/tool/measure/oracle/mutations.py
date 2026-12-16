from pathlib import Path
import csv, hashlib, json, os, subprocess

def sweep(work, version):
    summary={}
    policies=Path("mutation-survivors.tsv")
    with policies.open() as f:
        reasons=list(csv.DictReader(f,delimiter="\t"))
    for path in Path("order").read_text().splitlines():
        if path.startswith("vendor/"): continue
        digest=hashlib.sha256(version.encode())
        for item in [*Path("order").read_text().splitlines(),"order","check.sh","oracle/check.py",
                     "oracle/mutations.py","oracle/wasm.js","oracle/vectors.jsonl",*sorted(Path("vendor").rglob("*.lsrk"))]:
            digest.update(Path(item).read_bytes())
        output=work/(path+".tsv")
        cmd=["kmutate",path,"--root",".","--jobs","2","--max","12","--seed","19","--out",str(output),
             "--run","./check.sh mutant"]
        status=subprocess.run(cmd,env=dict(os.environ,MEASURE_MUTATE=path)).returncode
        if status not in (0,1): raise RuntimeError(path)
        with output.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        assert rows
        print(rows[:1])
        summary[path]=dict(hash=digest.hexdigest(),command=" ".join(cmd[:10]),sample=len(rows),rows=rows)
    Path("mutations.json").write_text(json.dumps(summary,indent=2)+"\n")
    return summary
