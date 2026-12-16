"""Use the lead's harness on each implementation with its direct providers."""
import csv
import json
import os
import re
import shutil
import sys
from pathlib import Path

root = Path.cwd()
sys.path.insert(0,str(root.parent/"oracle"))
import group
import fault_run as faults

scratch = group.S
original = root/"evidence.json"
mode = group.mode


def build(work, text):
    # The multi-module CLI reports a graph total. Instrument only the
    # test-facing exports, as the same graph may expose its providers.
    (work/"unit.lsrk").write_text(text)
    log = group.run([group.laser,"build",work/"unit.lsrk","--release","--lean",
                     "--emit-abi",work/"abi","--static-lib",work/"libunit.a"],"lean")
    hit = re.search(r"LEAN (\d+)/(\d+)",log) or re.search(r"(\d+)/(\d+) CheckIr",log)
    approved,total = map(int,hit.groups())
    binding = (work/"abi/unit.rs").read_text()
    assert os.environ["K_PIN"][:12] in binding
    entries = re.findall(r"@export_abi\npub fn (gv_\w+)",text)
    assert entries
    for name in entries:
        pattern = rf"(?m)^pub fn {name}\([^\n]+\{{"
        body = f'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("{name}"){{return Ok(Default::default())}}\n'
        binding,count = re.subn(pattern,lambda m:m[0]+body,binding)
        assert count==1
    (work/"bridge.rs").write_text(binding)
    group.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",work/"bridge.rs",
               "-L",f"native={work}","-lstatic=unit","-o",work/"libbridge.rlib"],"bridge")
    return dict(approved=approved,total=total,residual=total-approved,
                sha256=faults.digest(text.encode())),entries


def unit(name):
    # Keep one graph per feature. No test-only export enters join.txt.
    work = scratch/name
    work.mkdir(exist_ok=True)
    group.S = work
    folder = work/"objects"
    oracle = folder/"oracle"
    oracle.mkdir(parents=True,exist_ok=True)
    (work/"oracle").mkdir(exist_ok=True)
    shutil.copyfile(root.parent/"oracle/compare.in",work/"oracle/compare.in")
    source = (root/(name+".lsrk")).read_text()
    prefix = ""
    modules = {}
    for provider in re.findall(r'^// provider (.+)$',source,re.M):
        filename,_,symbol = provider.partition("#")
        code = (root/filename).read_text()
        if symbol:
            pos = re.search(r"^(?:pub )?fn "+symbol+r"\(",code,re.M).start()
            code = code[pos:code.index("\n\n",pos)]
        if name=="live" and filename=="cache.lsrk":
            code=re.sub(r"^from .+\n","",code,flags=re.M)
        prefix += code.replace("@export_abi\n","")+"\n"
    for dep in re.findall(r'^from "(.+?)" import',source,re.M):
        path = root.parent/"shared"/dep
        if dep=="shared.lsrk": path = root.parent/dep
        modules[dep] = path.read_bytes()
        (work/dep).write_bytes(modules[dep])
    adapter = root/"oracle"/(name+"_driver.lsrk")
    tail = adapter.read_text() if adapter.is_file() else ""
    if tail:
        source = source.replace("@export_abi\n","")
    def assembled(text):
        imports = re.findall(r'^from .+$',text,re.M)
        return "".join(i+"\n" for i in imports)+prefix+re.sub(r'^from .+$',"",text,flags=re.M)+"\n"+tail
    body = assembled(source)
    fixture = root/"oracle"/(name+".in")
    template=fixture.read_text()
    if name=="minimums":
        template=template.replace("// minimums inputs",(root/"oracle/controls/minimums.in").read_text())
    if "// allocation fixture" in template:
        setup=(root/"oracle/memory.in").read_text().split("#[test]\nfn allocation_traces")[0]
        template=template.replace("// allocation fixture",setup)
    (oracle/"case.in").write_text(template)
    (oracle/"stage.py").write_text((root/"oracle/extra_stage.py").read_text())
    guards = root/"oracle"/(name+"_tests.lsrk")
    (oracle/"guards.lsrk").write_bytes(guards.read_bytes())
    vectors = root/"oracle"/(name+".vectors")
    if mode!="record": shutil.copyfile(vectors,oracle/"vectors")
    os.chdir(folder)
    group.commands.clear()
    lean, entries = build(work,body)
    native = group.native(entries)
    if name=="reflection":
        count=4096 if mode in ("test","record") else 1_000_000
        artifacts=[json.loads(line) for line in (work/"cargo.log").read_text().splitlines() if line.startswith("{")]
        exe=next(a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="gv_objects")
        log=group.run([exe,"--ignored","--exact","generated","--nocapture"],"generated",
                      env={"GV_GENERATED":str(count)})
        observed,matched,missed=map(int,re.search(r"compared (\d+) matched (\d+) missed (\d+)",log).groups())
        assert matched and missed and matched+missed==observed==count
        native["generated"]=dict(inputs=observed,matched=matched,missed=missed)
    replay = group.replay(entries)
    if mode=="record": shutil.copyfile(oracle/"vectors",vectors)
    os.chdir(root)
    tests = faults.test_exports((work/"tests").read_bytes())
    filename = name+".lsrk"
    files = {**modules, filename:(root/filename).read_bytes(), "prefix":prefix.encode(),
             "tests":b"\n"+tail.encode()+b"\n"+tests,
             "wasm.cjs":(root.parent/"oracle/wasm.cjs").read_bytes()}
    # Keep the actual implementation byte-for-byte in the mutation input.
    join = (f"sed -n '/^from /p' {filename} > mutated.lsrk && cat prefix >> mutated.lsrk && "
            f"sed '/^from /d' {filename} >> mutated.lsrk && cat tests >> mutated.lsrk && ")
    if not modules: join = "cat prefix "+filename+" tests > mutated.lsrk && "
    cmds = faults.commands(join)
    check = work/"mutated.lsrk"
    check.write_bytes(assembled(files[filename].decode()).encode()+b"\n"+tests)
    wasm = work/"mutated.wasm"
    group.run([group.laser,"build",check,"--target=wasm32","--dev","--lean","-o",wasm],"wasm")
    assert int(group.run(["node",Path("../oracle/wasm.cjs"),wasm],"wasm-tests")) == replay["tests"]
    replay['wasm'] = replay['tests']
    data = dict(lean=lean,native=native,replay=replay,commands=group.commands.copy())
    if mode=="test": return data
    key = "objects/"+name
    saved = root/"oracle"/(name+".sweep.json")
    old = json.loads(saved.read_text()) if saved.exists() else None
    if faults.matches(key,old,files,cmds):
        faults.reuse(key,old)
    else:
        old,bad = faults.campaign(key,filename,files,cmds)
        old["equivalent"] = [[r[k] for k in ("line","was","became","result","source")] for r in bad]
    with (root/"mutation-survivors.tsv").open() as f:
        allowed = [[r[k] for k in ("line","was","became","result","source")]
                   for r in csv.DictReader(f,delimiter="\t") if r["file"]==filename and r["reason"].strip()]
    assert sorted(allowed)==sorted(old["equivalent"]),old["equivalent"]
    saved.write_text(json.dumps(old,indent=2)+"\n")
    data["mutations"] = old
    return data


