"""Join the K files, run the real crate and replay the same answers on both targets."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(os.environ["LANE_ROOT"])
LASER = os.environ["LASER"]
OUT = ROOT / "scratch" / "core"
OUT.mkdir(exist_ok=True)
os.environ["TMPDIR"] = str(OUT)
API = Path(__file__).resolve().parents[1]
os.chdir(API)
SOURCES = ["shared.lsrk", "vendor/layout/unit/lib.lsrk", "core/budget.lsrk", "core/ratio.lsrk", "core/types.lsrk", "core/host.lsrk"]


def run(*args, capture=False, cwd=API):
    return subprocess.run(args, cwd=cwd, check=True, text=True,
                          stdout=subprocess.PIPE if capture else None).stdout


def rust():
    artifacts = run("cargo", "build", "--release", "--offline", "--locked",
                    "-p", "exact-layout", "--message-format=json", cwd=ROOT / "rust", capture=True)
    libs = {a["target"]["name"]: Path(f) for a in map(json.loads, artifacts.splitlines())
            if a["reason"] == "compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    return ["--edition=2024", "-Copt-level=3", "-Cpanic=abort", "-Ccodegen-units=1",
            "--extern", f"exact_layout={libs['exact_layout']}",
            *sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})]


def join(extra=()):
    return "\n".join(Path(f).read_text() for f in [*SOURCES, *extra])


def verify(path, target):
    data = run(LASER, "verify", path, "--target=" + target, "--lean", "--json", capture=True)
    (OUT / f"{path.stem}-{target}.json").write_text(data)
    report = json.loads(data)
    assert report["ok"] and report["lean_certify_ok"]
    approved = report["lean_approved_sites"]
    total = report["lean_total_sites"]
    print(f"{path.stem} {target} Lean {approved}/{total} approved, {total-approved} residual")


def build(src, target, args):
    data = run(LASER, "build", src, "--target=" + target, "--release", "--lean",
               *args, "--json", capture=True)
    (OUT / f"{src.stem}-{target}-build.json").write_text(data)
    assert json.loads(data)["ok"]


def main():
    core = OUT / "core.lsrk"
    core.write_text(join())
    tests = OUT / "tests.lsrk"
    tests.write_text(join(["core/tests.lsrk"]))
    run(LASER, "test", tests, "--target=native64", "--json")
    probe = OUT / "layout.lsrk"
    probe.write_text(join(["oracle/probe.lsrk"]))
    for target in ["native64", "wasm32"]:
        verify(core, target)
        verify(probe, target)
    flags = rust()
    os.environ["LA_BINDING"] = str(OUT / "layout.rs")
    exe = OUT / "check"
    wire = OUT / "cases.bin"
    wasm = OUT / "layout.wasm"
    for extra in [[], ["--force-all-checks"]]:
        print("forced checks" if extra else "release")
        build(probe, "native64", ["--emit-abi", OUT, "--static-lib", OUT / "liblayout.a", *extra])
        run("rustc", *flags, f"-Lnative={OUT}", "-lstatic=layout", API / "oracle/check.rs", "-o", exe, cwd=ROOT / "rust")
        run(exe, wire)
        build(probe, "wasm32", ["-o", wasm, *extra])
        run("node", "oracle/check.mjs", wasm, wire)


if __name__ == "__main__":
    main()
