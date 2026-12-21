"""Check byte delivery between a linked O Ultra worker and P's serialized slot."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import struct
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
COMMON = HERE.parent.parent
ULTRA = "74a37aa2e2e45c3b6202ee972173b0d14b646577"
P = "7e8188a2d081b87250e0f4b27ff0a3074f252253"
LASER = "334569303ae682d242d7f0a6c4483445731ac8f0d8e24cc53a3129ef5d0f1e47"
CHECKER = "431d2ba27a0c69c9085947fa20b3d35c971327feeed2f5f3271779e2fc844159"


def query(laser, name, linked=None):
    args = ["--require-linked-entries", linked] if linked else []
    record = json.loads(sp.check_output([
        laser, "query", "entry", HERE/"stage.lsrk", HERE/(name+".lsrm"),
        "--symbol-prefix", name+"_", "--json", *args]))
    assert not record["selectable"] and not record["proved"] and len(record["words"]) == 19
    writes = ["x0", "x1", "x2", "x8"] + (["x9"] if name == "split" else []) + ["nzcv"]
    assert record["symbol"] == f"_{name}_stage"
    assert record["clobbers"] == record["written"] == writes
    assert not record["runtime_binding_verified"]
    return record


def link(laser, binary):
    assembly = binary.with_suffix(".s")
    with assembly.open("w") as f:
        print(".text", file=f)
        for name in ("wide", "split"):
            words = query(laser, name)["words"]
            print(f".p2align 4\n.globl _{name}_stage\n_{name}_stage:", file=f)
            for w in words:
                print(f".long {w}", file=f)
    abi = binary.parent/"abi"
    info = json.loads(sp.check_output([
        laser, "build", HERE/"stage.lsrk", "--release", "--lean", "--symbol-prefix", "portable_",
        "--emit-abi", abi, "--static-lib", abi/"stage.a", "--json"]))
    assert info["ok"] and info["lean_approved"] == info["lean_total"] == 2
    assert info["checks_emitted"] == 0 and info["verification_mode"] == "lean4"
    sp.run(["clang", "-std=c11", "-O3", "-Wall", "-Werror", "-Wextra", "-I", abi,
            HERE/"check.c", assembly, abi/"stage.a", "-o", binary], check=True)
    raw = binary.read_bytes()
    nm = sp.check_output(["nm", "-n", binary], text=True).splitlines()
    rows = []
    for name in ("wide", "split"):
        row = query(laser, name, binary)
        addr = int(row["linked"]["address"], 16)
        offset = row["linked"]["file_offset"]
        assert f"{addr:016x} T _{name}_stage" in nm
        assert raw[offset:offset+76] == struct.pack("<19I", *row["words"])
        print(name, hex(addr), row["linked"]["image_blake3"])
        rows.append(row)
    return raw, rows


def claim(row, name):
    pc = int(row["linked"]["address"], 16)
    work = """    let x := get8 v.mem (s.r 0+0)
    have raw : Staging.run image 5 (k+6) s v =
        jump image k ((((s.set 8 x).set 0 (s.r 0+8)).set 2 (s.r 2+8)).set 1 (s.r 1-2))
          (copy image.pair (s.r 0+0) (s.r 2+0) v) := by rfl
    rw [raw,zeroOff,zeroOff]
    refine ⟨x,s.r 9,fun _ => rfl,?_⟩
    have back : (s.set 8 x).set 9 (s.r 9) = s.set 8 x := by
      simp only [State.set]
      congr 1; funext i
      by_cases e : i = 9 <;> simp [e]
    rw [Staging.next,back]""" if name == "wide" else """    let field := fun p : Word => low ((get4 v.mem p.toNat).setWidth 64)
    let x := field (s.r 0+0)
    let y := field (s.r 0+0+4)
    let dst := s.r 2+0
    have raw : Staging.run image 5 (k+6) s v =
        jump image k (Staging.next s x y)
          ⟨put4 (put4 v.mem dst.toNat ((low x).setWidth 32)) (dst+4).toNat ((low y).setWidth 32),
            sent dst (seen (s.r 0+0) v.cells)⟩ := by rfl
    refine ⟨x,y,(fun e => by cases e),?_⟩
    have half (w : BitVec 32) : (low (low (w.setWidth 64))).setWidth 32 = w := by
      unfold low; bv_decide
    rw [raw]
    unfold copy copied
    rw [splitCopy]
    simp only [x,y,field,dst,half,zeroOff]
    rfl"""
    pair = "true" if name == "split" else "false"
    return f"""
