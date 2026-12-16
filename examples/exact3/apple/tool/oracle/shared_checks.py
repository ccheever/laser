"""Run the published interfaces between separate K modules, including on Wasm."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import compiler_guard
import native_report

root=Path(__file__).resolve().parents[1]
work_root=Path(os.environ["AT_WORK"]).resolve()/"shared"
env=os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]
modules={"store":["store_rows"], "recipe":["recipe_rows"],
         "set":["recipe_set","recipe_rows"], "input":["input_rows"],
         "watchcall":["watch_call","snapshot_files","file_state","snapshot_rows"],
         "resolver":["metadata_call"],
         "listing":["source_listing","cargo_metadata"],
         "loader":["loader_paths","watch_list","input_names","cargo_metadata"],
         "exempt":["exempt_roots"],
         "watchlist":["watch_list","cargo_metadata","input_names"],
         "hashes":["lock_identities","input_names"],
         "owners":["source_owners","source_roots","input_names"],
         "roots":["source_roots","input_names"],
         "common":["input_paths","snapshot_rows"],
         "manifests":["manifest_set","input_names"],
         "libraries":["library_directories","input_names","cargo_metadata"],
         "snapfiles":["snapshot_files","snapshot_rows","file_state"],
         "targetrows":["target_inputs","input_names"],
         "covered":["covered_inputs","cargo_metadata"],
         "names":["input_names"],
         "dispatcher":["dispatcher"],
         "settings":["settings"],
         "filestate":["file_state"],
         "archiveinputs":["archive_inputs","cargo_metadata"],
         "kind":["cargo_kind","cargo_metadata"],
         "dependency":["cargo_dependency","cargo_metadata"],
         "node":["cargo_node","cargo_metadata"],
         "resolve":["cargo_resolve","cargo_metadata"],
         "target":["cargo_target","cargo_metadata"],
         "package":["cargo_package","cargo_metadata"],
         "metadata":["cargo_metadata"],
         "host":["host_inputs"],
         "command":["archive_command","../world/vendor/toml/render","../world/vendor/toml/diagnostic","../world/vendor/toml/position","../vendor/base/text","../vendor/base/fields","../vendor/base/number"],
         "outcome":["outcome"],
         "execute":["execute"],
         "entry":["entry","recipe_rows"],
         "world_stage":["world_stage"],
         "world_lock":["world_lock"],
         "world_product":["world_product"],
         "lock":["lock"],
         "building":["building"],
         "restore":["restore"],
         "publication":["publication","store_rows"],
         "snapshot":["snapshot_rows"],
         "read":["recipe_read"]}


def configure(name):
    global suite, files, work, entry, count
    suite=name
    work=work_root/name
    entry=name+"_tests.lsrk"
    files=["types.lsrk"]+["shared/"+m+".lsrk" for m in modules[name]]+["shared/"+entry]
    count=len(re.findall(r"^pub fn test_at_",(root/files[-1]).read_text(),re.M))
    assert count


def all_checks():
    results={}
    for name in modules:
        configure(name)
        results[name]=verify()
    return results


def prepare(folder):
    folder.mkdir(exist_ok=True,parents=True)
    for name in files:
        shutil.copyfile(root/name,folder/Path(name).name)
    if suite=="command":
        # Keep the exact TOML bodies together, as in the world provider.
        # Splitting position from base_validate loses the no_alloc proof.
        deps=["text","fields","number","position","diagnostic","render"]
        pieces=[(folder/(name+".lsrk")).read_text() for name in deps]
        body="\n".join(re.sub(r"^from .*\n","",x,flags=re.M) for x in pieces)
        (folder/"render.lsrk").write_text(body)
        command=folder/"archive_command.lsrk"
        before='from "render.lsrk" import base_toml_render\nfrom "text.lsrk" import base_validate'
        after='from "render.lsrk" import base_toml_render, base_validate'
        assert before in command.read_text()
        command.write_text(command.read_text().replace(before,after))


def run(folder, args):
    p=subprocess.run(args,cwd=folder,env=env,capture_output=True,text=True)
    log=p.stdout+p.stderr
    if p.returncode:
        raise RuntimeError(log[:1200])
    return log


def native(folder):
    return native_report.run(folder,env,entry,count)


def verify():
    pin=compiler_guard.identity()
    prepare(work)
    native(work)
    cmd=[env["LASER"],"build",entry,"--release","--lean","--target=wasm32","-o",suite+".wasm"]
    log=run(work,cmd)
    (work/"wasm.log").write_text(log)
    a,n=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    run(work,["node",root/"oracle/wasm.js",suite+".wasm",str(count)])
    compiler_guard.verify(pin)
    return dict(**pin,files={k:hashlib.sha256((root/k).read_bytes()).hexdigest() for k in files},
                native=count,wasm=count,wasm_lean=dict(approved=a,residual=n-a))


def sweep():
    output=work/"mutations.tsv"
    output.unlink(missing_ok=True)
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/shared_checks.py once '+suite
    cmd=["kmutate",files[1],"--root",".","--max","1000","--seed","1","--jobs",os.environ.get("AT_MUTATION_JOBS","1"),"--out",output,"--run",command]
    status=subprocess.call(cmd,cwd=root)
    assert status in (0,1)
    return audit(output)


def audit(output):
    rows=list(csv.DictReader(output.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
    assert 0<len(rows)<1000 and all(x["file"]==files[1] and x["result"] in ("refused","SURVIVED") for x in rows)
    reasons=list(csv.DictReader((root/"shared/mutation-survivors.tsv").open(),delimiter="\t",quoting=csv.QUOTE_NONE))
    def key(r):
        return tuple(r[k] for k in ("file","line","was","became"))
    actual=Counter(key(r) for r in rows if r["result"]=="SURVIVED")
    expected=Counter(key(r) for r in reasons if r["reason"].strip() and r["file"]==files[1])
    if actual!=expected:
        raise ValueError((actual-expected,expected-actual))
    return dict(seeded=len(rows),refused=len(rows)-sum(actual.values()),equivalent=sum(actual.values()))


if __name__=="__main__":
    action,suite=sys.argv[1:]
    configure(suite)
    if action=="once":
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            prepare(Path(tmp))
            native(Path(tmp))
    else:
        pin=compiler_guard.identity()
        result=verify()
        if action=="sweep":
            result["kmutate"]=sweep()
            compiler_guard.verify(pin)
            (root/"shared"/("evidence.json" if suite=="store" else suite+"-evidence.json")).write_text(json.dumps(result,indent=2)+"\n")
        print(result)
