"""Rebuild Ultra's owner with three K readers and recheck all four linked procedures."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
COMMON = HERE.parent.parent
ULTRA = "e31e75f64a72a408b5898b605d7a457d5c8c3e77"
LASER = "334569303ae682d242d7f0a6c4483445731ac8f0d8e24cc53a3129ef5d0f1e47"
CHECKER = "431d2ba27a0c69c9085947fa20b3d35c971327feeed2f5f3271779e2fc844159"
NAMES = ("indexed", "unfolded")


def k_entry(laser, name, image=None):
    linked = ["--require-linked-entries", image] if image else []
    row = json.loads(sp.check_output([
        laser, "query", "entry", HERE/"peek.lsrk", HERE/(name+".lsrm"), "--symbol-prefix",
        name+"_", "--json", *linked]))
    assert not any(row[field] for field in ("proved", "selectable", "runtime_binding_verified"))
    scratch = ["x9"] if name == "unfolded" else []
    assert row["written"] == row["clobbers"] == ["x0", "x8", *scratch, "nzcv"]
    assert row["symbol"] == "_"+name+"_peek"
    return row


def validate(start, offset, text, at, pc, words):
    i, rem = divmod(pc-start, 4)
    assert not rem and i >= 0 and at == offset + 4*i
    assert list(text[i:i+len(words)]) == words


def controls(start, offset, text, at, pc, words):
    for args in ((at+4, pc, words), (at, pc+4, words), (at, pc, [words[0]^1, *words[1:]])):
        try:
            validate(start, offset, text, *args)
        except AssertionError:
            continue
        raise AssertionError("inconsistent image witness passed")


def stage(tmp, laser, adapter):
    abi = tmp/"abi"
    info = json.loads(sp.check_output([
        laser, "build", HERE/"peek.lsrk", "--release", "--lean", "--symbol-prefix", "portable_",
        "--emit-abi", abi, "--static-lib", abi/"peek.a", "--json"]))
    assert info["ok"] and info["verification_mode"] == "lean4" and not info["checks_emitted"]
    assert info["lean_approved"] == info["lean_total"] > 0
    with (tmp/"reader.s").open("w") as f:
        print(".text", file=f)
        for name in NAMES:
            row = k_entry(laser, name)
            if adapter:
                adapter.emit(tmp, laser, name, f, before=True)
            print(f".p2align 4\n.globl _{name}_peek\n_{name}_peek:", file=f)
            for word in row["words"]:
                print(f".long {word}", file=f)
            if adapter:
                adapter.emit(tmp, laser, name, f, before=False)
    sp.run(["clang", "-c", "reader.s"], check=True, cwd=tmp)


def object_words(archive, expected=None):
    # This library must contain a single text section, starting at peek.
    # Compare its entire contents. Do not guess where the first RET ends.
    syms = sp.check_output(["nm", "-n", archive], text=True).splitlines()
    assert [s for s in syms if " T " in s] == (expected or ["0000000000000000 T _portable_peek"])
    obj = sp.check_output(["xcrun", "otool", "-s", "__TEXT", "__text", archive], text=True)
    label = "(__TEXT,__text) section"
    assert obj.count(label) == 1
    words = []
    for row in obj.split(label)[1].strip().splitlines():
        addr, *chunk = row.split()
        assert int(addr, 16) == 4*len(words) and chunk and all(len(x) == 8 for x in chunk)
        words.extend(int(x, 16) for x in chunk)
    assert words and words[-1] == 0xd65f03c0
    return words


def link(tmp, laser, bundle, owned, ou, checker, adapter, worker=None):
    sys.path.insert(0, str(owned))
    import build
    import transport  # Register Ultra’s exercise dependencies before binding the new image.
    from exercise import pinned
    pinned(bundle)
    stage(tmp, laser, adapter)
    build.emit(ou, tmp)
    shutil.copyfile(checker, tmp/"delta")
    (tmp/"delta").chmod(0o755)
    (tmp/"table").write_bytes(build.packed(bundle))
    for app in build.APPS:
        shutil.copyfile(bundle/(app+".in"), tmp/(app+".in"))
        (tmp/(app+".live")).write_bytes(build.archive(bundle, app))
    gate = sp.check_output([ou, "emit", owned/"settle.ou"], text=True)
    assert gate.count("static inline uint32_t u_settle(") == 2
    (tmp/"settle.c").write_text(gate.replace("static inline uint32_t u_settle(", "uint32_t u_settle("))
    sp.run([*build.FLAGS, "-flto", "-c", "settle.c", "size.c", "fused.c"], cwd=tmp, check=True)
    # Only change the driver below the original validator, producer and keys.
    sample, sep, _ = (owned/"main.rs").read_text().partition("fn batch<")
    assert sep
    (owned/"k_driver.rs").write_text(sample + (HERE/"host.rs").read_text())
    objects = ("size.o", "fused.o", "settle.o", "reader.o", "abi/peek.a")
    if adapter:
        objects += adapter.extra(tmp, laser, owned)
    exe = tmp/"read"
    sp.run(["rustc", build.TOOLCHAIN, "--edition=2021", "-Ctarget-cpu=native", "-O",
            "-Ccodegen-units=1", "-Clto=fat", "-Dwarnings", *(["--cfg", "split"] if adapter else []),
            *(["--cfg", "handoff"] if worker else []), owned/"k_driver.rs", "-o", exe,
            *("-Clink-arg="+name for name in objects)], check=True, cwd=tmp)
    if worker:
        worker.bind(owned/"linked", exe)
    import proof
    from machine.check import text_section
    raw, start, offset, text = text_section(exe)
    nm = sp.check_output(["nm", "-n", exe], text=True).splitlines()
    images = {}
    for name in NAMES:
        row = k_entry(laser, name, exe)
        words = row["words"]
        at, pc = row["linked"]["file_offset"], int(row["linked"]["address"], 16)
        assert f"{pc:016x} T _{name}_peek" in nm
        validate(start, offset, text, at, pc, words)
        assert raw[at:at+4*len(words)] == struct.pack(f"<{len(words)}I", *words)
        controls(start, offset, text, at, pc, words)
        images[name] = (pc, words)
        print(name, hex(pc), len(words), "words")
    [address] = [int(line.split()[0], 16) for line in nm if line.endswith(" T _portable_peek")]
    i, rem = divmod(address-start, 4)
    assert not rem and i >= 0
    words = object_words(tmp/"abi/peek.a")
    at = offset+4*i
    validate(start, offset, text, at, address, words)
    assert raw[at:at+4*len(words)] == struct.pack(f"<{len(words)}I", *words)
    images["portable"] = (address, words)
    print("portable", hex(address), len(words), "words")
    controls(start, offset, text, offset+4*i, address, words)
    if adapter:
        adapter.inspect(tmp, laser, exe, images, nm, start, offset, text)
    print("shared image", sha256(raw).hexdigest())
    return exe, raw, images, proof


def source(images):
    from string import Template
    base, words = images["indexed"]
    other, second = images["unfolded"]
    assert len(words) == 13 and len(second) == 14
    short, shifted = words.copy(), second.copy()
    short[1] -= 1 << 31  # compare only the low 32 bits
    shifted[6] += 1 << 10  # move just this word load one cell
    late, zero, saved = words.copy(), words.copy(), second.copy()
    late[4] += 6  # HS -> HI
    zero[0] += 1 << 24  # CBZ -> CBNZ
    saved[5] += 10  # use x19 as the address register
    saved[6] += 10 << 5
    wrong, sentinel, exitcode, lr = [words.copy() for _ in range(4)]
    wrong[6] -= 6  # store x2 despite reading the correct address into w8
    sentinel[9] -= 32  # zero on rejection
    exitcode[7] += 32  # status 1 on success
    lr[8] -= 32  # return through x29
    return Template((HERE/"Readers.lean.in").read_text()).substitute(
        pbase=images['portable'][0], pwords=images['portable'][1],
        ibase=base, iwords=words, ubase=other, uwords=second, short=short, shifted=shifted,
        late=late, zero=zero, saved=saved, wrong=wrong, sentinel=sentinel,
        exitcode=exitcode, lr=lr)


def certify(tmp, images):
    sys.path.insert(0, str(COMMON))
    from cuts import audit, audit_probe

    def lean(*args):
        cmd = ["lean", "+leanprover/lean4:v4.36.0", "-j2", "-M1600", "-s", "32768",
               "-DwarningAsError=true", *args]
        proc = sp.run(cmd, env=dict(os.environ, LEAN_PATH=str(tmp)), cwd=tmp,
                      stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
        if proc.returncode or "sorryAx" in proc.stdout:
            raise ValueError(proc.stdout[:2200])
        return proc.stdout

    for folder, modules in ((COMMON, ["Return", "Route"]),
                            (HERE.parent/"cells", ["Octets", "Roll", "GrantBytes"]),
                            (HERE, ["IndexRead", "Pins", "AccessAt", "Across"])):
        for name in modules:
            assert not (tmp/(name+".olean")).exists()
            lean("-R", folder, "-o", tmp/(name+".olean"), folder/(name+".lean"))
    checks = tmp/"Readers.lean"
    audit_probe(lean, checks)
    text = source(images)
    checks.write_text(text)
    record = lean("-o", tmp/"Readers.olean", checks)
    audit(record, 19)
    assert text.count("#guard ") == 12
    for claim in ("IndexRead.edits", "Across.across", "Across.continuity", "IndexRead.heldPortable",
                  "IndexRead.heldDirect", "IndexRead.heldExpanded", "AccessAt.stale",
                  "OwnerGate.machine", "Owned.reader"):
        assert f"'{claim}'" in record
    print("Three K readers, 19 axiom audits, 12 interpreter guards, 9 invalid implementations ruled out")
    return lean


def run(tmp, laser, p, ultra, bundle, *, independent=None, adapter=None, worker=None):
    assert sha256(laser.read_bytes()).hexdigest() == LASER
    checker = Path(os.environ["LASER_LEAN_CHECK"])
    assert sha256(checker.read_bytes()).hexdigest() == CHECKER
    os.environ["LASER_CACHE_DIR"] = str(tmp/"cache")
    os.environ.pop("LEAN_PATH", None)
    revision = worker.ULTRA if worker else ULTRA
    with (tmp/"archive.tar").open("wb") as f:
        sp.run(["git", "archive", revision, "ultra", "examples/rattle", "examples/ibex3/bytecode",
                "examples/direct"], cwd=ultra, stdout=f, check=True)
    sp.run(["tar", "-xf", "archive.tar"], cwd=tmp, check=True)
    root = tmp/"ultra"
    src = root/"ibex/wire/observe"
    ou, client = tmp/"ou", tmp/"client"
    sp.run(["rustc", "--edition=2021", "-O", "-C", "overflow-checks", "main.rs", "-o", ou],
           cwd=root, check=True)
    sp.run([sys.executable, "-B", src/"build.py", client], cwd=root, check=True)
    sp.run([sys.executable, "-B", src/"reuse/compile.py", "--base", client], cwd=root, check=True)
    owned = src/"reuse/owned"
    out = tmp/"bin"
    out.mkdir()
    exe, image, readers, proof = link(out, laser, bundle, owned, ou, client/"delta", adapter, worker)
    lib = tmp/"lean"
    lib.mkdir()
    start = time.perf_counter()
    reference = proof.base(lib, ou, p)
    if worker:
        proof.check(lib, ou, exe, reference, 0)
    else:
        proof.check(lib, ou, exe)
    bound = time.perf_counter()
    lean = certify(lib, readers)
    print(f"Ultra {bound-start:.3f}s, K integration {time.perf_counter()-bound:.3f}s")
    if independent is not None:
        independent(lib, lean)
    assert exe.read_bytes() == image
    sp.run([exe, out], check=True)
    assert exe.read_bytes() == image


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        run(Path(directory).resolve(), **{k: v.resolve() for k, v in vars(args).items()})