def main():
    data = {} if mode=="test" else json.loads(original.read_text())
    group.commands.clear()
    base = scratch/"base.lsrk"
    base.write_bytes((scratch/"unit.lsrk").read_bytes()+b"\n"+faults.test_exports((scratch/"tests").read_bytes()))
    wasm = scratch/"base.wasm"
    group.run([group.laser,"build",base,"--target=wasm32","--dev","--lean","-o",wasm],"base-wasm")
    observed = int(group.run(["node",Path("../oracle/wasm.cjs"),wasm],"base-wasm-tests"))
    assert observed == (scratch/"tests").read_text().count("pub fn test_")
    if mode=="test":
        for filename in (root/"join.txt").read_text().splitlines()[1:]:
            unit(Path(filename).stem)
        return
    assert observed == data["replay"]["tests"]
    data["replay"]["wasm"] = observed
    data["commands"].extend(group.commands)
    data["units"] = {}
    compare_units(data, [Path(f).stem for f in (root/"join.txt").read_text().splitlines()[1:]])


def compare_units(data, names):
    """Run each requested comparison, then check the complete manifest."""
    for name in names:
        print("Checking", name,flush=True)
        data["units"][name] = unit(name)
    manifest = (root/"join.txt").read_text().splitlines()
    assert manifest == ["objects.lsrk", *(name+".lsrk" for name in data["units"])]
    reports = [data, *data["units"].values()]
    data["totals"] = totals = {
        "vectors": sum(r["replay"]["vectors"] for r in reports),
        "tests_per_arm": sum(r["replay"]["tests"] for r in reports),
        "wasm": sum(r["replay"]["wasm"] for r in reports),
        "rust_cases": sum(len(r["native"]["cases"]) for r in reports),
        "bypasses_refused": sum(len(r["native"]["bypasses_refused"]) for r in reports),
    }
    sweeps = [r["mutations"] for r in reports]
    totals.update(seeded=sum(r.get("seeded",r.get("total")) for r in sweeps),
                  refused=sum(r["refused"] for r in sweeps),
                  equivalent=sum(len(r["equivalent"]) for r in sweeps))
    assert totals["seeded"] == totals["refused"] + totals["equivalent"]
    print("Objects results", totals, flush=True)
    original.write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    main()
