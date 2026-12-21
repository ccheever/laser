"""Replay the register-return reader on P's retained snapshot workloads."""
# @ref LLP 0049.017.014#register-returns
import argparse
import json
from pathlib import Path
import struct
import subprocess as sp
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"banks"))
import replay as banks


def entry(laser, image=None):
    linked = ["--require-linked-entries", image] if image else []
    row = json.loads(sp.check_output([laser, "query", "entry", HERE/"read_word.lsrk",
        HERE/"read_word.lsrm", "--symbol-prefix", "checked_", "--json", *linked]))
    assert row["private_registers"] == "x0,w1,x2,x3,x4,x5,w6,x7,w10,x11,w12,w13,w14 -> x0"
    assert row["symbol"] == "_checked_read_word" and row["alignment"] == 16
    assert row["clobbers"] == row["written"] == ["x0", "x8", "x9", "nzcv"]
    assert all(k in row["pending"] for k in ("caller_binding", "no_veneer"))
    assert all(row[k] is False for k in ("proved", "selectable", "runtime_binding_verified"))
    return row


def build(tmp, laser, flags=(), gap=0):
    abi = tmp/"portable"
    result = json.loads(sp.check_output([laser, "build", HERE/"read_word.lsrk", "--release",
        "--lean", "--emit-abi", abi, "--static-lib", abi/"read_word.a",
        "--symbol-prefix", "portable_", "--json"]))
    assert result["ok"] and result["verification_mode"] == "lean4"
    assert result["lean_approved"] + result["checks_emitted"] == result["lean_total"] == 7
    print("portable reader", result["lean_approved"], "approved,", result["checks_emitted"], "residual")
    row = entry(laser)
    with (tmp/"call.s").open("w") as out:
        out.write((HERE/"bridge.s").read_text())
        if gap:
            print(f".space {gap}", file=out)
        print(".p2align 4\n.globl _checked_read_word\n_checked_read_word:", file=out)
        for word in row["words"]:
            print(f".long {word}", file=out)
    sp.run(["rustc", "+1.99.1", "--edition=2021", "-O", "-Dwarnings", "--crate-type=lib",
            "--emit=obj", "-Cpanic=abort", HERE/"matched.rs", "-o", "reader.o"], check=True, cwd=tmp)
    banks.build(tmp, laser, ["-DFUSED_READER", "-I", abi, "call.s", "reader.o",
                             abi/"read_word.a", *flags])


def inspect(tmp, laser):
    raw = banks.inspect(tmp, laser)
    exe = tmp/"trial"
    row = entry(laser, exe)
    at, pc = row["linked"]["file_offset"], int(row["linked"]["address"], 16)
    base, size, offset = banks.section(sp.check_output(["otool", "-l", exe], text=True), "__text")
    text = struct.unpack_from(f"<{size//4}I", raw, offset)
    symbols = sp.check_output(["nm", "-n", exe], text=True).splitlines()
    assert f"{pc:016x} T _checked_read_word" in symbols
    start, = [int(line.split()[0], 16) for line in symbols if line.endswith(" T _copy_word_locked")]
    assert base <= start and start % 16 == 0 and start + 25*4 <= pc
    call = list(struct.unpack_from("<25I", raw, offset+start-base))
    actual = list(struct.unpack_from("<34I", raw, at))
    assert actual == row["words"]
    banks.installed.retained.validate(base, offset, text, at, pc, actual)
    banks.installed.retained.controls(base, offset, text, at, pc, actual)
    assert 0 < pc-start-17*4 < 1 << 27
    assert call[17] == 0x94000000 + (pc-start)//4 - 17
    print("locked bridge", hex(start), "direct call", hex(pc), "delta", pc-start-17*4, len(actual), "reader words")
    (tmp/"FusedSites.lean").write_text(f"""import BankCall
namespace Fused
open O2.ISA
def bridgePC : U := {start:#x}
def bridge : List I := {call}.map iv
def readerPC : U := {pc:#x}
def reader : List I := {actual}.map iv
end Fused
""")
    return raw


CLAIMS = ("exactIndex fused call completes selected projectTable projectViews readLocked "
          "acquiredCopy rejectWrongPin rejectAlias refuseOverlap Witness.realCall Witness.realRefusal").split()
