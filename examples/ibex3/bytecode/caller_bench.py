"""@ref LLP 0046.044.004#comparison-design — invoked by the fixed Rust test."""
from pathlib import Path
import json
import shutil
import subprocess
import sys

import alternatives as alt
from live import LASER, engine, require
from sweep import region_cases


def local_entry(source):
    # @ref LLP 0046.044.005#trial — same generated C statements and
    # order, but the transient register image cannot escape to the call.
    # Restrict this test to the pinned solver, which has no at() bindings.
    bind = "static void bind_frame(void) {"
    check_sig = "static int entry(void){"
    require(source.count(bind) == source.count(check_sig) == 1, "entry shape")
    before, assignments = source.split(bind)
    # Bindings are straight-line assignments. Entry can have nested
    # blocks. Keep them all through the brace before bind_frame.
    put, end, _ = assignments.partition("\n}")
    entry = before.split(check_sig, 1)[1]
    check, close, gap = entry.rpartition("\n}")
    require(end and close and not gap.strip(), "incomplete entry or bindings")
    require("at(" not in put and "at(" not in check, "global cursor")
    local = (put + "\n" + check).replace("frame.", "context->")
    require("frame" not in local, "global access")
    marker = "uint64_t laser_inner("
    require(source.count(marker) == 1, marker)
    fn = ("static inline __attribute__((always_inline)) int check_local("
          "Frame *context, const uint64_t *arg) {\n"+local+"\n}\n")
    return source.replace(marker, fn+marker).replace("laser_site", "local_site")


def experiment(root, out, image, proof, caller, quick, direct):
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
        if direct:
            require(p["direct_site_checked"] and p["direct_leaf_blake3"] == direct
                    and p["direct_linked_words"] == 193, p)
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
    cc = ["clang", "-std=c11", "-O3", "-mno-red-zone", "-fstack-usage", "-fno-strict-aliasing",
          "-ffp-contract=off", "-fno-fast-math", "-c"]
    subprocess.run(cc+["-Dlaser_outer=laser_quick", "quick.c"], check=True)
    extra = []
    rename = []
    if direct:
        (w/"registers.rs").write_text(abi.replace("measured_", "registers_"))
        rename = ["-Dlaser_trial=frame_trial", "-Dtrial_begin=frame_begin", "-Dtrial_end=frame_end"]
        subprocess.run(cc+["-Dlaser_inner=register_inner", "-Dlaser_outer=register_quick",
                           "quick.c", "-o", "quick_direct.o"], check=True)
        subprocess.run(cc+["-Dlaser_inner=register_inner", "-Dlaser_outer=register_quick",
                           "-Dlaser_quick=register_quick", "-Dprepare_image=prepare_direct",
                           "-Dmeasured_limited=registers_limited", "-Dmeasured_quick=registers_quick",
                           "registers.c"], check=True)
        subprocess.run(["clang", "-c", "registers.s", "-o", "leaf.o"], check=True)
        # Restore the previous capacity, keeping the exact same callback,
        # local entry checks and linked direct site as the measured version.
        (w/"wide.rs").write_text(abi.replace("measured_", "wide_"))
        legacy = (w/"quick.c").read_text()
        for slots in ("values", "ptr"):
            marker = slots+"[7]={0}"
            require(legacy.count(marker)==1, "solver argument array")
            legacy = legacy.replace(marker, slots+"[64]={0}")
        (w/"wide.c").write_text(legacy)
        subprocess.run(cc+["-Dlaser_inner=local_inner", "-Dlaser_outer=wide_outer",
                           "wide.c"], check=True)
        (w/"local.rs").write_text(abi.replace("measured_", "local_"))
        (w/"local.c").write_text(local_entry((w/"registers.c").read_text()))
        subprocess.run(cc+["-Dlaser_inner=local_inner", "-Dlaser_outer=local_quick_outer",
                           "quick.c", "-o", "quick_local.o"], check=True)
        subprocess.run(cc+["-DLOCAL_ENTRY", "-Dlaser_inner=local_inner",
                           "-Dlaser_mismatch=local_mismatch", "-Dmonitor_registers=monitor_local",
                           "-Dlaser_outer=local_quick_outer", "-Dlaser_quick=local_quick_outer",
                           "-Dprepare_image=prepare_local", "-Dmeasured_limited=local_limited",
                           "-Dmeasured_quick=local_quick", "local.c"], check=True)
        extra = ["quick_direct.o", "registers.o", "leaf.o", "quick_local.o", "local.o", "wide.o"]
    subprocess.run(cc+rename+["outer.c", "fixed.c"], check=True)
    subprocess.run(["clang", "-c", "body.s"], check=True)
    subprocess.run(["ar", "rcs", "libmeasured.a", "outer.o", "quick.o", "fixed.o", "body.o",
                    *extra], check=True)
    if direct:
        for source in ("fixed", "registers", "local", "quick", "quick_direct", "quick_local", "wide"):
            for stack in (w/(source+".su")).read_text().splitlines():
                print("stack", source, stack, flush=True)
    alt.build_k(w)
    alt.build_driver(root, w, libs, callers=True, handoff=bool(direct))
    alt.measure(w, out, comparisons=21 if direct else 14)
    alt.summarize(out)


if __name__ == "__main__":
    experiment(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:])
