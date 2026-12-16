"""Run the original suites with mesh.rs replaced, including source contact."""
import hashlib
from overlay import install
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0, "oracle")
from check import build, crate, evidence, laser, run
from integration import summarize, copy_workspace
from exchange import providers
from transport import joined

here = Path("mesh/oracle")
packages = ("heightfields", "hulls", "3d")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compile_join():
    code = joined()
    (build/"joined.lsrk").write_text(code)
    run(laser, "build", "joined.lsrk", "--release", "--lean", "--emit-abi", "joined-abi")
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "joined-abi/joined.c", "-o", "joined.o")
    run("ar", "rcs", "libjoined.a", "joined.o")
    run("rustc", "--edition=2021", "-O", "--crate-type=rlib", "--crate-name=group_bridge",
        "joined-abi/joined.rs", "-L.", "-lstatic=joined", "-o", "libgroup_bridge.rlib")
    print("Joined native library", sha(build/"joined.lsrk"), flush=True)


def workspace(patched):
    game = crate.parents[1]
    work = build/("integrated" if patched else "reference")
    if work.exists():
        shutil.rmtree(work)
    copy_workspace(game,work)
    if patched:
        install(work/"game/physics/3d/src")
    for pkg in packages:
        for path in (game/"physics"/pkg/"tests").rglob("*"):
            if path.is_file():
                assert path.read_bytes() == (work/"game"/path.relative_to(game)).read_bytes()
    return work/"game"


def suites(patched):
    game = workspace(patched)
    env = os.environ.copy()
    side = "adapted" if patched else "stock"
    if patched:
        flags = f"-Ldependency={build} --extern group_bridge={build}/libgroup_bridge.rlib"
        env.update(RUSTFLAGS=flags, RUSTDOCFLAGS=flags)
    else:
        # A distinct build prevents reuse of an executable with the original
        # CARGO_MANIFEST_DIR embedded in the fixture writer.
        env.update(RUSTFLAGS="--cfg p3_mesh_reference")
    report = {}
    def test(name, pkg, args):
        cmd = ["cargo", "test", "--locked", "--offline", "--release", "--no-fail-fast",
               "-p", "exact-game-physics-"+pkg, *args]
        log = build/(side+"-"+name+".log")
        with log.open("w") as stream:
            p = subprocess.run(cmd, env=env, cwd=game, stdout=stream, stderr=subprocess.STDOUT)
        report[name] = summarize(log.read_text(), [dict(command=cmd, exit=p.returncode)])
        print(side, name, report[name]["totals"], flush=True)
        (build/(side+".json")).write_text(json.dumps(report, indent=2)+"\n")
    for pkg in packages:
        test(pkg, pkg, ["--", "--test-threads=1"])
    test("corpus", "3d", ["--lib", "--", "--include-ignored", "--test-threads=1",
         "geometry::mesh::compatibility::", "geometry::poly::seam_tests::", "geometry_corpus::meshes::"])
    test("slide", "3d", ["--test", "interior_edges", "--", "--include-ignored", "--test-threads=1"])
    # The writer changes the fixture. Run it last in its own disposable tree.
    test("saves", "3d", ["--test", "mesh_saves", "--", "--include-ignored", "--test-threads=1"])
    report["recorded"] = {f: sha(game/"physics/3d/tests/main-mesh"/f) for f in ("mesh.save.hex","mesh.obs")}
    (build/(side+".json")).write_text(json.dumps(report, indent=2)+"\n")
    return report


def compare(stock, adapted):
    report = dict(compiler=evidence["compiler"], exact3=evidence["exact3"], rustc=evidence["rustc"],
                  host=evidence["host"], providers=providers, stock=stock, adapted=adapted,
                  files={p:sha(build/p) for p in ("joined.lsrk","joined-abi/joined.rs","joined.o",
                         "integrated/game/physics/3d/src/geometry/mesh.rs")})
    Path("mesh/integration.json").write_text(json.dumps(report, indent=2)+"\n")
    assert stock.keys()==adapted.keys()
    for name in stock:
        if name=="recorded":
            assert stock[name]==adapted[name],name
            continue
        assert stock[name]["tests_sha256"]==adapted[name]["tests_sha256"],name
        assert stock[name]["exit"]==adapted[name]["exit"],name
        assert [test for test,_ in stock[name]["failures"]]==[test for test,_ in adapted[name]["failures"]],name
        # Preserve the full diagnostics and require exact normalized parity too.
        assert stock[name]["failures"]==adapted[name]["failures"],name
        assert stock[name]["totals"]==adapted[name]["totals"],name
        passed,failed,ignored=adapted[name]["totals"]
        assert passed>0 and failed==len(adapted[name]["failures"]),name
        assert adapted[name]["exit"]==(101 if failed else 0),name
        if name!="3d": assert failed==0,name
        if name in ("corpus","slide","saves"): assert ignored==0,name
    for failure,reason in adapted["3d"]["failures"]:
        print("Stock and adapted failure",failure,next((line for line in reason.splitlines() if "assertion" in line),reason[:160]),flush=True)
    return report


def execute():
    compile_join()
    return compare(suites(False), suites(True))


if __name__=="__main__":
    if sys.argv[1]=="build": compile_join()
    elif sys.argv[1]=="compare":
        compare(*(json.loads((build/(side+".json")).read_text()) for side in ("stock","adapted")))
    else: suites(sys.argv[1]=="adapted")
