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
import native_reuse
from shared_modules import modules

root=Path(__file__).resolve().parents[1]
work_root=Path(os.environ["AT_WORK"]).resolve()/"shared"
env=os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]


def configure(name):
    global suite, files, work, entry, count
    suite=name
    work=work_root/name
    entry=name+"_tests.lsrk"
    files=["types.lsrk"]+["shared/"+m+".lsrk" for m in modules[name]]+["shared/"+entry]
    count=len(re.findall(r"^pub fn test_at_",(root/files[-1]).read_text(),re.M))
    assert count


def all_checks(previous=None):
    prior=native_reuse.open_targets(previous)
    results={}
    for name in modules:
        configure(name)
        results[name]=verify(prior)
    return results


def prepare(folder):
    folder.mkdir(exist_ok=True,parents=True)
    if suite=="pkgplan":
        # The plan writer keeps these types and declarations private.
        # Join the original declarations here as in the production graph.
        from projections import selected
        pieces = []
        for name, names in [
            ("types", "PLAN_NONE PlanStrId PlanBytes PlanText PlanTable PlanModulesRow PlanViewsRow"),
            ("schema/wire", "plan_schema_wire_size plan_rows_new plan_rows_lent plan_schema_little plan_schema_wire_row"),
            ("schema/rows", "plan_rows_fits plan_rows_get"),
            ("pool", "plan_text_byte"),
            ("generated/typed", "PLAN_LAYOUT_MODULES plan_modules_read PLAN_LAYOUT_VIEWS plan_views_read"),
        ]:
            path = root / "vendor/plan" / (name + ".lsrk")
            assert path.resolve() in {(root/f).resolve() for f in files}
            pieces.append(selected(path.read_text(), names))
        pieces.extend((root/f).read_text() for f in (files[1], files[-1]))
        (folder/entry).write_text("\n".join(pieces))
        return
    if suite in ("pkgop", "pkgschema"):
        # Use the same schema row readers that the packages writer
        # lends to the combined graph, including validation of UTF-8.
        from projections import selected
        shutil.copyfile(root/"types.lsrk", folder/"types.lsrk")
        impl=(root/files[1]).read_text()
        imports="".join(re.findall(r"^from .*\n", impl, re.M))
        bodies=[re.sub(r"^from .*\n", "", impl, flags=re.M), (root/files[-1]).read_text()]
        providers=[("base/006/text", "base_scalar base_validate base_compare"),
                   ("modules/schema/wire", "ms_end ms_text")]
        if suite=="pkgschema":
            providers.append(("modules/schema/rows", "MS_NONE ms_next ms_rows ms_at ms_is"))
        pieces=[]
        for name, names in providers:
            path=root/"packages/vendor"/(name+".lsrk")
            assert path.resolve() in {(root/f).resolve() for f in files}
            pieces.append(selected(path.read_text(), names))
        (folder/entry).write_text(imports+"\n".join(pieces+bodies))
        return
    for name in files:
        shutil.copyfile(root/name,folder/Path(name).name)
    if suite in ("projection", "rootmanifest"):
        # Each certify no_alloc needs its complete provider in scope.
        deps=["text","fields","number","position","diagnostic","reader","render","map"]
        bodies=[(folder/(name+".lsrk")).read_text() for name in deps]
        provider="\n".join(re.sub(r"^from .*\n","",b,flags=re.M) for b in bodies)
        (folder/"toml_provider.lsrk").write_text(provider)
        for filename in (Path(files[1]).name, entry):
            p=folder/filename
            source=p.read_text()
            imports=re.findall(r'^from "(?:reader|render|map|diagnostic|number|text)\.lsrk" import (.*)$',source,re.M)
            if not imports: continue
            rest=re.sub(r'^from "(?:reader|render|map|diagnostic|number|text)\.lsrk" import .*\n',"",source,flags=re.M)
            p.write_text('from "toml_provider.lsrk" import '+", ".join(imports)+"\n"+rest)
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


def verify(prior=None):
    pin=compiler_guard.identity()
    prepare(work)
    hashes={k:hashlib.sha256((root/k).read_bytes()).hexdigest() for k in files}
    reused=False
    stamp={}
    if prior is not None:
        key=native_reuse.key(root,env,pin,hashes,entry)
        reused=native_reuse.restore(prior,work,suite,entry,count,key,hashes)
    if not reused:
        native(work)
    if prior is not None:
        stamp=dict(native_key=key,native_reused=reused,
                   native_sha256=hashlib.sha256((work/"native.log").read_bytes()).hexdigest())
    cmd=[env["LASER"],"build",entry,"--release","--lean","--target=wasm32","-o",suite+".wasm"]
    log=run(work,cmd)
    (work/"wasm.log").write_text(log)
    a,n=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    run(work,["node",root/"oracle/wasm.js",suite+".wasm",str(count)])
    compiler_guard.verify(pin)
    return dict(**pin,**stamp,files=hashes,
                native=count,wasm=count,wasm_lean=dict(approved=a,residual=n-a))


def sweep():
    output=work/"mutations.tsv"
    output.unlink(missing_ok=True)
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/shared_checks.py once '+suite
    cmd=["kmutate",files[1],"--root",".","--max","40","--seed","1","--jobs",str(min(2,max(1,int(os.environ.get("AT_MUTATION_JOBS","1"))))),"--out",output,"--run",command]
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
    expected &= Counter(key(r) for r in rows)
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
