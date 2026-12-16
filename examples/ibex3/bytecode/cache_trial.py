"""Ibex3 property cache use, macOS arm64. All alternate sources are temporary."""
import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import results
from compare import HERE, bridge, fixtures, manifest

sys.path.insert(0, str(results.DIRECT))
import prove

VARIANTS = ("graph", "direct", "lean", "named", "called", "placed", "replay", "wrong")


def build(work, name):
    # @ref LLP 0046.021#revision — hold the K helper and checks fixed.
    d = work / name
    d.mkdir()
    source = HERE / "cache_use.lsrk"
    archive = work / f"lib{name}.a"
    flags = ["--lean"]
    if name in ("lean", "direct"):
        consumer = "record CacheUse:" + source.read_text().split("record CacheUse:", 1)[1]
        source = d / "decode.lsrk"
        if name == "direct":
            # Same descriptor, no materialized Instruction, same error precedence.
            consumer = consumer[:consumer.index("    let r=decode_inst")] + """    let wire=code[pc]
    let desc=TABLE.read_u16_le(as_u32(wire)<<1)
    let width=desc&15
    if width==0: return CacheUse(pc:,status:UNKNOWN,wire:,distinct:false)
    if width>code.len-pc: return CacheUse(pc:,status:TRUNCATED,wire:,distinct:false)
    pc+=width
    let op=as_u8(desc>>8)
""" + consumer[consumer.index("    if distinct and"):].replace("r.op in", "op in")
        else:
            flags.extend(["--inline-record", "decode_inst"])
        flags.extend(["--symbol-prefix", name + "_"])
        source.write_text((HERE / "decode.lsrk").read_text() + "\n" + consumer)
    elif name != "graph":
        mode = {"named": "portable", "wrong": "replay"}.get(name, name)
        source, flag, _ = results.prepare(HERE / "decode.lsrk", d, mode)
        text = source.read_text()
        if name == "wrong":
            # Shape is dead for the consumer, but the disagreement must trap.
            text = text.replace("x11, x9, #4, #4", "x11, x9, #4, #3")
            text = text.replace("0xd3441d2b", "0xd344192b")
        consumer = (HERE / "cache_use.lsrk").read_text()
        header = 'from "decode.lsrk" import Instruction, decode_inst\n'
        cert = "  certify no_alloc\n"
        if consumer.count(header) != 1 or consumer.count(cert) != 1:
            raise ValueError("review merged consumer")
        source.write_text(text + "\n" + consumer.replace(header, "").replace(cert, ""))
        flags = [flag, "--symbol-prefix", name + "_"]
        if name != "called":
            flags.extend(["--inline-record", "decode_inst"])
    start = time.perf_counter_ns()
    report = json.loads(subprocess.check_output([
        prove.LASER, "build", source, "--release", *flags, "--emit-abi", d,
        "--static-lib", archive, "--json"]))
    print("build", name, (time.perf_counter_ns()-start)//1000, "us",
          archive.stat().st_size, "bytes", {k: v for k, v in report.items() if k in (
              "checks_elided", "checks_emitted", "lean_ir", "assembly", "cache_hit", "cache_hits",
              "verification_mode", "lean_approved", "lean_total")}, flush=True)
    if name == "direct":
        if (report["lean_approved"], report["lean_total"],
                report["checks_elided"], report["checks_emitted"]) != (38, 76, 15, 38):
            raise ValueError("review direct walk")
        return
    if name == "lean":
        if (report["trusted_inline_record_hints"] != ["decode_inst"] or
                report["lean_ir"] != {"approved": 39, "total": 75} or
                (report["checks_elided"], report["checks_emitted"]) != (15, 36)):
            raise ValueError("review certified selection")
        return
    if name == "graph":
        if (report["modules"], report["lean_approved"], report["lean_total"],
                report["checks_elided"], report["checks_emitted"]) != (2, 38, 74, 15, 36):
            raise ValueError("review module build")
        return
    if report["checks_elided"] or report["checks_emitted"] != 51 or (
            name != "named" and report["lean_ir"] is not None):
        raise ValueError("expected all 51 checks")
    if name != "called" and report["trusted_inline_record_hints"] != ["decode_inst"]:
        raise ValueError("missing inlining request")
    if name != "named":
        selection = "trusted" if flag == "--asm" else "differential"
        if report["assembly"] != {"target": "arm64", "mode": selection, "functions": ["parts"]}:
            raise ValueError("unexpected assembly selection")