namespace {name.capitalize()}Feed
def image : Image := ⟨{pc},{row['words']},{pair}⟩
theorem zeroOff (p : Word) : p+0 = p := BitVec.add_zero p
theorem body : Laws image := by
  constructor
  · intro s v k; rfl
  · intro s v k
{work}
  · intro s v k
    unfold endAt
    rw [← BitVec.add_zero (s.r 4)]
    rfl
  · intro s v k
    unfold endAt
    rw [← BitVec.add_zero (s.r 4)]
    rfl
#print axioms body
end {name.capitalize()}Feed
"""


def proofs(rows):
    result = """import OneRow
import Attempt
open Staging Route Octets
set_option maxRecDepth 16000
set_option maxHeartbeats 1800000
"""
    for name, row in zip(("wide", "split"), rows):
        result += claim(row, name)
    for left in ("WideFeed", "SplitFeed"):
        for right in ("WideFeed", "SplitFeed"):
            tag = left[0] + right[0]
            result += f"""
theorem pair{tag} : DeliveryLaw.EndToEnd Arm.image {left}.image {right}.image :=
  DeliveryLaw.combine Arm.Forward.originalReceipt {left}.body {right}.body
theorem row{tag} : OneRow.Example {left}.image {right}.image := OneRow.actual pair{tag}
#print axioms pair{tag}
#print axioms row{tag}
"""
    for name in ("Staging.full", "Staging.delivered", "Twin.checked", "Attempt.stopped",
                 "DeliveryLaw.combine", "OneRow.actual", "Attempt.outcome", "Attempt.refused",
                 "Attempt.sameProposal"):
        result += f"#print axioms {name}\n"
    result += (HERE/"Checks.lean.in").read_text()
    for row, offset in zip(rows, (1 << 10, 2 << 15)):
        words = row["words"].copy()
        words[6] += offset  # move the first store forward by eight bytes
        pc = int(row["linked"]["address"], 16)
        pair = "true" if offset == 2 << 15 else "false"
        result += f"#guard Cases.shifted ⟨{pc},{words},{pair}⟩\n"
    return result


def prove(tmp, rows, independent=None):
    sys.path.insert(0, str(COMMON))
    from cuts import audit, audit_probe

    def lean(*args):
        cmd = ["lean", "+leanprover/lean4:v4.36.0", "-j2", "-M1600", "-s", "32768",
               "-DwarningAsError=true", *args]
        proc = sp.run(cmd, env=dict(os.environ, LEAN_PATH=str(tmp)), cwd=tmp,
                      stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
        if proc.returncode:
            print(proc.stdout[-2400:])
            proc.check_returncode()
        return proc.stdout

    def build(name):
        out = tmp/(name+".olean")
        if name == "Std" or out.exists():
            return
        src = next(folder/(name+".lean") for folder in (HERE, COMMON)
                   if (folder/(name+".lean")).is_file())
        for line in src.read_text().splitlines():
            if line.startswith("import "):
                build(line.split()[1])
        lean("-R", src.parent, "-o", out, src)

    build("OneRow")
    checks = tmp/"Witness.lean"
    audit_probe(lean, checks)
    text = proofs(rows)
    checks.write_text(text)
    record = lean("-o", tmp/"Witness.olean", checks)
    audit(record, 23)
    for tag in ("WW", "WS", "SW", "SS"):
        assert f"'row{tag}'" in record and f"'pair{tag}'" in record
    assert text.count("#guard ") == 6
    print("4 link compositions, 4 closed instances, 23 axiom audits, 6 interpreter guards")
    if independent:
        independent(tmp, lean)


def worker(tmp, build, p, ultra):
    archive = tmp/"ultra.tar"
    with archive.open("wb") as f:
        sp.run(["git", "archive", ULTRA, "ultra", "examples/rattle", "examples/ibex3/bytecode",
                "examples/direct"], cwd=ultra, stdout=f, check=True)
    sp.run(["tar", "-xf", archive], cwd=tmp, check=True)
    root = tmp/"ultra"
    reuse = root/"ibex/wire/observe/reuse"
    sys.path.insert(0, str(reuse))
    import transport
    from transport import verify
    ou = tmp/"ou"
    exe = tmp/"bin/fused"
    sp.run(["rustc", "--edition=2021", "-O", "-C", "overflow-checks", "main.rs", "-o", ou],
           cwd=root, check=True)
    verify.build(ou, exe.parent, ["fused"])
    raw, found = verify.bind(exe)
    verify.prepare(ou, build, found, 3)
    for name, src, claims in transport.sources(found):
        if name == "Prelude":
            break
        transport.write(build, name, src, claims)
    model = sp.check_output(["git", "show", P+":p/checkpoint/buffers/Settlement.lean"], cwd=p)
    transport.write(build, "Settlement", model.decode())
    for name in ("Held", "Receipt", "LinkedReceipt"):
        transport.write(build, name, (reuse/"receipts"/(name+".lean")).read_text())
    return exe, raw


def differential(tmp, bundle, images):
    from exercise import APPS, records, pinned
    (exe, worker_bytes), (staging, k_bytes) = images
    table = tmp/"isa"
    table.write_bytes(struct.pack("<256I", *pinned(bundle)))
    for app in APPS:
        src = (bundle/(app+".in")).read_bytes()
        rust = (bundle/(app+".out")).read_bytes()
        assert exe.read_bytes() == worker_bytes
        live = sp.check_output([exe, table], input=src)
        calls, rows, pos = 0, 0, 0
        stream = bytearray()
        expected = bytearray()
        for _, _, _, _, n, m, block in records(src, rust):
            answer = block[8+84*n+8*m:]
            assert n > 0 and len(answer) == 64*n
            actual = live[pos:pos+64*n]
            assert actual == answer
            stream.extend(struct.pack("<I", n) + actual)
            expected.extend(answer*9)
            pos += len(answer)
            rows += n
            calls += 1
        assert calls == struct.unpack_from("<I", src)[0] and pos == len(live)
        assert staging.read_bytes() == k_bytes
        assert sp.check_output([staging], input=stream+bytes(4)) == expected
        print(app, calls, "functions", rows, "rows", pos, "live bytes x 9")
    assert exe.read_bytes() == worker_bytes and staging.read_bytes() == k_bytes


def main(tmp, laser, p, ultra, bundle, independent=None):
    assert sha256(laser.read_bytes()).hexdigest() == LASER
    assert sha256(Path(os.environ["LASER_LEAN_CHECK"]).read_bytes()).hexdigest() == CHECKER
    os.environ.pop("LEAN_PATH", None)
    os.environ["LASER_CACHE_DIR"] = str(tmp/"cache")
    start = time.perf_counter()
    build = tmp/"olean"
    build.mkdir()
    image = worker(tmp, build, p, ultra)
    ready = time.perf_counter()
    binary = tmp/"probe"
    raw, rows = link(laser, binary)
    prove(build, rows, independent)
    checked = time.perf_counter()
    differential(tmp, bundle, (image, (binary, raw)))
    print(f"worker and receipts {ready-start:.3f}s, K link and proofs {checked-ready:.3f}s")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        main(Path(directory).resolve(), **{k: v.resolve() for k, v in vars(args).items()})
