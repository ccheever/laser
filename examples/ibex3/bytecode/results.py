"""Select only the descriptor fields in a temporary copy of the full decoder."""
import subprocess
import sys
from pathlib import Path

DIRECT = Path(__file__).resolve().parents[2] / "direct"


def prepare(source, work, mode, keep_certificates=False):
    # @ref LLP 0046.020#revision — same table, callers, layout and checks.
    text = source.read_text()
    cert = "  certify no_alloc\n"
    if text.count(cert) != 4:
        raise ValueError("decoder changed")
    if not keep_certificates:
        text = text.replace(cert, "")
    early = not mode.startswith("late")
    sample = (DIRECT / "results.lsrk").read_text()
    sample = sample[sample.index("record Parts:"):sample.index("@export_abi")]
    parts, fields = sample.split("record Fields:")
    helper = parts if early else "record Fields:" + fields
    fn = "parts" if early else "fields"
    if mode.endswith("portable"):
        helper = "".join(s for s in helper.splitlines(keepends=True) if "unsafe asm" not in s)
    edits = [("let shape=(desc>>4)&15", "let shape=as_u32(p.shape)"),
             ("r.op=as_u8(desc>>8)", "r.op=as_u8(as_u32(p.opcode))")]
    if early:
        edits.append(("let n=desc&15", "let p=parts(desc:as_u64(desc))\n  let n=as_u32(p.width)"))
    else:
        edits.append(("r.status=0", "let p=fields(desc:as_u64(desc))\n  r.status=0"))
    for old, new in edits:
        if text.count(old) != 1:
            raise ValueError(f"recheck the decoder at {old}")
        text = text.replace(old, new)
    src = work / "decode.lsrk"
    src.write_text(text + "\n" + helper)
    # The descriptor comes from read_u16_le, so its upper bits
    # are zero even before the u64 widening. No opcode range changes.
    flag = "--force-all-checks" if mode.endswith("portable") else (
        "--check-asm" if mode.endswith("replay") else "--asm")
    return src, flag, fn


def inspect(source, flag, fn, report, exe):
    if report["checks_elided"] or report["checks_emitted"] != 45:
        raise ValueError("recheck decoder runtime checks")
    if flag != "--force-all-checks":
        mode = "trusted" if flag == "--asm" else "differential"
        if report["assembly"] != {"target": "arm64", "functions": [fn], "mode": mode}:
            raise ValueError("unexpected assembly selection")
        subprocess.run([sys.executable, "-B", DIRECT / "prove.py", source, fn,
                        "--exe", exe, "--symbol", "_laser_decode_inst"], check=True)
    listing = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=_laser_decode_inst", exe],
                                      text=True).split("<_laser_decode_inst>:\n", 1)[1]
    rows = [line.split() for line in listing.splitlines() if line.strip()]
    print("entry bytes", 4 * len(rows), "stack references",
          sum("sp" in " ".join(row[3:]) for row in rows), "calls",
          sum(row[2] in ("bl", "blr") for row in rows), flush=True)