CHAIN = ["FusedSites", "Cursor", "AccessWord", "CallSite", "Delivery", "Owner", "Witness"]


def check(lean, root, binary, *, mutate):
    start = banks.perf_counter()
    lib = root/"lib"
    sites = (binary/"FusedSites.lean").read_text()

    def compile_to(folder, listing, stop):
        record = ""
        for module in CHAIN:
            path = folder/(module+".lean")
            path.write_text(listing if module == "FusedSites" else (HERE/path.name).read_text())
            obj = path.with_suffix(".olean")
            assert not obj.exists()
            record += lean("-o", obj, path)
            if module == stop:
                return record
        raise AssertionError(stop)

    # Build each altered prefix in full, before any real reader proof
    # exists. Only the base ISA and the earlier bank proofs are shared.
    controls = [
        ("reader", 32, 1 << 21, "Cursor", "refusal sentinel"),
        ("reader", 18, 1 << 10, "AccessWord", "pin decrement"),
        ("reader", 27, 1 << 10, "AccessWord", "address addend"),
        ("reader", 29, 1, "AccessWord", "unsigned slab bound"),
        ("reader", 30, 1 << 5, "AccessWord", "payload base"),
        ("bridge", 1, 1 << 16, "CallSite", "saved return address"),
        ("bridge", 2, 1 << 31, "CallSite", "position width"),
        ("bridge", 5, 1 << 10, "CallSite", "incarnation offset"),
        ("bridge", 11, 1 << 16, "CallSite", "capacity shift"),
        ("bridge", 12, 1 << 10, "CallSite", "width offset"),
        ("bridge", 13, 1 << 16, "CallSite", "stride shift"),
        ("bridge", 17, 1, "CallSite", "call target"),
        ("bridge", 19, 1 << 19, "Delivery", "sentinel test"),
        ("bridge", 20, 1 << 5, "Delivery", "destination"),
        ("bridge", 23, 1 << 5, "Delivery", "failure status"),
    ]
    for name, pc, mask, stop, why in controls if mutate else []:
        words = sites.split(f"def {name} : List I := ", 1)[1].split(".map", 1)[0]
        before = json.loads(words)[pc]
        assert sites.count(str(before)) == 1
        wrong = sites.replace(str(before), str(before ^ mask))
        try:
            compile_to(lib, wrong, stop)
        except RuntimeError as error:
            assert stop+".lean:" in str(error) and f"decode {name}[{pc}]" in str(error), str(error)
            print("refused changed", why)
        else:
            raise AssertionError(why)
        for module in CHAIN:
            (lib/(module+".olean")).unlink(missing_ok=True)
    if mutate:
        print(f"Linked word refusal controls {banks.perf_counter()-start:.3f}s")
    start = banks.perf_counter()
    record = compile_to(lib, sites, "Witness")
    banks.audit(record, len(CLAIMS))
    assert all(f"'Fused.{claim}'" in record for claim in CLAIMS)
    print(record.strip())
    print(f"Through final store {banks.perf_counter()-start:.3f}s")
    for module in CHAIN:
        (lib/(module+".olean")).unlink()


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("laser", "p", "bundle", "o2", "model"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        banks.pinned.checkout(args.p.resolve(), root/"pinned")
        banks.pinned.generate(root/"pinned", root)
        binary = root/"bin"
        binary.mkdir()
        build(binary, args.laser.resolve())
        raw = inspect(binary, args.laser.resolve())
        lean = banks.verify(root, args.o2.resolve(), args.model.resolve())
        check(lean, root, binary, mutate=True)
        banks.execute(binary, raw, args.bundle.resolve())
        # Move the reader only. No instruction or proof edit is allowed.
        moved = root/"moved"
        moved.mkdir()
        build(moved, args.laser.resolve(), gap=64)
        second = inspect(moved, args.laser.resolve())
        assert (binary/"BankSites.lean").read_bytes() == (moved/"BankSites.lean").read_bytes()
        def address(folder, symbol):
            text = (folder/"FusedSites.lean").read_text()
            return int(text.split(f"def {symbol}PC : U := ", 1)[1].splitlines()[0], 16)
        assert address(moved, "bridge") == address(binary, "bridge")
        assert address(moved, "reader") == address(binary, "reader")+64
        check(lean, root, moved, mutate=False)
        banks.execute(moved, second, args.bundle.resolve())
