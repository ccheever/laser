"""Integrate two linked K procedures with P's retained reader."""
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
from time import perf_counter

import pinned

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE.parent.parent)]
from installed import replay as installed
from cuts import section, audit

O2 = "843bf3dd810aed08aeb20d702e8b212df2c84591"
CASES = {
    "mini-react-runtime": "989b16e0e01200379756567bc0018172d5b2a28241dc98a1150ca10d84c2b3b8",
    "sloppy-react-dashboard": "d8ce937b41550c714fe6599b5c2c68944eebf27844b7a8a7dfa128f09de83499",
}


def payloads(path, digest):
    data = path.read_bytes()
    assert sha256(data).hexdigest() == digest
    pos = 0
    while pos < len(data):
        n, edges = struct.unpack_from("<II", data, pos)
        pos += 8 + n*148 + edges*8
        assert n > 0 and pos <= len(data)
        yield struct.pack("<I", 64*n) + data[pos-64*n:pos]
    assert pos == len(data)


def entry(laser, name, image=None):
    root = HERE if name == "locate" else HERE.parent/"retained"
    asm = root/("locate.lsrm" if name == "locate" else "indexed.lsrm")
    linked = ["--require-linked-entries", image] if image else []
    row = json.loads(sp.check_output([laser, "query", "entry", root/(name+".lsrk"),
                                     asm, "--symbol-prefix", "checked_", "--json", *linked]))
    assert row["symbol"] == "_checked_"+name
    assert row["alignment"] == 16
    assert all(row[k] is False for k in ("proved", "selectable", "runtime_binding_verified"))
    return row


def build(tmp, laser, extra=()):
    abi = tmp/"spec"
    result = json.loads(sp.check_output([laser, "build", HERE/"locate.lsrk", "--release",
        "--lean", "--emit-abi", abi, "--static-lib", abi/"locate.a",
        "--symbol-prefix", "portable_", "--json"]))
    assert result["ok"] and result["verification_mode"] == "lean4" and not result["checks_emitted"]
    assert result["lean_approved"] == result["lean_total"] == 2
    with (tmp/"machine.s").open("w") as asm:
        print(".text", file=asm)
        for name in ("locate", "peek"):
            row = entry(laser, name)
            symbol = row["symbol"]
            print(f".p2align 4\n.globl {symbol}\n{symbol}:", file=asm)
            for word in row["words"]:
                print(f".long {word}", file=asm)
    sp.run(["rustc", "+1.99.1", "--edition=2021", "-O", "-Dwarnings", "--crate-type=lib",
            "--emit=obj", "-Cpanic=abort", HERE/"matched.rs", "-o", "matched.o"], check=True, cwd=tmp)
    sp.run(["clang", "-O3", "-std=c11", "-pthread", "-I", tmp.parent/"pinned/p/retain",
            "-I", tmp.parent, "-I", abi, HERE/"host.c", tmp.parent/"snapshots.c",
            "machine.s", "matched.o", *extra, abi/"locate.a", "-o", "trial"], check=True, cwd=tmp)


def inspect(tmp, laser):
    exe = tmp/"trial"
    raw = exe.read_bytes()
    assert struct.unpack_from("<II", raw) == (0xfeedfacf, 0x0100000c)
    assert struct.unpack_from("<I", raw, 12)[0] == 2
    base, size, offset = section(sp.check_output(["otool", "-l", exe], text=True), "__text")
    assert size % 4 == 0 and offset + size <= len(raw)
    text = struct.unpack_from(f"<{size//4}I", raw, offset)
    symbols = sp.check_output(["nm", "-n", exe], text=True).splitlines()
    lines = ["import RowStep", "namespace BankSites", "open O2.ISA"]
    for name in ("locate", "peek"):
        row = entry(laser, name, exe)
        at, pc = row["linked"]["file_offset"], int(row["linked"]["address"], 16)
        assert pc % 16 == 0 and f"{pc:016x} T _checked_{name}" in symbols
        words = row["words"]
        installed.retained.validate(base, offset, text, at, pc, words)
        installed.retained.controls(base, offset, text, at, pc, words)
        actual = list(struct.unpack_from(f"<{len(words)}I", raw, at))
        assert actual == words
        lines.extend([f"def {name}PC : U := {pc:#x}", f"def {name} : List I := {actual}.map iv"])
        print(name, hex(pc), len(words), "words")
    (tmp/"BankSites.lean").write_text("\n".join(lines)+"\nend BankSites\n")
    print("checked image", sha256(raw).hexdigest())
    return raw


