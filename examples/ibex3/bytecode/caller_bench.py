"""@ref LLP 0046.044.004#comparison-design — invoked by the fixed Rust test."""
from pathlib import Path
import json
import shutil
import subprocess
import sys

import alternatives as alt
from live import LASER, engine, require
from sweep import region_cases


def experiment(root, out, image, proof, caller, quick):
    w = Path.cwd()
    libs = engine(root)
    apps = [w/(name+".ibc") for name in alt.APPS]
    for app in apps:
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{app.stem}.tsx", "-o", app], check=True)
    region_cases(w, root, libs, apps)
    src = w/"limited.lsrk"
    for name, digest, demand in [("limited", caller, 706301), ("quick", quick, 7737341)]:
        p = json.loads(subprocess.check_output([
            LASER, "test-region", src, w/"solver.lsrm", "--replay", w/"solver.cases",
            "--exact-body", "--caller", name, "--json"]))
        require(p["passed"] and p["test_only"] and not p["selectable"] and not p["proved"]
                and p["region_calls"] == p["cases"] == p["expected_cases"] == 521
                and p["exact_step_bound"] == demand and p["linked_exact_blake3"] == image
                and p["credit_proof_blake3"] == proof and p["caller_c_blake3"] == digest, p)
        print("checked before timing", p, flush=True)
    d = w/"portable"
    portable = json.loads(subprocess.check_output([
        LASER, "build", src, "--release", "--symbol-prefix", "portable_",
        "--emit-abi", d, "--static-lib", d/"liblimited.a", "--json"]))
    require(portable["verification_mode"] == "lean4", portable)
    shutil.copy(d/"liblimited.a", w)
    shutil.copy(d/"limited.rs", w)
    abi = (d/"limited.rs").read_text()
    for name in ("limited", "quick"):
        require(abi.count(f"portable_{name}(") == 2, "caller ABI")
        abi = abi.replace(f"portable_{name}(", f"measured_{name}(")
    (w/"measured.rs").write_text(abi)
    subprocess.run(["clang", "-std=c11", "-O3", "-fno-strict-aliasing", "-ffp-contract=off",
                    "-fno-fast-math", "-Dlaser_outer=laser_quick", "-c", "quick.c"], check=True)
    subprocess.run(["clang", "-std=c11", "-O3", "-fno-strict-aliasing", "-ffp-contract=off",
                    "-fno-fast-math", "-c", "outer.c", "fixed.c", "body.s"], check=True)
    subprocess.run(["ar", "rcs", "libmeasured.a", "outer.o", "quick.o", "fixed.o", "body.o"], check=True)
    alt.build_k(w)
    alt.build_driver(root, w, libs, callers=True)
    alt.measure(w, out, comparisons=14)
    alt.summarize(out)


if __name__ == "__main__":
    experiment(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:])
