"""Run inside the sourced base lane. No source edits during mutation trials."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
import sys

root = Path(__file__).resolve().parent.parent
os.chdir(root)
scratch = Path(os.environ["LANE_ROOT"]) / "scratch"
os.environ["TMPDIR"] = str(scratch)
tools = scratch / "bin"
tools.mkdir(exist_ok=True)
os.environ["PATH"] = f"{tools}:/opt/homebrew/opt/llvm@22/bin:" + os.environ["PATH"]
if not (tools / "ar").exists():
    (tools / "ar").symlink_to(shutil.which("llvm-ar"))
laser = os.environ["LASER"]


def run(*args, **kw):
    return sp.run(args, check=True, text=True, **kw)


def check(name):
    d = scratch / name
    d.mkdir(exist_ok=True)
    src = root / (name + ".lsrk")
    print(name, flush=True)
    run(laser, "test", src, "--json")
    # Explicit target selection needs one standalone file. Exercise real
    # sibling imports above and the same bodies joined for both ABI builds.
    if name == "json":
        body = ""
        for dep in ["text", "number"]:
            source = (root / (dep + ".lsrk")).read_text()
            body += re.sub(r"(?m)^@export_abi\npub fn test_base_.*\n(?:\t.*\n)*", "", source)
        body += re.sub(r"(?m)^from .*\n", "", src.read_text())
        src = d / "json.lsrk"
        src.write_text(body)
    for target in ["native64", "wasm32"]:
        flags = ["--target=" + target, "--lean"]
        with (d / (target + ".json")).open("w") as f:
            run(laser, "verify", src, *flags, "--json", stdout=f)
        build = [laser, "build", src, *flags, "--release"]
        if target == "native64":
            run(*build, "--emit-abi", d, "--static-lib", d / "libbase.a")
        else:
            wasm = sp.run([*build, "-o", d / "test.wasm"], text=True, stderr=sp.PIPE)
            if wasm.returncode:
                (d / "wasm-error").write_text(wasm.stderr)
                if name != "vector" or "undeclared identifier 'LaserArena'" not in wasm.stderr:
                    raise RuntimeError(wasm.stderr)
                proof = json.loads((d / "wasm32.json").read_text())
                print("BLOCKED Wasm Arena execution", wasm.stderr.splitlines()[1],
                      "LEAN %d/%d" % (proof["lean_approved_sites"], proof["lean_total_sites"]), flush=True)
                continue
            run("node", "oracle/wasm.js", d / "test.wasm")

    env = dict(os.environ, BASE_BINDINGS=str(d / (name + ".rs")),
               BASE_CASES=str(root / "oracle" / (name + ".rs")))
    run("cargo", "rustc", "--offline", "--locked", "--release",
        "--manifest-path", "oracle/Cargo.toml", "--", "-Lnative=" + str(d),
        "-lstatic=base", env=env)
    exe = Path(env["CARGO_TARGET_DIR"]) / "release/base-oracle"
    output = run("/usr/bin/time", "-l", exe, stdout=sp.PIPE).stdout
    print(output, flush=True)
    (d / "results").write_text(output)
    for line in (root / "oracle/mutations.tsv").read_text().splitlines():
        module, old, new = line.split("\t")
        if module != name:
            continue
        code = src.read_text()
        assert old in code, old
        mutant = d / "mutation.lsrk"
        mutant.write_text(code.replace(old, new, 1))
        p = sp.run([laser, "test", mutant, "--json"], text=True, stdout=sp.PIPE)
        assert p.returncode and json.loads(p.stdout)["failed"] > 0, (line, p.stdout)
        print("caught", line, flush=True)


for module in sys.argv[1:] or ["text", "codec", "vector", "table", "order", "number"]:
    check(module)
