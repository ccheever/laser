"""Run a group against verbatim private functions from the pinned Rust package."""
import csv
import json
import os
from pathlib import Path
from laser_test import report as test_report
import platform
import re
import runpy
import shutil
import subprocess
import sys

import audit
from groups import inventory, members

folder = Path.cwd()
group = folder.name
env = os.environ
scratch = Path(env["TMPDIR"])
laser = env["LASER"]
root = Path(env["RUST_TREE"])
crate = root / "host/tui-stub"
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
data = dict(group=group, compiler=env["K_PIN"], rust=env["EXACT3_PIN"],
            host=platform.platform(), commands=[], rung3=dict(claimed=False))
vectors = Path("oracle/vectors.txt")


def run(*args, expected=False, cwd=None, extra=None):
    line = " ".join(map(str, args)).replace(str(scratch), "$TMPDIR").replace(laser, "laser")
    record = dict(command=line)
    if extra:
        record.update(extra)
    print(line, flush=True)
    job = subprocess.run(args, cwd=cwd, text=True, capture_output=True, env=dict(env, **(extra or {})))
    record["exit"] = job.returncode
    data["commands"].append(record)
    if expected:
        assert job.returncode == 1, job.stderr
        test_report(job.stdout, args[2], negative=True)
    elif job.returncode:
        print(job.stdout[-500:] + job.stderr[-1600:])
        raise RuntimeError(line)
    return job.stdout


def part(file, first, last=None):
    src = (crate / "src" / file).read_text()
    i = src.index(first)
    return src[i:src.index(last, i+len(first)) if last else None]


def check_inventory():
    os.chdir(folder.parent)
    listing = inventory()[0][group]
    paths = members(group)
    os.chdir(folder)
    with open("coverage.csv") as f:
        rows = list(csv.DictReader(f))
    assert [r["rust_path"] for r in rows] == listing["paths"].split(",")
    for row in rows:
        assert int(row["rust_lines"]) == len((root/row["rust_path"]).read_bytes().splitlines())
        for file in row["k_paths"].split():
            assert Path(file).is_file()
    return [p.relative_to(group) for p in paths]


def mutate():
    dest = scratch / "sample"
    dest.mkdir(exist_ok=True)
    shutil.copyfile(impl, dest / impl.name)
    shutil.copyfile("../types.lsrk", dest / "types.lsrk")
    (dest/"before").write_text(before)
    (dest/"after").write_text(after)
    cmd = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd += f'cat before {impl.name} after > cases.lsrk && "$LASER" test cases.lsrk'
    report = scratch/"sample.tsv"
    report.unlink(missing_ok=True)
    result = subprocess.run(["kmutate", impl.name, "--root", ".", "--run", cmd, "--out", report], cwd=dest)
    assert result.returncode in (0, 1)
    with report.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert rows
    known = Path("mutation-survivors.tsv")
    accepted = set()
    if known.exists():
        with known.open() as f:
            accepted = {(r["line"], r["change"]) for r in csv.DictReader(f, delimiter="\t")}
    for r in rows:
        if r["result"] != "refused":
            assert r["result"] == "SURVIVED" and (r["line"],r["was"]+" to "+r["became"]) in accepted, r
    with open("mutation-results.tsv","w") as f:
        writer=csv.DictWriter(f, "file line class was became result".split(), delimiter="\t",
                              lineterminator="\n", extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)


files = check_inventory()
impl = Path(group+".lsrk")
assert files[-1] == impl
before = "".join(p.read_text()+"\n" for p in files[:-1])
code = impl.read_text()
shutil.copyfile("../types.lsrk",scratch/"types.lsrk")
config = runpy.run_path("oracle/reference.py",dict(part=part,crate=crate))
if mode == "mutate":
    after = Path("oracle/tests.lsrk").read_text()+vectors.read_text()
    mutate()
    sys.exit()

data["rustc"] = run("rustc","--version").strip()
assert data["rustc"].startswith("rustc 1.100.1 ")
assert mode in ("record","check")
ref = scratch/"probe.rs"
ref.write_text('#![allow(dead_code,unused_variables,unused_imports,unused_mut)]\n'
               + '#[cfg(linked)] include!("tui.rs");\n'
               + config["rust"] + "\n" + Path("oracle/probe.rs").read_text())
run("rustc","--edition=2024","-O",ref,"-o",scratch/"stock")
answers=run(scratch/"stock")
if mode=="record":
    vectors.write_text(answers)
assert answers==vectors.read_text(), "Rust oracle drift"
after = Path("oracle/tests.lsrk").read_text()+answers
src = scratch/"tui.lsrk"
src.write_text(before+code)
build=json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",scratch,
                     "--static-lib",scratch/"libtui.a","--json"))
assert build["ok"] and build["verification_mode"]=="lean4"
data["rung1"]=dict(approved=build["lean_approved"],residual=build["lean_total"]-build["lean_approved"])
entry=scratch/"cases.lsrk"
entry.write_text(src.read_text()+after)
r=test_report(run(laser,"test",entry,"--json"), entry)
assert r["ok"] and r["passed"]>0 and r["fuel_exhausted"]==0 and set(r["arms"])=={"pilot","native-o3","native-asan-ubsan"}
wasm=scratch/"cases.wasm"
run(laser,"build",entry,"--release","--lean","--target=wasm32","-o",wasm)
n=int(run("node","../oracle/wasm.js",wasm))
assert n==r["passed"]
from refusals import verify


def run_fault(program, old, new):
    mutant = scratch / "changed.lsrk"
    mutant.write_text(program)
    run(laser, "test", mutant, "--json", expected=True)
    data["commands"][-1].update(before=old, after=new)


verify(data, impl, before, after, config["faults"],
       ("oracle/owner.py", "oracle/groups.py", f"{group}/oracle/reference.py"), run_fault)
required=audit.instrument(scratch)
run("rustc","--edition=2024","-O","--cfg","linked",ref,"-L",scratch,"-lstatic=tui","-o",scratch/"linked")
audit.start(scratch)
assert run(scratch/"linked")==answers
assert audit.observe(scratch)==required
generated={}
if config.get("generated"):
    generated=json.loads(run(scratch/"linked","generate"))
    assert generated and all(v>=1_000_000 for v in generated.values())
for name in sorted(required):
    audit.start(scratch)
    p=subprocess.run([scratch/"linked"],text=True,capture_output=True,env=dict(env,TUI_BYPASS=name))
    assert (scratch/"calls/bypassed").read_text()==name and name not in audit.observe(scratch)
    assert p.returncode or p.stdout!=answers or audit.observe(scratch)!=required
    data["commands"].append(dict(command="TUI_BYPASS="+name+" $TMPDIR/linked",exit=p.returncode,
                                 refused="process" if p.returncode else "answers" if p.stdout!=answers else "missing K call"))
data["rung2"]=dict(arms=r["arms"],per_arm=n,wasm=n,vectors=answers.count("\tif "),generated=generated,
                   faults=len(config["faults"]),calls=sorted(required),bypasses_refused=len(required))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
print(data["rung1"],data["rung2"])