def execute(tmp, raw, bundle):
    exe = tmp/"trial"
    for name, digest in CASES.items():
        values = list(payloads(bundle/(name+".out"), digest))
        assert exe.read_bytes() == raw
        report = sp.check_output([exe], input=b"".join(values)).decode().strip()
        assert report.splitlines()[-1].startswith(f"{len(values)} functions ")
        assert "bare cancellation required release after join" in report
        print(name, report)
    assert exe.read_bytes() == raw


def verify(root, o2, model):
    lib = root/"lib"
    lib.mkdir()
    env = dict(os.environ, LEAN_PATH=str(lib), ELAN_TOOLCHAIN="leanprover/lean4:v4.36.0")

    def lean(*args):
        run = sp.run(["lean", "-j2", "-M1800", "-s", "32788", "-DwarningAsError=true", *args],
                     cwd=lib, env=env, stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
        if run.returncode:
            raise RuntimeError(run.stdout[:3000])
        return run.stdout

    installed.dependencies(lib, lean, o2, model, revision=O2)
    for name, src in (("Source", "Core"), ("Induction", "isa/Induction")):
        path = lib/"O2"/(name+".lean")
        path.write_bytes(installed.committed(o2, O2, f"o2/lean/{src}.lean"))
        lean("-o", path.with_suffix(".olean"), path)
    start = perf_counter()
    record = ""
    for src, names in [
        (root/"pinned/p/retain", ["Retention"]),
        (installed.HERE, ["GateISA", "ReplyISA", "PathsISA"]),
        (HERE, ["FindRow", "RowStep"]),
        (root/"bin", ["BankSites"]),
        (HERE, ["BankCall"]),
    ]:
        for name in names:
            obj = lib/(name+".olean")
            assert not obj.exists()
            record += lean("-R", src, "-o", obj, src/(name+".lean"))
    claims = ("FindRow.first FindRow.entry FindRow.scans BankSites.located BankSites.indexed "
              "BankSites.uniquePin BankSites.refuseOverlap BankSites.present BankSites.absent BankSites.project BankSites.prepare BankSites.readPin "
              "BankSites.refuse BankSites.acquiredPin BankSites.releasedRow").split()
    audit(record, len(claims))
    assert all(f"'{claim}'" in record for claim in claims)
    print(record.strip())
    print(f"Reader and acquisition proofs {perf_counter()-start:.3f}s")
    # Change only *data* in a second Lean file. Never run altered instructions.
    sites = (root/"bin/BankSites.lean").read_text()
    probe = lib/"Changed.lean"
    for old, mask, site in [(0xf8685809, 32, "locate[6]"), (0xb8645808, 32, "peek[5]"),
                            (0x54ffff63, 1, "locate[11]")]:
        assert sites.count(str(old)) == 1
        wrong = sites.replace(str(old), str(old ^ mask))
        tests = (HERE/"BankCall.lean").read_text().split("variable {n :", 1)[0]
        prefix = tests.replace("import BankSites\nimport Retention", "import Retention\n"+wrong)
        probe.write_text(prefix+"\nend BankSites\n")
        try:
            lean(probe)
        except RuntimeError as error:
            assert "error" in str(error) and "decode "+site in str(error), str(error)
            print("refused changed operand or condition", site)
        else:
            raise AssertionError("changed input register accepted")
    return lean


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("laser", "p", "bundle", "o2", "model"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        pinned.checkout(args.p.resolve(), root/"pinned")
        pinned.generate(root/"pinned", root)
        binary = root/"bin"
        binary.mkdir()
        build(binary, args.laser.resolve())
        raw = inspect(binary, args.laser.resolve())
        verify(root, args.o2.resolve(), args.model.resolve())
        execute(binary, raw, args.bundle.resolve())
