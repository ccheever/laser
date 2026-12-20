"""Static K data -> object -> private Ibex3 archive. No run-time code generation."""
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess as sp
import sys
import time

from trial import HERE, PINS, digest, extract, frozen, size


def emit(compiler, out):
    tools = frozen()
    assert digest(compiler.read_bytes()) == tools["compiler"]
    assert digest(Path(os.environ["LASER_LEAN_CHECK"]).read_bytes()) == tools["checker"]
    out.mkdir()
    started = time.monotonic()
    report = json.loads(sp.check_output([
        compiler, "build", HERE/"scanner.lsrk", "--release", "--lean",
        "--emit-abi", out, "--static-lib", out/"lib.a", "--json"]))
    assert report["ok"] and report["verification_mode"] == "lean4"
    assert report["lean_total"] == report["lean_approved"] > 0 and report["checks_emitted"] == 0
    sp.run(["clang", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2", HERE/"emit.c",
            "-I", out, out/"lib.a", "-o", out/"render"], check=True)
    data = sp.check_output([out/"render"])
    bodies = {}
    for key in PINS:
        bodies[key], data = data[:size(key)], data[size(key):]
    assert not data
    assert {k: digest(v) for k, v in bodies.items()} == PINS
    print("Approved", report["lean_total"], "build ms", report["elapsed_ms"],
          "through emission s", round(time.monotonic()-started, 3), flush=True)
    return bodies


def regress(compiler, out):
    sample = out/"sample.lsrk"
    sample.write_text((HERE/"scanner.lsrk").read_text() + "\n" + (HERE/"cases.txt").read_text())
    report = json.loads(sp.check_output([
        compiler, "build", sample, "--release", "--lean",
        "--emit-abi", out, "--static-lib", out/"sample.a", "--json"]))
    assert report["ok"] and report["lean_total"] == report["lean_approved"] > 0
    sp.run(["clang", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2", HERE/"cases.c",
            "-I", out, out/"sample.a", "-o", out/"cases"], check=True)
    sp.run([out/"cases"], check=True)


def assemble(body, gap, obj):
    src = ".text\n.globl _asm_scan\n.p2align 6\n" + " nop\n"*gap + "_asm_scan:\n"
    src += "".join(f" .inst 0x{v:08x}\n" for v, in struct.iter_unpack("<I", body))
    src += " nop\n" * ((468-len(body))//4)
    sp.run(["clang", "-c", "-x", "assembler", "-", "-o", obj],
           input=src, text=True, check=True)


def link(root, bodies):
    # Only a private archive prepared for the common trial, never a live checkout.
    work = root / "vm"
    src = work / "crates/ibex-vm/src"
    assert (work/"lib-original.rs").is_file() and not (work/".git").exists()
    assert not any((work/f"{key}_{p}").exists() for key in PINS for p in "ab")
    original = (work/"original.rs").read_text()
    assert original.count("scan_json_string_ascii(&") == 2
    (src/"json.rs").write_text(original.replace("scan_json_string_ascii(&", "crate::common::delegate(&"))
    (src/"lib.rs").write_text((work/"lib-original.rs").read_text() + "\nmod common;\n")
    shutil.copyfile(root/"src/o5/vm/adapter.rs", src/"common.rs")
    for key, body in bodies.items():
        for p, gap in zip("ab", [0, 7]):
            obj = work/f"{key}_{p}.o"
            assemble(body, gap, obj)
            sp.run(["cargo", "rustc", "--quiet", "--offline", "--locked", "--release",
                    "-p", "ibex-vm", "--bin", "o5vm", "--", f"-Clink-arg={obj}"], cwd=work,
                   env=dict(os.environ, CARGO_TARGET_DIR=str(work/"target"),
                            CARGO_PROFILE_RELEASE_STRIP="none", RUSTFLAGS="-Ctarget-cpu=native"),
                   check=True)
            shutil.copy2(work/"target/release/o5vm", work/f"{key}_{p}")
    return extract(root)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        raise SystemExit("usage: python3 -B prepare.py LASER NEW-OUT [private-archive]")
    compiler, out = (Path(s).resolve() for s in sys.argv[1:3])
    bodies = emit(compiler, out)
    regress(compiler, out)
    if len(sys.argv) == 4:
        root = Path(sys.argv[3]).resolve()
        (root/"results").mkdir(exist_ok=True)
        dest = root/"results/staged.json"
        assert not dest.exists()
        record = dict(freeze=frozen(), linked=link(root, bodies))
        with dest.open("x") as result:
            result.write(json.dumps(record, indent=2, sort_keys=True) + "\n")
