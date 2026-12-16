"""One small fixed-vector Wasm suite per implementation, no Rust rebuilds."""
import csv,hashlib,json,os,re,shutil,subprocess,tempfile
from pathlib import Path
from check import work,laser,replay,results,native
from providers import providers,fixture

groups={
    "budget.lsrk":["budget"],
    "oracle/xctest.lsrk":["xctest"],
    "oracle/walk.lsrk":["walk"],
    "oracle/diagnostics.lsrk":["traits","diagnostic"],
    "oracle/schema.lsrk":["operations","sample","product"],
    "oracle/device.lsrk":["states","launch"],
    "oracle/notes.lsrk":["notes","names"],
    "oracle/fields.lsrk":["queue"],
    "oracle/probes.lsrk":["keyboard","swift","exit"],
}

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def run(reuse=True):
    vectors=Path("oracle/vectors.jsonl")
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    result=results/"mutations.json"
    cache=json.loads(Path("mutations.json").read_text())
    prior=json.loads(result.read_text()) if result.exists() else {}
    dependencies=providers(work)
    for path,keys in groups.items():
        name=Path(path).stem
        code=Path(path).read_text()
        chosen=[r for r in rows if r[0] in keys]
        cases=replay(chosen).replace("pub fn test_","@export_abi\npub fn test_")
        start={"notes":"extra_row","xctest":"short"}.get(name,"0")
        head=cases.index("@export_abi\npub fn test_at_fields_"+start)
        selected=cases[head:]
        if name=="notes":
            selected=selected[:selected.index("@export_abi\npub fn test_at_fields_short")]+selected[selected.index("@export_abi\npub fn test_at_fields_0"):]
        cases=selected
        if name!="budget":
            # Exclude the final budget-only test and keep file-local callbacks.
            prefix,tail=cases.rsplit("@export_abi\npub fn test_at_fields_",1)
            cases=prefix+("\nfn "+tail.split("\nfn ",1)[1] if "\nfn " in tail else "")
        extra=""
        if name in ("schema","device","probes","walk"):
            x=Path("oracle/xctest.lsrk").read_text()
            extra=x[x.index("fn at_fields_append"):x.index("fn at_fields_log")]
        if name=="walk":
            body=Path("oracle/schema.lsrk").read_text()
            extra+=body[body.index("fn at_fields_index"):body.index("// Preserve Rust")]
        if name=="diagnostics": extra+=fixture()
        before=dependencies+extra if name!="budget" else ""
        script=Path("oracle/trial.py").read_text()
        wasm=Path("oracle/wasm.js").read_text()
        identity=dict(compiler=os.environ["K_PIN"],implementation=digest(code),tests=digest(cases),
                      vectors=digest(json.dumps(chosen)),dependencies=digest(before),runner=digest(script+wasm),
                      harness=digest(Path("oracle/audit.py").read_text()))
        # The orchestrator may change without changing the input to a
        # trial. Keep the original compiler and harness provenance intact.
        def same_inputs(record):
            old=record.get("identity",{})
            return (len(record.get("faults",[]))==8 and old.get("compiler") and old.get("harness")
                    and all(old.get(k)==identity[k] for k in
                            ("implementation","tests","vectors","dependencies","runner")))
        if reuse:
            saved=next((r for r in (cache.get(path,{}),prior.get(path,{})) if same_inputs(r)),None)
            if saved:
                cache[path]=saved
                continue
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            folder=Path(tmp)
            (folder/"part.lsrk").write_text(code)
            (folder/"before").write_text(before)
            (folder/"after").write_text(cases)
            (folder/"trial.py").write_text(script)
            (folder/"wasm.js").write_text(wasm)
            log=work/(name+".tsv")
            cmd='if [ -n "${CHECK_SHELL_INIT:-}" ]; then . "$CHECK_SHELL_INIT"; fi; python3 -B trial.py'
            # The full command is a superset of the fast fixed-vector check.
            slow=cmd+' && "$LASER" test trial.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000'
            args=["kmutate","part.lsrk","--root",".","--fast",cmd,"--run",slow,"--max","8","--jobs","1","--timeout","300","--seed","1","--out",str(log)]
            env=native.copy()
            log.unlink(missing_ok=True)
            p=subprocess.run(args,cwd=folder,env=env)
            if p.returncode not in (0,1) or not log.exists(): raise RuntimeError(path+" sweep did not run")
            faults=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
            assert faults,path
            for item in faults: item.pop("seconds",None)
            cache[path]=dict(identity=identity,faults=faults)
            result.write_text(json.dumps(cache,indent=2)+"\n")
    result.write_text(json.dumps(cache,indent=2)+"\n")
    assert set(cache)==set(groups)
    survivors=[(p,x) for p,record in cache.items() for x in record["faults"] if x["result"]!="refused"]
    equivalents=[line.split("\t")[:4] for line in Path("mutation-survivors.tsv").read_text().splitlines()[1:]]
    actual=[[p,x["line"],x["was"],x["became"]] for p,x in survivors if x["result"]=="SURVIVED"]
    if len(actual)!=len(survivors) or sorted(actual)!=sorted(equivalents): raise ValueError(survivors)
    pins={p:record["identity"]["compiler"] for p,record in cache.items()}
    return dict(command="./check.sh audit",files=len(cache),compiler_by_file=pins,equivalent=len(actual),refused=sum(len(x["faults"]) for x in cache.values())-len(actual))

if __name__=="__main__": print(run())
