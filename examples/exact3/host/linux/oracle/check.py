import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

env = os.environ
d = Path(env["TMPDIR"]).resolve()
tree = Path(env["RUST_TREE"]).resolve()
laser = env["LASER"]
evidence = dict(compiler=env["K_PIN"], rust=env["EXACT3_PIN"], host=platform.platform(),
                rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                commands=[])
assert evidence["rustc"].startswith("rustc 1.100.1 ")

def run(*args, cwd=None, reject=False):
    label = " ".join(map(str, args)).replace(str(d), "$TMPDIR").replace(laser, "laser")
    print(label, flush=True)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, cwd=cwd)
    evidence["commands"].append([label, p.returncode])
    if bool(p.returncode) != reject:
        raise RuntimeError(p.stdout[-2000:])
    return p.stdout

def sources():
    return Path("keys.lsrk").read_text()

def replay(data):
    cases = []
    for row in data.splitlines():
        kind, *a = row.split()
        if kind == "bit":
            cases.append(f"lx_bit({a[0]})=={a[1]}")
        else:
            raise ValueError(row)
    return "".join(f"\npub fn test_lx_{i}() -> bool:\n  return {c}\n" for i,c in enumerate(cases))

def check(code, data, reject=False):
    path = d/"cases.lsrk"
    path.write_text(code+replay(data))
    r = json.loads(run(laser,"test",path,"--json",reject=reject))
    assert r["failed"] > 0 if reject else r["ok"] and r["passed"] > 0
    return r

def stock():
    # A clean copy keeps both the oracle and the original integration tests intact.
    root = d/"tree"
    if not root.exists():
        shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    host = root/"host/linux"
    shutil.rmtree(host)
    shutil.copytree(tree/"host/linux",host)
    examples = host/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copy("oracle/harvest.rs",examples)
    return root, examples

def cargo(root, *args):
    return run("cargo",*args,"--offline","--locked",cwd=root)

def main():
    code = sources()
    if "replay" in sys.argv:
        check(code, Path("oracle/vectors.txt").read_text())
        return
    root, examples = stock()
    data = cargo(root, "run","-q","-p","exact-linux","--example","harvest")
    vectors = Path("oracle/vectors.txt")
    if "record" in sys.argv:
        vectors.write_text(data)
    assert vectors.read_text()==data
    src = d/"linux.lsrk"
    src.write_text(code)
    build = json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",d,
                           "--static-lib",d/"liblx.a","--json"))
    evidence["rung1"] = dict(approved=build["lean_approved"],
                             residual=build["lean_total"]-build["lean_approved"])
    evidence["rung2"] = check(code,data)
    evidence["vectors"] = len(data.splitlines())
    seeds = [("1<<i","2<<i")]
    for old,new in seeds:
        assert old in code
        check(code.replace(old,new,1),data,True)
    evidence["mutations"] = len(seeds)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if "bench" in sys.argv:
        shutil.copy("oracle/bench.rs",examples)
        shutil.copy(d/"linux.rs",examples)
        with (examples/"bench.rs").open("a") as f:
            f.write('\n#[link(name="lx",kind="static")] unsafe extern "C" {}\n')
        log = run("cargo","rustc","--offline","--locked","-p","exact-linux",
                  "--config","profile.dev.package.exact-linux.opt-level=3",
                  "--example","bench","--","-L",d,cwd=root)
        samples = run(Path(env["CARGO_TARGET_DIR"])/"debug/examples/bench")
        print(samples)
        Path("oracle/bench.txt").write_text(samples)

if __name__=="__main__":
    main()
