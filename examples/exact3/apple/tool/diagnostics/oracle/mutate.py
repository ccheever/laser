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

def trial(fast=False):
    """Join this copy, build it for Wasm and replay the committed vectors
    and tests, stopping at the first failure. The fast stage skips Lean:
    Lean only removes checks it proves, so both builds fail alike."""
    tests=Path("assertions.txt").read_text()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)/"survey.lsrk"
        path.write_text(joined()+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
        status=subprocess.call([os.environ["LASER"],"build",str(path),*([] if fast else ["--lean"]),"--dev",
                                "--target=wasm32","-o",str(path.with_suffix(".wasm"))])
        if status: return status
        return subprocess.call(["node","oracle/wasm.js",str(path.with_suffix(".wasm")),
                                str(tests.count("pub fn test_at_"))])

SEED=1
RECORD=Path("mutation-record.tsv")
FIELDS=["file","seed","identity","compiler","tried","refused","timed_out","explained"]

def read_record():
    if not RECORD.exists():
        return {}
    with RECORD.open() as f:
        return {(r["file"],r["seed"]):r for r in csv.DictReader(f,delimiter="\t")}

def write_record(record):
    rows=sorted(record.values(),key=lambda r:(r["seed"],r["file"]))
    RECORD.write_text("\t".join(FIELDS)+"\n"+"".join("\t".join(r[k] for k in FIELDS)+"\n" for r in rows))

def survey(files=()):
    record=read_record()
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
            for file in reversed(group):
                # A recorded sweep holds while the mutated file, the vectors and
                # tests, the scripts, the vendored K it joins and the compiler
                # pin are unchanged (WORKAROUNDS, mutation sweeps, item 3).
                identity=hashlib.sha256()
                names=[file,"assertions.txt","order","oracle/mutate.py","oracle/wasm.js","oracle/join.py",
                       *(p for p in (root/"order").read_text().splitlines() if p.startswith("vendor/"))]
                for name in names:
                    identity.update(name.encode()+b"\0"+(root/name).read_bytes())
                identity.update(os.environ["K_PIN"].encode()+f" seed {SEED} max {MAX}".encode())
                key=identity.hexdigest()
                if record.get((file,str(SEED)),{}).get("identity")==key:
                    r=record[(file,str(SEED))]
                    results[file]=dict(tried=int(r["tried"]),refused=int(r["refused"])+int(r["timed_out"]),
                                       explained=int(r["explained"]),recorded=r["compiler"])
                    print(file,"recorded sweep holds",results[file],flush=True)
                    continue
                output = work/(file+"-"+key+".tsv")
                if not output.exists():
                    status = subprocess.call(["kmutate",file,"--root",".","--run","python3 -B oracle/mutate.py trial",
                           "--fast","python3 -B oracle/mutate.py trial fast","--out",str(output),
                           "--jobs","2","--seed",str(SEED),"--max",str(MAX),"--timeout","60"],cwd=root)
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
                timed=sum(row["result"]=="timeout" for row in rows)
                results[file]=dict(tried=len(rows),refused=len(rows)-kept,explained=kept)
                record[(file,str(SEED))]=dict(file=file,seed=str(SEED),identity=key,compiler=os.environ["K_PIN"],
                                              tried=str(len(rows)),refused=str(len(rows)-kept-timed),
                                              timed_out=str(timed),explained=str(kept))
                write_record(record)
                print(file, results[file], flush=True)
    if unresolved:
        raise RuntimeError(f"unresolved mutations: {unresolved}")
    return results

if __name__=="__main__":
    if sys.argv[1:]==["trial"]: sys.exit(trial())
    if sys.argv[1:]==["trial","fast"]: sys.exit(trial(fast=True))
    survey(sys.argv[1:])
