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
    if not selected:
        return selected
    abi = work/"abi"
    src = (abi/"hybrid.rs").read_text()
    if faults:
        for entry,(value,_,_) in selected.items():
            pos = src.index("{",src.index("pub fn "+entry+"("))+1
            guard = 'if std::env::var("AH_SKIP").as_deref()==Ok("'+entry+'"){return Ok('+value+');}'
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
    bins = {a["target"]["name"]:a["executable"] for a in map(json.loads,artifacts.splitlines())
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
    return dict(positive, bypass_refused=refused)
