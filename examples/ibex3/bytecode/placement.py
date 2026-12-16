"""Opt-in Ibex PC-column trial. All alternate sources live in the temporary build."""
import hashlib
import json
import re
import subprocess
import time

VARIANTS = ("helper", "called", "placed", "replay")
WORD = "d3400d2a"  # llvm-mc: ubfx x10, x9, #0, #4


def build(source, work, laser):
    # @ref LLP 0046.016#revision — all variants use the same widened helper.
    # This separate experimental copy cannot claim no_alloc in assembly modes.
    original = source.read_text()
    direct = "let n=TABLE.read_u16_le(as_u32(wire)<<1)&15"
    cert = "  certify no_alloc\n"
    if original.count(direct) != 2 or original.count(cert) != 4:
        raise ValueError("decoder changed, recheck placement trial")
    text = original.replace(cert, "").replace(
        direct, "let descriptor=TABLE.read_u16_le(as_u32(wire)<<1)\n"
                "    let n=as_u32(get_width(desc:as_u64(descriptor)))")
    for name in VARIANTS:
        d = work / name
        d.mkdir()
        inline = " inline" if name in ("placed", "replay") else ""
        override = (f'  unsafe asm arm64 block{inline} inputs x9 output x10 '
                    f'"ubfx x10, x9, #0, #4" words 0x{WORD}\n')
        flag = "--check-asm" if name == "replay" else "--asm"
        if name == "helper":
            override = ""
            flag = "--force-all-checks"
        body = text + "\nfn get_width(desc:u64) -> u64:\n" + override
        path = d / "decode.lsrk"
        path.write_text(body + "  facets no_gc\n  return desc&15\n")
        archive = work / f"lib{name}.a"
        start = time.perf_counter_ns()
        report = json.loads(subprocess.check_output([
            laser, "build", path, "--release", flag, "--emit-abi", d,
            "--symbol-prefix", name + "_", "--static-lib", archive, "--json"]))
        if report["checks_elided"] != 0:
            raise ValueError("expected all runtime checks")
        if override:
            mode = "differential" if name == "replay" else "trusted"
            if report["assembly"] != {"target": "arm64", "mode": mode, "functions": ["get_width"]}:
                raise ValueError("unexpected machine selection")
        print("build", name, (time.perf_counter_ns()-start)//1000, "us",
              archive.stat().st_size, "archive bytes", flush=True)


def check_walk(name, rows, position):
    # Witness just the known lowering. Account for every instruction on the
    # continuing path and require its back edge to target the PC copy.
    replay = name.startswith("_replay_")
    fill = name.endswith("_decode_pcs")
    wire, table = (13, 14) if fill else (14, 13)
    width = "w15" if replay else "w10"
    loop = ["mov w9, w8", "cmp x11, x9", "b.ls exit",
            f"ldrb w{wire}, [x0, x9]", f"ldrh w9, [x{table}, x{wire}, lsl #1]"]
    if replay:
        loop.append("and x15, x9, #0xf")
    start = position - len(loop)
    loop.append("ubfx x10, x9, #0, #4")
    if replay:
        loop += ["cmp x10, x15", "b.ne exit", "cbz x15, exit"]
    else:
        loop.append("cbz w10, exit")
    loop += ["sub w9, w1, w8", f"cmp w9, {width}", "b.lo exit"]
    if fill:
        loop += ["cmp w3, w12", "b.eq exit", "cmp w12, w3", "b.hs exit",
                 "str w8, [x2, x12, lsl #2]"]
    loop += [f"cmn w8, {width}", "b.hs exit", f"add w8, w8, {width}",
             "add x12, x12, #0x1" if fill else "add w12, w12, #0x1",
             "cmp w12, w1", "b.hs exit", "cmp w8, w1", "b.ne start"]
    end = start + len(loop)
    if start < 0 or end >= len(rows):
        raise ValueError(f"missing loop in {name}")
    addresses = [int(row[0][:-1], 16) for row in rows]
    if any(right != left+4 for left, right in zip(addresses, addresses[1:])):
        raise ValueError(f"non-contiguous instructions in {name}")
    for row, expected in zip(rows[start:end], loop):
        operands = row[2:]
        if expected.endswith((" exit", " start")):
            target = int(operands[-2], 16)
            if target == addresses[start]:
                label = "start"
            elif target in addresses[end:]:
                label = "exit"
            else:
                raise ValueError(f"unexpected loop branch in {name}: {row}")
            operands = [*operands[:-2], label]
        if " ".join(operands) != expected:
            raise ValueError(f"expected {expected} in {name}: {row}")

def inspect(exe):
    names = ["_" + prefix + "_" + fn for prefix in ("laser", *VARIANTS)
             for fn in ("count_insts", "decode_pcs")]
    names.append("_called_get_width")
    text = subprocess.check_output(["llvm-objdump", "--disassemble-zeroes",
                                    "--disassemble-symbols=" + ",".join(names), exe], text=True)
    entries = re.findall(r"^[0-9a-f]+ <(_\w+)>:\n((?:[0-9a-f]+:.*\n)+)", text, re.M)
    if len(entries) != len(names) or set(dict(entries)) != set(names):
        raise ValueError("missing or ambiguous linked symbols")
    for name, listing in entries:
        lines = listing.splitlines()
        rows = [line.split() for line in lines]
        words = [r[1] for r in rows]
        calls = [line for line in lines if re.search(r"\b(?:bl|blr|br)\b", line)
                 or (re.search(r"\sb\s+", line) and f"<{name}" not in line)]
        caller = name.startswith("_called_") and name != "_called_get_width"
        if len(calls) != int(caller) or any("<_called_get_width>" not in s for s in calls):
            raise ValueError(f"unexpected transfer in {name}: {calls}")
        expected = name.startswith(("_placed_", "_replay_")) or name == "_called_get_width"
        if expected and words.count(WORD) != 1:
            raise ValueError(f"expected one pinned operation in {name}")
        if name.startswith(("_placed_", "_replay_")):
            check_walk(name, rows, words.index(WORD))
        stack = sum(bool(re.search(r"\b(?:sp|fp|x29)\b", s)) for s in lines)
        print("site", name, len(words)*4, "bytes", len(calls), "calls", stack,
              "stack references", words.count(WORD), "matches", flush=True)
    print("linked placement", hashlib.sha256(exe.read_bytes()).hexdigest(), flush=True)
