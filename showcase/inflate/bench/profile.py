#!/usr/bin/env python3
"""Sample every frozen input with Instruments; export and classify leaf PCs using inline DWARF."""
import collections
import datetime
import hashlib
import json
from pathlib import Path
import re
import subprocess
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
EXT = HERE.parents[2].parent / "_src/a0"
BUILD = EXT / "build"
REFILL = {77, 123, 137, 158, 346, 413, 431, 471, 476, 517, 524, 527, 534, 570, 572, 686, 712, 720}
CONSUME = {359, 360, 393, 394, 401, 402, 456, 457, 518, 519, 544, 545}


def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()


def classify(name, symbols):
    if "adler32" in name: return "adler"
    if name == "build_decode_table": return "table_header"
    locations = re.findall(r"([A-Za-z0-9_./-]+\.(?:h|c)):(\d+)\)", symbols)
    template = next((int(line) for file, line in locations if file.endswith("decompress_template.h")), None)
    if template is not None:
        if template < 337: return "stored_copy" if 251 <= template <= 288 else "table_header"
        if 590 <= template <= 669 or 726 <= template <= 737: return "match_copy"
        if template in REFILL or template in CONSUME: return "bit_reader"
        return "decode_loop"
    if "libdeflate_deflate_decompress" in name: return "decode_loop"
    if "libdeflate_zlib" in name: return "framing"
    return "harness_other"


def parse(path):
    root = ET.parse(path).getroot()
    ids = {e.attrib["id"]: e for e in root.iter() if "id" in e.attrib}
    def resolve(e): return ids[e.attrib["ref"]] if "ref" in e.attrib else e
    counts = collections.Counter()
    for row in root.iter("row"):
        stack = row.find("tagged-backtrace")
        if stack is None: continue
        stack = resolve(stack)
        frames = [resolve(f) for f in stack.findall("frame")]
        if not frames: continue
        weight = resolve(row.find("weight"))
        leaf = frames[0]
        # For out-of-line libc copies, charge the actual library callsite, preserving the leaf name.
        frame = next((f for f in frames if f.find("binary") is not None and
                      resolve(f.find("binary")).attrib.get("name") == "inflate-bench"), None)
        if frame is None:
            counts[(leaf.attrib.get("name", "unknown"), None)] += int(weight.text)
            continue
        binary = resolve(frame.find("binary"))
        pc = (int(frame.attrib["addr"], 16) - int(binary.attrib["load-addr"], 16) + 0x100000000) & ~3
        counts[(frame.attrib.get("name", "unknown"), pc)] += int(weight.text)
    return counts


def symbolize(pcs):
    ordered = sorted({pc for _, pc in pcs if pc is not None})
    if not ordered: return {}
    text = subprocess.check_output(["atos", "-i", "-d", "|", "-o",
                                  str(BUILD / "inflate-bench.dSYM/Contents/Resources/DWARF/inflate-bench"),
                                  *[hex(pc) for pc in ordered]], text=True)
    blocks = text.split("\n|\n")
    assert len(blocks) == len(ordered) + 1 and not blocks[-1].strip(), (len(blocks), len(ordered))
    return dict(zip(ordered, blocks[:-1]))


def main():
    raw = BUILD / "profiles"; raw.mkdir(exist_ok=True)
    records = HERE / "recorded/profiles.jsonl"
    if records.exists(): raise SystemExit("Refusing to overwrite a profile recording")
    rows = [json.loads(l) for l in (HERE / "corpus.jsonl").read_text().splitlines()]
    binary = BUILD / "inflate-bench"
    for row in rows:
        trace = raw / (row["id"] + ".trace")
        export = raw / (row["id"] + ".xml")
        env = {"start_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
               "uptime": subprocess.check_output(["uptime"], text=True).strip(),
               "binary_sha256": sha(binary), "id": row["id"], "family": row["family"],
               "level": row["level"], "split": row["split"]}
        cmd = [str(binary), "--profile", str(EXT / row["input"]), str(EXT / row["output"]), "0", "6"]
        child = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        recorded = subprocess.run(["xcrun", "xctrace", "record", "--template", "Time Profiler",
                                   "--attach", str(child.pid), "--time-limit", "3s", "--output", str(trace)],
                                  capture_output=True, text=True)
        stdout, stderr = child.communicate()
        if child.returncode or recorded.returncode:
            raise RuntimeError((row["id"], child.returncode, stdout, stderr, recorded.stdout, recorded.stderr))
        subprocess.run(["xcrun", "xctrace", "export", "--input", str(trace), "--xpath",
                        '/trace-toc/run[@number="1"]/data/table[@schema="time-profile"]',
                        "--output", str(export)], capture_output=True, text=True, check=True)
        counts = parse(export)
        assert sum(counts.values()) > 100_000_000, "Too few samples"
        symbols = symbolize(counts)
        buckets = collections.Counter()
        pcs = []
        for (name, pc), weight in sorted(counts.items(), key=lambda kv: -kv[1]):
            symbol = symbols.get(pc, "")
            category = classify(name, symbol)
            buckets[category] += weight
            pcs.append({"pc": hex(pc) if pc is not None else None, "name": name,
                        "weight_ns": weight, "category": category,
                        "inline": symbol.replace(str(EXT), "_src/a0")})
        result = {**env, "sample_weight_ns": sum(counts.values()), "categories": dict(buckets),
                  "export_sha256": sha(export), "export": str(export.relative_to(EXT)), "pcs": pcs}
        with records.open("a") as out: out.write(json.dumps(result) + "\n")
        print(row["id"], dict(buckets), flush=True)


if __name__ == "__main__":
    main()
