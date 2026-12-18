"""Rebuild in an empty directory. Requires the sibling check.py control run."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
BASE = HERE.parent
LEAN = BASE.parents[2] / "lean/LaserCheck"
LASER = Path(os.environ["LASER"]).resolve()
AXIOMS = "[propext, Classical.choice, Quot.sound]"


def require(ok, msg):
    if not ok:
        raise ValueError(msg)


def run(*args, fail=None):
    p = subprocess.run(args, capture_output=True, text=True, timeout=120)
    if fail:
        require(p.returncode == 1 and fail in p.stderr and not p.stdout, p)
    else:
        require(p.returncode == 0, p)
    return p.stdout


def compile_lean(w, name, claim=None, rejection=None):
    start = time.monotonic()
    paths = [w, w.parent/"isolated"]
    env = dict(os.environ, ELAN_TOOLCHAIN=(LEAN/"lean-toolchain").read_text().strip(),
               LEAN_PATH=os.pathsep.join(map(str, paths)))
    src = w/(name+".lean")
    p = subprocess.run(["lean", "-j2", "-M2048", "-DwarningAsError=true", "-o",
                        name+".olean", name+".lean"], cwd=w, env=env,
                       capture_output=True, text=True, timeout=120)
    log = p.stdout+p.stderr
    src.with_suffix(".log").write_text(log)
    print(w.name, name, round(time.monotonic()-start, 3), flush=True)
    if rejection:
        require(p.returncode == 1 and rejection in log and
                (("type mismatch" in log.lower()) if name != "Pin" else "decide" in log), log[:600])
    else:
        lines = [f"'{claim}' depends on axioms: {AXIOMS}"] if claim else []
        require(p.returncode == 0 and log.splitlines() == lines, log[:600])


def isolate(w):
    w.mkdir()
    # No provider, generated question or other project artifacts on LEAN_PATH.
    (w/"LaserCheck").mkdir()
    for model in ["RegionCredits","EditOutcome","EditClient"]:
        shutil.copy(LEAN/"LaserCheck"/(model+".lean"),w/"LaserCheck")
        compile_lean(w,"LaserCheck/"+model)
    # Only change the source of the shared interpreter definitions.
    prefix = (BASE/"Prefix.lean").read_text()
    require(prefix.startswith("import Question\n"), "Prefix imports changed")
    (w/"Prefix.lean").write_text(prefix.replace("import Question", "import LaserCheck.EditClient", 1))
    compile_lean(w, "Prefix")
    for name in ["Consumer", "Falsify"]:
        shutil.copy(HERE/(name+".lean"), w)
        compile_lean(w, name, "ImportLaw.consumer" if name == "Consumer" else None)
    require([l for l in (w/"Consumer.lean").read_text().splitlines()
             if l.startswith("import ")] == ["import Prefix"], "consumer imports")


def snapshot(w):
    return {p.name: (p.stat().st_mtime_ns, hashlib.sha256(p.read_bytes()).hexdigest())
            for p in w.rglob("*.olean")}


def sources(w, schedule, config="one", rename=False):
    w.mkdir()
    graph = (BASE/(config+".lsrm")).read_text()
    worker = (HERE/"worker.lsrk").read_text()
    if config == "two":
        worker = worker.replace("dst[i]=value", "dst[i]=value+%value")
    if rename:
        graph = graph.replace("advance", "renamed")
        worker = ("pub fn unrelated(n: u32) -> u32:\n\tfacets no_gc, fuel\n\treturn n\n\n"
                  + worker.replace("advance", "renamed"))
    (w/"code.lsrm").write_text(graph)
    (w/"worker.lsrk").write_text(worker)
    shutil.copy(HERE/("provider.lsrk" if schedule == "A" else "single.lsrk"), w/"provider.lsrk")
    shutil.copy(HERE/"app.lsrk", w)
    local = "\n".join((w/(m+".lsrk")).read_text() for m in ["worker","provider","app"])
    (w/"local.lsrk").write_text(re.sub(r'^from .*$', '', local, flags=re.M))


def project(w, provider="provider", fail=None):
    return run(LASER, "query", "region", w/"app.lsrk", w/"code.lsrm",
               "--value-input", "--caller", "worker.checked", "--project-clients",
               provider+".split,app.last", fail=fail)


def closed(q):
    return [re.search(r"^def "+d+r" .*?(?=^def |^abbrev |^end )", q, re.M | re.S)[0].strip()
            for d in ["portable", "trial", "caller", "client0Code", "client0", "client1Code", "client1"]]


def prove(w, c, schedule, config, rename=False):
    sources(w, schedule, config, rename)
    q = project(w)
    flat = run(LASER, "query", "region", w/"local.lsrk", w/"code.lsrm", "--value-input",
               "--caller", "checked", "--clients", "split,last")
    require(closed(q) == closed(flat), "changed closed question")
    data = (c/"image").read_bytes()
    words = [int.from_bytes(data[i:i+4], "little") for i in range(0,len(data),4)]
    (w/"Question.lean").write_text(q+f"\ntheorem image : Direct.trial.words = {words} := by decide +kernel\n")
    shutil.copy(BASE/"cfg"/(config+".lean"), w/"Config.lean")
    shutil.copy(HERE/("TwoCalls.lean" if schedule == "A" else "OneCall.lean"), w/"Plan.lean")
    names = ["Question","Worker","Config","Arm","Guard","Bind"]
    for name in names + (["Clients"] if schedule == "A" else []) + ["Plan","Application"]:
        if name in ("Bind","Application"):
            shutil.copy(HERE/(name+".lean"), w)
        elif name in ("Worker","Arm","Guard","Clients"):
            shutil.copy(BASE/(name+".lean"), w)
        compile_lean(w, name, {"Bind":"Binding.observer","Application":"Binding.application"}.get(name))
    shutil.copy(HERE/"Copy.lean",w)
    if config == "two":
        compile_lean(w,"Copy",rejection="supplies copy")
    else:
        compile_lean(w,"Copy","Binding.requiredCopy")
    # Hold the original words fixed even after a successful semantic proof.
    pin = (c.parent/"one/image").read_bytes()
    expected = [int.from_bytes(pin[i:i+4],"little") for i in range(0,len(pin),4)]
    (w/"Pin.lean").write_text("import Question\n"+
        f"example : Direct.trial.words = {expected} := by decide +kernel\n")
    if config == "one":
        compile_lean(w,"Pin")
    else:
        compile_lean(w,"Pin",rejection="is false")
    # This direct machine replay is on the flattened control only.
    leaf = run(c.parent/"digest", c/"image").strip()
    for entry in ["checked", "split", "last"]:
        j = json.loads(run(LASER, "test-region", w/"local.lsrk", w/"code.lsrm",
                           "--replay", c/entry, "--exact-body", "--caller", entry, "--json"))
        (w/(entry+".json")).write_text(json.dumps(j))
        n = len((c/entry).read_text().splitlines())
        require(j["passed"] and j["cases"] == j["expected_cases"] == n > 0 and
                j["region_calls"] > 0 and j["direct_site_checked"] and j["caller"] == entry
                and j["direct_leaf_blake3"] == leaf and j["test_only"]
                and not j["selectable"] and not j["proved"], j)
        print(w.name, entry, n, j["region_calls"], flush=True)
    return q, leaf


def mutations(root, control):
    # Recompile the actual binding, never import the positive Question.
    for label, module, before, after in [
        ("retarget","app","provider.lsrk","twin.lsrk"),
        ("cut","app","let n=split(src:, edit dst:, cut:)",
         "let z:u32=0\n\tlet n=split(src:, edit dst:, cut:z)"),
        ("extra","app","let n=split","let unused=split(src:, edit dst:, cut:)\n\tlet n=split"),
        ("continue","app","dst[n-1]","dst[0]"),
        ("first","provider",".tail",".take"),
        ("stop","provider","left!=0","left==0"),
    ]:
        w = root/label
        sources(w,"A")
        p = w/(module+".lsrk")
        require(before in p.read_text(), label)
        p.write_text(p.read_text().replace(before,after))
        if label == "retarget":
            shutil.copy(w/"provider.lsrk", w/"twin.lsrk")
            project(w, fail="missing module provider")
            changed = project(w, "twin")
            require(closed(control) == closed(changed), "retarget changed semantics")
        else:
            changed = project(w)
        require(control != changed, label)
        (w/"Question.lean").write_text(changed)
        compile_lean(w,"Question")
        shutil.copy(HERE/"Bind.lean",w)
        if module == "app":
            compile_lean(w,"Bind",rejection="Direct.sites1" if label=="retarget" else "Direct.open1")
        else:
            compile_lean(w,"Bind","Binding.observer")
            # Check the schedule itself before any provider semantics.
            source = (HERE/"TwoCalls.lean").read_text().replace("import Clients","")
            (w/"Shape.lean").write_text(source.split("theorem provider ")[0]+"\nend Binding\n")
            compile_lean(w,"Shape",rejection="Direct.client0Code")
    # Swap only an abstract hook. Every closed command and site still agrees.
    w = root/"ordinal"
    w.mkdir()
    changed = control.replace("(_hooks 1)","(_hooks 0)",1)
    require(control != changed and closed(control)==closed(changed),"hook mutation")
    (w/"Question.lean").write_text(changed)
    compile_lean(w,"Question")
    shutil.copy(HERE/"Bind.lean",w)
    compile_lean(w,"Bind","Binding.observer")
    shape = (HERE/"TwoCalls.lean").read_text().replace("import Clients","")
    (w/"Shape.lean").write_text(shape.split("theorem provider ")[0]+"\nend Binding\n")
    compile_lean(w,"Shape",rejection="Direct.open0")
    print("Rejected six stale bindings and a changed open hook", flush=True)


def main(root, control):
    root.mkdir()
    iso = root/"isolated"
    isolate(iso)
    stamp = snapshot(iso)
    print("Isolated",stamp,flush=True)
    for schedule in ["A","B"]:
        first, pin = prove(root/(schedule+"one"),control/"one",schedule,"one")
        for config in ["rebound","two"]:
            _, leaf = prove(root/(schedule+config),control/config,schedule,config)
            require(leaf != pin, "unexpected match to original physical demand")
        again, leaf = prove(root/(schedule+"rename"),control/"one",schedule,"one",True)
        require(leaf == pin and closed(first) == closed(again) and first != again,
                "rename must change declaration IDs, not the leaf or closed body")
    mutations(root,project(root/"Aone"))
    require(stamp == snapshot(iso), "consumer was rebuilt")
    print("Same consumer artifact across both schedules and all placements")


if __name__ == "__main__":
    main(*[Path(a).resolve() for a in sys.argv[1:]])