def inspect(work, exe, imports):
    data = exe.read_bytes()
    print("linked cache", prove.digest(data), flush=True)
    stubs = subprocess.check_output(["llvm-objdump", "--macho", "--indirect-symbols", "-"],
                                    input=data).decode()
    external = {int(address, 16): fn for address, fn in
                re.findall(r"^(0x[0-9a-f]+)\s+\d+\s+(\S+)$", stubs, re.M)}
    if imports:
        imports.inspect(data, external)
    for name in VARIANTS:
        prefix = "laser" if name == "graph" else name
        packets = []
        if name not in ("graph", "named", "lean", "direct"):
            packets = [prove.query(work / name / "decode.lsrk", "parts")]
            witness = [0x0996] if name == "wrong" else None
            evidence = prove.proof(packets, witness)
            print("model", name, evidence["evidence"], evidence["results"][0]["words"])
        entries = ("cache_use",) if name == "direct" else ("decode_inst", "decode_all", "cache_use")
        for entry in entries:
            symbol = f"_{prefix}_{entry}"
            listing = subprocess.check_output(
                ["llvm-objdump", "--disassemble-symbols=" + symbol, "-"], input=data).decode()
            body = listing.split(f"<{symbol}>:\n", 1)[1].split("\n\n")[0]
            calls = re.findall(r"\b(?:bl|blr|br)\s+[^\n]*", body)
            tails = [s for s in body.splitlines() if re.search(r"\sb\s+", s) and f"<{symbol}" not in s]
            print(symbol, 4*len(body.splitlines()), "bytes",
                  len(re.findall(r"\[sp\b", body)), "SP references", calls, tails, flush=True)
            if packets and (entry == "decode_inst" or name != "called"):
                prove.observe(data, packets, symbol)
            expected = int(name in ("graph", "called") and entry != "decode_inst")
            if sum(f"<_{prefix}_decode_inst>" in c for c in calls) != expected:
                raise ValueError("unexpected decoder call count")
            for call in calls:
                if expected and f"<_{prefix}_decode_inst>" in call:
                    continue
                match = re.match(r"bl\s+(0x[0-9a-f]+)\b", call)
                if not match or external.get(int(match[1], 16)) != "___stack_chk_fail":
                    raise ValueError(f"unexpected call in {symbol}: {call}")
            if tails:
                raise ValueError("unexplained transfers in selected caller")


def spellings(work):
    text = (HERE / "cache_use.lsrk").read_text()
    field = re.search(r"r\.op in \(([^)]+)\)", text)
    bound = text.replace("    if distinct and r.op", "    let op=r.op\n    if distinct and op")
    manual = text.replace(field[0], "(" + " or ".join(f"r.op=={x}" for x in field[1].split(",")) + ")")
    first = None
    for name, body in (("field", text), ("explicit", manual), ("binding", bound)):
        d = work / name
        d.mkdir()
        shutil.copy(HERE / "decode.lsrk", d)
        src = d / "cache_use.lsrk"
        src.write_text(body)
        lib = d / "libtest.a"
        report = json.loads(subprocess.check_output([
            prove.LASER, "build", src, "--release", "--lean", "--emit-abi", d,
            "--static-lib", lib, "--json"]))
        listing = subprocess.check_output(["llvm-objdump", "-dr", "--disassemble-symbols=_laser_cache_use", lib], text=True, stderr=subprocess.PIPE)
        code = listing.split("<_laser_cache_use>:\n")[1].split("\n\n")[0]
        stats = tuple(report[k] for k in ("lean_approved", "lean_total", "checks_elided", "checks_emitted"))
        print("spelling", name, stats, prove.digest(code.encode()), flush=True)
        if first is None:
            first = (stats, code)
        elif (stats, code) != first:
            raise ValueError("reassess field comparison")


def run(engine, work, check, imports=None, reverse=False):
    apps = fixtures(engine, engine / "target/release/ibex3c", work)
    spellings(work)
    manifest(work, engine / "crates/ibex-bc", True)
    (work / "bridge.rs").write_text(bridge((engine / "crates/ibex-bc/src/decode.rs").read_text()))
    for name in VARIANTS:
        build(work, name)
    variants = VARIANTS
    if imports:
        imports.build(work, HERE, prove.LASER)
        variants += imports.VARIANTS
    if reverse:
        variants = variants[::-1]
    links = "\n".join(f'    println!("cargo:rustc-link-lib=static={n}");' for n in variants)
    (work / "build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
""" + links + "\n}\n")
    for file in ("pairs.rs", "flat.rs", "cache_use.lsrk"):
        shutil.copy(HERE / file, work)
    shutil.copy(HERE / "cache_trial.rs", work / "main.rs")
    cmd = ["cargo", "+1.99.1", "build", "--release", "--offline", "--quiet"]
    if imports:
        cmd.extend(["--features", imports.__name__])
    exe = work / "target/release/compare"
    subprocess.run(cmd, cwd=work, check=True)
    subprocess.run([exe, "check", *apps], check=True)
    inspect(work, exe, imports)
    if not check:
        for i in range(9):
            subprocess.run([exe, str(i), *apps], check=True)
        subprocess.run([*cmd, "--features", "memory"], cwd=work, check=True)
        print("linked cache", prove.digest(exe.read_bytes()), flush=True)
        subprocess.run([exe, "check", *apps], check=True)
        subprocess.run([exe, "memory", *apps], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("ibex", type=Path)
    parser.add_argument("--check", action="store_true")
    trial = parser.add_mutually_exclusive_group()
    trial.add_argument("--imports", action="store_true")
    trial.add_argument("--selection", action="store_true")
    trial.add_argument("--choices", action="store_true")
    parser.add_argument("--reverse", action="store_true")
    args = parser.parse_args()
    imports = None
    if args.imports:
        import imports
    elif args.selection:
        import selection as imports
    elif args.choices:
        import choices as imports
    with tempfile.TemporaryDirectory() as tmp:
        run(args.ibex.resolve(), Path(tmp), args.check, imports, args.reverse)
