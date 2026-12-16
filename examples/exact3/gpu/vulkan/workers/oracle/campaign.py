"""Verify fixed-vector sweeps independently of the Cargo build directory."""
from pathlib import Path
import csv
import hashlib
import json
import os

LEDGER=Path("oracle/sweeps.json")
UNITS=("thread_join","kept","cache","messages","warm","pipelines","compiler","handoff","warm_queue","compiler_owner")


def inputs(name, folder):
    import fault_run
    import owner
    if name=="compiler_owner":
        paths=[Path("owner")/(stem+".lsrk") for stem in ("compiler","handoff","warm_queue",name)]
        paths.extend(Path("oracle")/p for p in
                     ("owner.py","initial.in","owner_fast.c","owner_check.rs","growth.in"))
        files={path.name:path.read_bytes() for path in paths}
    elif name in ("compiler","handoff","warm_queue"):
        files={"source":(Path("owner")/(name+".lsrk")).read_bytes(),
               "prefix":b"", "tests":(folder/(name+".tests")).read_bytes()}
    else:
        files=fault_run.original("workers",name,folder)
    if name in ("compiler","compiler_owner","handoff","warm_queue"):
        for stem in owner.MODULES:
            path=folder/(stem+".lsrk")
            files[path.name]=path.read_bytes()
    return files


def recipe(name, files):
    import fault_run
    if name=="compiler_owner":
        # Owner sessions only have a native ABI. Use the dev archive and
        # fixed C probes first. Only survivors need the full Rust probe.
        return files, (fault_run.ENV+"python3 owner.py fast",fault_run.ENV+"python3 owner.py")
    import sweeps as shared
    return shared.recipe("workers",name,files)


def validate(name, result):
    import fault_run
    assert result["sha256"]==fault_run.fingerprint({k:v for k,v in result.items() if k!="sha256"})
    assert result["seeded"]==40 and result["refused"]+len(result["equivalent"])==40
    with Path("mutation-survivors.tsv").open() as f:
        allowed={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(f,delimiter="\t")
                 if r["file"]==name+".lsrk" and r["reason"].strip()}
    found={tuple(row[:4]) for row in result["equivalent"]}
    assert found==allowed and len(found)==len(result["equivalent"]), (name,found)


def sweeps(folder, publish=False):
    import fault_run
    ledger=json.loads(LEDGER.read_text())
    results={}
    for name in UNITS:
        key="workers/"+name
        source=inputs(name,folder)
        files,cmds=recipe(name,source)
        cache=fault_run.TARGET/"vulkan_faults"/key/"result.json"
        for saved in (ledger.get(name),json.loads(cache.read_text()) if cache.exists() else None):
            if not saved:
                continue
            validate(name,saved)
            # Original campaigns ran the native stage only. Their archived
            # input set predates the fast wasm harness.
            original="origin" in saved
            actual=fault_run.inputs(source if original else files)
            if actual!=saved["files"]:
                continue
            if not original and not fault_run.matches(key,saved,files,cmds):
                continue
            fault_run.reuse(key,saved)
            results[name]=saved
            break
        else:
            print("sweeping",key,flush=True)
            result,bad=fault_run.campaign(key,name+".lsrk",files,cmds)
            result["equivalent"]=[[r[k] for k in ("file","line","was","became","result","source")] for r in bad]
            result["sha256"]=fault_run.fingerprint(result)
            validate(name,result)
            cache.write_text(json.dumps(result,indent=2)+"\n")
            results[name]=result
    if publish:
        LEDGER.write_text(json.dumps(results,indent=2)+"\n")
    return results


def radix():
    path,=Path("../vendor/base").glob("*/radix.lsrk")
    root=Path("../../../base/snapshot")
    # The lead may stage only gpu/vulkan under its build directory.
    if not root.exists() and os.environ.get("BASE_SNAPSHOTS"):
        root=Path(os.environ["BASE_SNAPSHOTS"])
    if not root.exists() and os.environ.get("LANE_ROOT"):
        root=Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    snapshots=sorted(p for p in root.glob("[0-9][0-9][0-9]") if p.is_dir())
    data=path.read_bytes()
    matches=[p.name for p in snapshots if (p/path.name).is_file() and (p/path.name).read_bytes()==data]
    print(path,"matches base",matches,flush=True)
    assert snapshots and snapshots[-1].name in matches,"worker radix differs from current base"
    return data.decode(),dict(sha256=hashlib.sha256(data).hexdigest(),matches=matches)
