"""Replay the K register-count experiment on a local Ibex3 3b2d0647 tree."""
import argparse
import collections
import csv
import hashlib
import json
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

from scan import DIRECT, HERE, LASER, engine

sys.path.insert(0, str(DIRECT))
from prove import observe, require

END = '"add v0.16b, v0.16b, v1.16b" "uaddlv h0, v0.16b" "umov w10, v0.h[0]"'
SPLIT = ('"addv b0, v0.16b" "addv b1, v1.16b" "umov w10, v0.b[0]" '
         '"umov w11, v1.b[0]" "add x10, x10, x11"')


def encoding(src):
    lines = re.findall(r'"([^"]+)"', src)
    out = subprocess.check_output(["llvm-mc", "-triple=aarch64", "-show-encoding"],
                                  input="\n".join(lines) + "\n", text=True)
    enc = re.findall(r"encoding: \[([^]]+)\]", out)
    require(len(enc) == len(lines) > 0, "independent assembler")
    return ["0x" + bytes(int(x, 16) for x in row.split(","))[::-1].hex() for row in enc]


def build(work):
    text = (HERE / "live.lsrk").read_text()
    require(text.count(END) == 1, "check source")
    variants = {"wide": "--prove-asm", "split": "--prove-asm", "scalar": "--portable-blocks",
                "replay": "--check-asm", "exact": "--asm"}
    portable = None
    words = {}
    for name, flag in variants.items():
        src = text.replace(END, SPLIT) if name == "split" else text
        if name in ("replay", "exact"):
            # These comparison builds cannot carry portable certificates.
            src = src.replace("  certify no_alloc\n", "")
        d = work / name
        f = work / "live.lsrk"
        f.write_text(src)
        lib = f"lib{name}.a"
        args = [LASER, "build", f, "--release", flag, "--symbol-prefix", name + "_",
                "--emit-abi", d, "--static-lib", d/lib, "--json"]
        report = json.loads(subprocess.check_output(args))
        if flag in ("--prove-asm", "--portable-blocks"):
            facts = tuple(report[k+"_blake3"] for k in ("ir", "witness", "mask"))
            if portable is None:
                portable = facts
                source = report["source_blake3"]
            require(facts == portable and (name == "split" or source == report["source_blake3"]),
                    "portable evidence changed")
            require(report["lean_ir"] == {"approved": 4, "total": 8} and
                    json.loads((d/"selection.json").read_text()) == report, "check decisions")
            if name != "scalar":
                [choice] = report["assembly"]["selections"]
                words[name] = encoding(src)
                require(choice["words"] == words[name] and choice["prefix_bytes"] == 32
                        and choice["guarded_sites"] == [0, 1, 2, 3] and report["prefix_guards"] == 1
                        and report["checks_emitted"] == 0, "count prefix or instruction mismatch")
            else:
                require(not report["assembly"]["selections"] and report["checks_emitted"] == 4,
                        "portable checks")
            print(name, report["proof_ms"], "ms proof", report["elapsed_ms"], "ms total",
                  sum(x.stat().st_size for x in d.iterdir()), "bytes", *facts, flush=True)
        (d/lib).rename(work/lib)
        (d/"live.rs").rename(work/(name+".rs"))
    return list(variants), words


def inspect(exe, words):
    data = exe.read_bytes()
    for name, expected in words.items():
        packet = dict(function="count", scope="block", code=[{"expected_word": w} for w in expected])
        for fn in ("length", "total"):
            result = observe(data, [packet], f"_{name}_{fn}")
            print(name, fn, result["word_matches"][0]["offsets"], result["sha256"])
    for name in ["engine", "rust", "neon", "wide", "split", "scalar"]:
        symbol = f"_{name}_total"
        out = subprocess.check_output(["llvm-objdump","--disassemble-symbols="+symbol,exe], text=True)
        ops = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(\w+)", out, re.M)
        require(ops, symbol)
        print(symbol, len(ops)*4, "bytes", " ".join(ops))


def retain(path, rows):
    # Preserve every time pair without repeating the workload name 12 times.
    groups = collections.defaultdict(list)
    for order, app, case, process, pair, ref, candidate in rows:
        values = groups[(order, app, case, process)]
        require(int(pair)*2 == len(values), "unexpected pair order")
        values.extend((ref, candidate))
    with path.open("x") as out:
        writer = csv.writer(out, lineterminator="\n")
        columns = [f"{side}{i}_ns" for i in range(12) for side in ("reference","candidate")]
        writer.writerow(["order","workload","comparison","process",*columns])
        for key, times in groups.items():
            require(len(times) == 24, "missing pair")
            writer.writerow([*key, *times])


def summary(rows):
    groups = collections.defaultdict(lambda: collections.defaultdict(list))
    for order, app, case, process, pair, ref, candidate in rows:
        groups[(order, app, case)][process].append(int(candidate)/int(ref))
    for key, pairs in groups.items():
        require(len(pairs) == 9 and all(len(x) == 12 for x in pairs.values()), "incomplete sample")
        values = list(map(statistics.median, pairs.values()))
        rng = random.Random(46)
        samples = sorted(statistics.median(rng.choices(values, k=len(values))) for _ in range(10000))
        print(*key, *(round(v, 4) for v in [statistics.median(values), samples[249], samples[9749]]))


def run(args, work):
    root = args.ibex.resolve()
    analyze = (root/"crates/ibex-aot/src/analyze.rs").read_bytes()
    require(hashlib.sha256(analyze).hexdigest() ==
            "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4",
            "review RegSet layout before borrowing its representation")
    libs = engine(root)
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        output = work/(name+".ibc")
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{name}.tsx", "-o", output], check=True)
        apps.append(output)
    names, words = build(work)
    for f in ("live.rs", "pairs.rs"):
        shutil.copy(HERE/f, work)
    rows = []
    for order in ("memory", "normal", "reverse"):
        cmd = ["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "lto=fat", "-C", "panic=abort",
               "-C", "codegen-units=1", "-L", f"dependency={libs['ibex_aot'].parent}", "-L", "."]
        for key in ("ibex_aot", "ibex_bc"):
            cmd += ["--extern", f"{key}={libs[key]}"]
        if order == "memory":
            cmd += ["--cfg", 'feature="memory"']
        for n in (names[::-1] if order == "reverse" else names):
            cmd += ["-l", "static=" + n]
        exe = work/"counts"
        subprocess.run(cmd + ["live.rs", "-o", exe], cwd=work, check=True)
        inspect(exe, words)
        subprocess.run([exe, "check", *apps], check=True)
        if order == "memory":
            lines = subprocess.check_output([exe, "memory", *apps], text=True).splitlines()
            require(len(lines) == 54 and all(row.endswith(" 0 0") for row in lines),
                    "check allocations in timed work")
            print("no Rust allocations observed", len(lines))
        elif args.csv:
            for i in range(9):
                for line in subprocess.check_output([exe,str(i),*apps], text=True).splitlines():
                    tag, *parts = line.split()
                    require(tag == "ns", line)
                    rows.append([order, *parts])
    if rows:
        summary(rows)
        retain(args.csv, rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex", type=Path)
    parser.add_argument("--csv", type=Path)
    with tempfile.TemporaryDirectory() as wd:
        run(parser.parse_args(), Path(wd))
