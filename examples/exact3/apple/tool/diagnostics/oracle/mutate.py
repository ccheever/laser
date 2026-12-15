"""Seed isolated faults. A clean run of exactly the same Wasm replay must pass first."""
from join import joined
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

work=Path(os.environ["TMPDIR"])
MAX=40
decoders={"schema.lsrk","decode.lsrk"}

def trial():
    tests=Path("assertions.txt").read_text()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)/"survey.lsrk"
        path.write_text(joined()+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
        status=subprocess.call([os.environ["LASER"],"build",str(path),"--lean","--dev",
                                "--target=wasm32","-o",str(path.with_suffix(".wasm"))])
        if status: return status
        return subprocess.call(["node","oracle/wasm.js",str(path.with_suffix(".wasm")),
                                str(tests.count("pub fn test_at_"))])

def survey(files=()):
    from check import replay, probes, unit_tests
    results={}
    unresolved=[]
    with open("mutation-survivors.tsv") as f:
        explained={(r["file"],r["line"],r["mutation"]) for r in csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE)}
    order=Path("order").read_text().splitlines()
    import wire
    from check import literal
    for stage in ("api","decode","wire"):
        decoder=stage=="decode"
        group=[p for p in order if not p.startswith("vendor/") and p!="unicode.lsrk"
               and ("wire" if p=="wire.lsrk" else "decode" if p in decoders else "api")==stage and (not files or p in files)]
        if not group: continue
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            root=Path(tmp)/"copy"
            shutil.copytree(".",root)
            # Only the raw envelope decoder imports the base JSON stack.
            # Keep all original assertions for mutations of the existing API.
            if stage!="wire":
                (root/"order").write_text("\n".join(p for p in order if p!="wire.lsrk")+"\n")
            if stage=="api":
                order_part=[p for p in order if p!="wire.lsrk" and p not in decoders and not p.startswith("vendor/base/006/")]
                (root/"order").write_text("\n".join(order_part)+"\n")
            path="decode.jsonl" if decoder else "vectors.jsonl"
            vectors=list(map(json.loads,(root/"oracle"/path).read_text().splitlines()))
            tests=replay(vectors)
            if stage=="wire":
                tests=wire.cases(vectors,literal)
            elif decoder:
                tests+="\n"+(root/"oracle/decode_tests.lsrk").read_text()
            else:
                tests+="\n"+unit_tests()+probes()
            (root/"assertions.txt").write_text(tests)
            identity=hashlib.sha256()
            for name in ["order","oracle/mutate.py","oracle/wasm.js","oracle/join.py",
                         "assertions.txt",*(root/"order").read_text().splitlines()]:
                identity.update((root/name).read_bytes())
            identity.update(os.environ["K_PIN"].encode())
            for file in reversed(group):
                output = work/(file+"-"+identity.hexdigest()+".tsv")
                if not output.exists():
                    command = 'python3 -B oracle/mutate.py trial'
                    status = subprocess.call(["kmutate",file,"--root",".","--run",command,"--out",str(output),
                           "--jobs","2","--seed","1","--max",str(MAX),"--timeout","60"],cwd=root)
                    if status>1 or not output.is_file(): raise RuntimeError(file)
                with output.open() as f:
                    rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
                # A fault that never finishes is refused by the timeout.
                live=[row for row in rows if row["result"] not in ("refused","timeout")]
                bad=[row for row in live if (file,row["line"],row["was"]+" to "+row["became"]) not in explained]
                if bad or not rows or len(rows)>MAX:
                    unresolved.extend(bad or [dict(file=file,rows=len(rows))])
                    print(file,"unresolved",bad,flush=True)
                    continue
                kept=len(live)
                results[file]=dict(tried=len(rows),refused=len(rows)-kept,explained=kept)
                print(file, results[file], flush=True)
    if unresolved:
        raise RuntimeError(f"unresolved mutations: {unresolved}")
    return results

if __name__=="__main__":
    if sys.argv[1:]==["trial"]: sys.exit(trial())
    survey(sys.argv[1:])
