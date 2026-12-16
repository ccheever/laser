"""Factor exact instructions and check policy in the same Ibex3 walk."""
import json
import re
import shutil
import subprocess
import time

import prove
import results

VARIANTS = ("same", "allsame", "selected", "allwords", "modular")
WORDS = ["0xd3400d2a", "0xd3441d2b", "0xd3483d29"]


def merged(here, work, native):
    # @ref LLP 0046.023#revision — change only the instruction directive.
    work.mkdir()
    path, _, _ = results.prepare(here / "decode.lsrk", work, "placed", keep_certificates=True)
    consumer = (here / "cache_use.lsrk").read_text()
    _, sep, body = consumer.partition('from "decode.lsrk" import Instruction, decode_inst\n')
    text = path.read_text() + "\n" + body
    if not sep or text.count("  certify no_alloc\n") != 5 or text.count("unsafe asm") != 1:
        raise ValueError("review source and certificates")
    if not native:
        text = "".join(line for line in text.splitlines(keepends=True) if "unsafe asm" not in line)
    path.write_text(text)
    return path


def build(work, here, laser):
    shutil.copy(here / "selection.rs", work)
    native = merged(here, work / "instructions", True)
    portable = merged(here, work / "portable", False)
    for name in VARIANTS:
        d = work / name
        lib = f"lib{name}.a"
        machine = name in ("selected", "allwords")
        force = name in ("allsame", "allwords")
        source = native if machine else portable
        if name == "modular":
            source = here / "cache_use.lsrk"
        args = [laser, "build", source, "--release", "--lean", "--symbol-prefix", name + "_",
                "--inline-record", "decode_inst", "--emit-abi", d, "--static-lib", d / lib, "--json"]
        if machine:
            args.append("--prove-asm")
        if force:
            args.append("--force-all-checks")
        start = time.perf_counter_ns()
        report = json.loads(subprocess.check_output(args))
        elapsed = (time.perf_counter_ns() - start) / 1e6
        if name == "modular":
            if (report["lean_approved"], report["lean_total"], report["copied_checks_elided"]) != (38, 74, 11):
                raise ValueError("review the imported control")
        elif report["lean_ir"] != {"approved": 40, "total": 76}:
            raise ValueError("different verification decisions")
        if report["trusted_inline_record_hints"] != ["decode_inst"]:
            raise ValueError("lost inline request")
        if (report["checks_emitted"], report["checks_elided"]) != ((51, 0) if force else (36, 15)):
            raise ValueError("different source checks")
        if machine:
            if (json.loads((d / "selection.json").read_text()) != report
                    or report["caller_verified"] or report["linked_verified"]
                    or report["assembly"]["mode"] != "model_equivalence"
                    or report["assembly"]["selections"] != [
                        {"function": "parts", "words": WORDS, "output_registers": [10, 11, 9],
                         "prefix_bytes": 0, "guarded_sites": []}]):
                raise ValueError("unexpected scope or proof")
        size = sum(f.stat().st_size for f in d.rglob("*") if f.is_file())
        print("selection", name, round(elapsed, 1), "ms incl", report.get("proof_ms", 0),
              "proof ms", size, "total bytes", (d / lib).stat().st_size, "archive bytes", flush=True)
        (d / lib).rename(work / lib)


def inspect(data, external):
    packet = {"scope": "block", "function": "parts", "code": [{"expected_word": w} for w in WORDS]}
    for name in VARIANTS:
        symbol = "_" + name + "_cache_use"
        if name in ("selected", "allwords"):
            for entry in ("cache_use", "decode_inst", "decode_all"):
                prove.observe(data, [packet], f"_{name}_{entry}")
        inspect_consumer(data, external, symbol)


def inspect_consumer(data, external, symbol):
    listing = subprocess.check_output(
        ["llvm-objdump", "--disassemble-symbols=" + symbol, "-"], input=data).decode()
    body = listing.split(f"<{symbol}>:\n", 1)[1].split("\n\n")[0]
    for line in body.splitlines():
        if re.search(r"\b(?:bl|blr|br|b)\s+", line):
            if re.search(r"\sb\s+", line) and "<" + symbol + "+" in line:
                continue
            match = re.search(r"\bbl\s+(0x[0-9a-f]+)\b", line)
            if not match or external.get(int(match[1], 16)) != "___stack_chk_fail":
                raise ValueError(f"unexplained transfer in {symbol} {line}")
    print(symbol, 4*len(body.splitlines()), "bytes", len(re.findall(r"\[sp\b", body)),
          "SP references", flush=True)
