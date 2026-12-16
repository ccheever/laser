"""Build the scratch adapters once. Exercise every selected early-return fault."""
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import integration


def install(root, pkg, groups, work, faults=False):
    selected = {}
    for group in groups:
        oracle = root/group/"oracle"
        if not (oracle/"setup.py").is_file() or "oracle/group.py" not in (oracle.parent/"check.sh").read_text():
            continue
        config = runpy.run_path(str(oracle/"setup.py"))
        if "install" in config:
            selected.update(config["install"](pkg, oracle))
            if faults and "extra" in config:
                config["extra"](pkg,oracle)
            if faults:
                selected.update(config.get("OP_BYPASSES",{}))
    if {"effects", "flight", "window"}.intersection(groups):
        diagnostic = runpy.run_path(str(root / "shared/oracle/diagnostic.py"))
        selected.update(diagnostic["install"](pkg, groups))
    if not selected:
        return selected
    abi = work/"abi"
    src = (abi/"hybrid.rs").read_text()
    if faults:
        exports = set(re.findall(r"pub fn (ah_\w+)\(", src))
        called = set()
        for file in (pkg/"src").rglob("*.rs"):
            called.update(re.findall(r"\b(ah_\w+)\s*\(", file.read_text()))
        missing = (called & exports) - {entry.split("@")[0] for entry in selected}
        if missing:
            raise RuntimeError(f"unseeded adapter calls for {groups}: {sorted(missing)}")
        for entry,(value,_,_) in selected.items():
            name,_,op = entry.partition("@")
            pos = src.index("{",src.index("pub fn "+name+"("))+1
            predicate = ""
            if op:
                signature = src[src.index("pub fn "+name+"("):pos]
                selector, = re.findall(r"\b(op|tag): u32",signature)
                predicate = f"{selector} == {int(op)} && "
            guard = 'if '+predicate+'std::env::var("AH_SKIP").as_deref()==Ok("'+entry+'"){return Ok('+value+');}'
            src = src[:pos]+"\n"+guard+"\n"+src[pos:]
    (abi/"switch.rs").write_text(src)
    with (pkg/"src/lib.rs").open("a") as out:
        out.write('\nmod ah_k {include!(concat!(env!("AH_ABI"),"/switch.rs"));}\n')
    return selected


def exercise(c, group, targets):
    tree = c.workspace()
    pkg = tree/"android/hybrid"
    work = c.WORK
    entries = install(c.ROOT, pkg, [group], work, True)
    if not entries:
        return {}
    cmd = ["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,*targets]
    env = dict(os.environ,RUSTFLAGS=c.FLAGS,RUST_TEST_THREADS="1",
               AH_ABI=str(work/"abi"), AH_ADAPTER=str(work))
    artifacts = c.run([*cmd,"--no-run","--message-format=json"],tree,env=env)
    records = list(map(json.loads,artifacts.splitlines()))
    math = {}
    example=c.ROOT/group/"oracle/round.rs"
    if example.is_file():
        libs = {f for item in records if item["reason"]=="compiler-artifact" and item["target"]["name"]=="libm"
                for f in item["filenames"] if f.endswith(".rlib")}
        lib, = libs
        c.run(["rustc","--edition=2021","-O",str(example),"--extern","libm="+lib,
               "-L", str(work), "-l", "static=fields", "-o","round"],work,env=env)
        for row in c.run([str(work/"round")],work).splitlines():
            *label, checked, mismatches, max_ulp=row.split()
            assert int(checked)>=1_000_000
            metrics=dict(checked=int(checked),platform_mismatches=int(mismatches),max_ulp=int(max_ulp))
            if label:
                math[label[0]]=metrics
            else:
                math=metrics
        assert math
    bins = {a["target"]["name"]:a["executable"] for a in records
            if a.get("executable") and a["profile"]["test"]}
    c.LOG.append(" ".join(cmd))
    positive = integration.suite(tree,cmd,env,work/"integrated.log")
    refused=[]
    for entry,(_,target,case) in entries.items():
        c.LOG.append(f"AH_SKIP={entry} {target} {case}")
        bypass = dict(env,AH_SKIP=entry)
        integration.suite(pkg,[bins[target],case],bypass,work/f"bypass_{entry}.log",True)
        refused.append(entry)
        print("refused bypass",entry,flush=True)
    if math:
        positive["math"]=math
    assert len(entries) == len(refused)
    return dict(positive, bypass_entries=len(entries), bypass_refused=refused)
