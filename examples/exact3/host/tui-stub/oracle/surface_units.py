"""One ordered set of surface controllers for the isolated and live suites."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import unit_samples
from laser_test import report

UNITS=("events","creation","captions","route","walk","notes","describe","registration")
NUM=[Path("vendor/num", key+".lsrk") for key in ("records","decimal","writer","lib","digits")]
# Use the exact Plan formatter also consumed by the wire diagnostics.
NUM.append(Path("surface/vendor/plan/values/num_text.lsrk"))
SIBLINGS=("surface_listener","surface_js_context","surface_bytes","value_traversal","text","root_frame")


def sources():
    return [Path("controllers", key+".lsrk") for key in UNITS]


def tests(key):
    return Path("controllers/oracle", key+".lsrk").read_text()


def dependencies(key):
    from sources import LABELS
    if key=="notes": return list(map(Path,LABELS[:4]))
    if key=="describe": return list(map(Path,LABELS))+NUM
    return [Path("vendor/base/text.lsrk")] if key in ("captions","registration") else []


def stage(tmp):
    tmp.mkdir(exist_ok=True)
    shutil.copyfile("types.lsrk", tmp/"types.lsrk")
    for module in SIBLINGS:
        shutil.copyfile(f"shared/{module}.lsrk", tmp/f"{module}.lsrk")


def verify(tmp):
    from groups import combine
    stage(tmp)
    laser = os.environ["LASER"]
    deps = list(dict.fromkeys(p for key in UNITS for p in dependencies(key)))
    joined = tmp/"controllers.lsrk"
    joined.write_text(combine(p.read_text() for p in deps + sources()))
    suite = tmp/"tests.lsrk"
    suite.write_text(joined.read_text()+"\n".join(map(tests, UNITS)))
    build = json.loads(subprocess.check_output([laser,"build",joined,"--release","--lean",
        "--static-lib",tmp/"libcontrollers.a","--json"]))
    assert build["ok"] and build["verification_mode"]=="lean4"
    r = report(subprocess.check_output([laser,"test",suite,"--json"]),suite)
    wasm = tmp/"tests.wasm"
    subprocess.run([laser,"build",suite,"--release","--lean","--target=wasm32","-o",wasm],check=True)
    n = int(subprocess.check_output(["node","oracle/wasm.js",wasm]))
    assert n == r["passed"]
    return dict(sources=list(map(str,sources())),per_arm=n,wasm=n,arms=r["arms"],
                approved=build["lean_approved"],residual=build["lean_total"]-build["lean_approved"])


def record(key, out):
    with open(out) as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    assert rows
    file=key+".lsrk"
    lines=Path("controllers",file).read_text().splitlines()
    for r in rows:
        assert r["file"]==file and r["result"]=="refused",r
        assert r["was"] in lines[int(r["line"])-1],r
    with Path("controllers",key+"-mutations.tsv").open("w") as stream:
        writer=csv.DictWriter(stream, "file line class was became result".split(), delimiter="\t",
                              lineterminator="\n",extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)
    unit_samples.record('controllers', sys.modules[__name__], key)


def mutate(key):
    assert key in UNITS
    import sweep
    if unit_samples.current("controllers", sys.modules[__name__], key):
        return
    tmp=Path(os.environ["TMPDIR"])/("sample-surface-"+key)
    stage(tmp)
    file=key+".lsrk"
    shutil.copyfile(Path("controllers",file),tmp/file)
    (tmp/"tests").write_text(unit_samples.test_input(sys.modules[__name__], key))
    out=tmp/"mutations.tsv"
    sweep.run(tmp, file, "main.lsrk", unit_samples.command(key), out)
    record(key,out)


if __name__=="__main__":
    for key in sys.argv[1:] or UNITS:
        mutate(key)
