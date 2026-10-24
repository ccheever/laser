#!/usr/bin/env python3
"""[observed] Exercise checker rejection paths using a full-form hardware file.
[inferred] Replays below test the checker; they provide no hardware evidence.
"""
# @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] a checker must reject missing coverage and corrupt observations.
import argparse
import copy
import json
import pathlib
import re
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
EXE = ROOT / ".lake/build/bin/conformance"


def run(path, *options):
    proc = subprocess.run([str(EXE), *options, str(path)], text=True, capture_output=True)
    match = re.search(r"TOTAL (.+)", proc.stdout)
    counts = dict((k, int(v)) for k, v in re.findall(r"(\w+)=(\d+)", match[1])) if match else {}
    return proc, counts


def write(path, rows, suffix=""):
    path.write_text("".join(json.dumps(row) + "\n" for row in rows) + suffix)


def toggle(value):
    digits = len(value) - 2
    return f"0x{int(value,16)^1:0{digits}x}"


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=pathlib.Path)
    args = parser.parse_args()
    records = {}
    field_examples = []
    branch_examples = []
    total = 0
    with args.results.open() as source:
        for line in source:
            record = json.loads(line)
            records.setdefault(record["form"], record)
            total += 1
            if record["form"] == "str.b.unsigned" and (int(record["word"],16)>>10)&4095 != 4095:
                field_examples.append(record)
            if record["form"] == "b.cond" and int(record["post"]["pc"],16) == int(record["pre"]["pc"],16)+4:
                branch_examples.append(record)
    templates = subprocess.check_output([str(EXE), "--templates"], text=True).splitlines()
    expected = {line.split("\t")[0] for line in templates}
    check(set(records) == expected, "test input must contain every decoder form")
    check(all(row["source"] == "hardware" for row in records.values()), "input must be hardware records")
    rows = list(records.values())
    with tempfile.TemporaryDirectory(prefix="laser-conformance-test-") as directory:
        tmp = pathlib.Path(directory)
        baseline = tmp / "baseline.jsonl"
        write(baseline, rows)
        proc, counts = run(args.results)
        check(proc.returncode == 0 and counts.get("passes") == total and
              counts.get("coverage_failures") == 0, proc.stderr)
        print(f"PASS baseline: {len(rows)} forms, {total} hardware cases; all field classes enforced")
        proc, counts = run(baseline)
        check(proc.returncode == 1 and counts.get("passes") == len(rows) and
              counts.get("coverage_failures") == len(rows), str(counts))
        print("PASS one-case forms: semantically correct records rejected for incomplete coverage")

        corrupt = []
        for kind, index in [("x", 0), ("x", 18), ("x", 28), ("x", 29), ("x", 30),
                            ("v", 0), ("v", 31)]:
            row = copy.deepcopy(rows[0])
            row["post"][kind][index] = toggle(row["post"][kind][index])
            corrupt.append(row)
        for kind in ["sp", "pc"]:
            row = copy.deepcopy(rows[0])
            row["post"][kind] = toggle(row["post"][kind])
            corrupt.append(row)
        for bit in range(4):
            row = copy.deepcopy(rows[0])
            row["post"]["nzcv"] = f"0x{int(row['post']['nzcv'],16)^(1<<bit):x}"
            corrupt.append(row)
        row = copy.deepcopy(rows[0])
        row["post_memory"] = "0x" + f"{int(row['post_memory'][2:4],16)^1:02x}" + row["post_memory"][4:]
        corrupt.append(row)
        bad = tmp / "corrupt.jsonl"
        write(bad, rows + corrupt)
        proc, counts = run(bad)
        check(proc.returncode == 1 and counts.get("passes") == len(rows) and
              counts.get("failures") == len(corrupt) and counts.get("cases") == len(rows)+len(corrupt),
              f"all failures counted: {counts}\n{proc.stderr}")
        check(proc.stderr.count("FAIL line=") == 3, "first three failed cases per form shown")
        print(f"PASS corruption: all {len(corrupt)} X/V/SP/PC/NZCV/memory failures counted")

        missing = tmp / "missing.jsonl"
        write(missing, rows[1:])
        proc, counts = run(missing)
        check(proc.returncode == 1 and counts.get("missing") == 1 and
              f"{rows[0]['form']}: cases=0 passes=0 failures=0" in proc.stdout, str(counts))
        print("PASS missing form: zero-case form reported and rejected")

        malformed = []
        for key in ["word", "form", "code_address", "pre_memory"]:
            row = copy.deepcopy(rows[0])
            row[key] = {"word": "0x00000000", "form": "invented.form",
                        "code_address": "0x0000000000000000", "pre_memory": "0x"}[key]
            malformed.append(row)
        invalid = tmp / "invalid.jsonl"
        write(invalid, malformed + rows, "{not json}\n\n")
        proc, counts = run(invalid)
        check(proc.returncode == 1 and counts.get("invalid") == 6 and
              counts.get("passes") == len(rows), str(counts))
        print("PASS malformed records: all six invalid lines counted; later cases still checked")

        empty = tmp / "empty.jsonl"
        write(empty, [])
        proc, counts = run(empty)
        check(proc.returncode == 1 and counts.get("missing") == len(rows), str(counts))
        print(f"PASS empty file: all {len(rows)} missing forms reported")

        replay = tmp / "replay.jsonl"
        with replay.open("w") as output:
            subprocess.run([str(EXE), "--make-replay", str(baseline)], stdout=output, check=True)
        proc, counts = run(replay, "--allow-replay")
        check(proc.returncode == 1 and counts.get("replay") == len(rows) and
              counts.get("passes") == len(rows) and counts.get("failures") == 0 and
              counts.get("coverage_failures") == len(rows), proc.stderr)
        proc, counts = run(replay)
        check(proc.returncode == 1 and counts.get("failures") == len(rows) and
              counts.get("replay") == len(rows), str(counts))
        print(f"PASS replay: {len(rows)} synthetic comparisons pass explicit replay mode; coverage remains enforced; hardware mode rejects all")
        gap = tmp / "coverage.jsonl"
        write(gap, rows + field_examples)
        proc, counts = run(gap)
        check(proc.returncode == 1 and counts.get("failures") == 0 and
              "COVERAGE str.b.unsigned: missing imm12=4095" in proc.stderr, proc.stderr)
        print("PASS immediate coverage: removing imm12 maximum fails despite all comparisons passing")
        write(gap, [row for row in rows if row["form"] != "b.cond"] + branch_examples)
        proc, counts = run(gap)
        check(proc.returncode == 1 and counts.get("failures") == 0 and
              "both-outcomes" in proc.stderr, proc.stderr)
        print("PASS branch coverage: retaining only fall-through records fails")
        write(gap, rows + [rows[0]]*256)
        proc, counts = run(gap)
        check(proc.returncode == 1 and counts.get("failures") == 0 and
              "distinct>=65" in proc.stderr, proc.stderr)
        print("PASS distinct words: duplicated passing cases cannot supply coverage")
        frames = []
        for addr in [int(rows[0]["scratch_base"],16)-65536,
                     int(rows[0]["scratch_base"],16)+2048+65536,
                     int(rows[0]["code_address"],16)]:
            row = copy.deepcopy(rows[0])
            row["word"] = "0x3900001f"  # [inferred] Corrupted STRB WZR,[X0] input.
            row["pre"]["x"][0] = f"0x{addr:016x}"
            frames.append(row)
        write(gap, frames)
        proc, counts = run(gap)
        check(proc.returncode == 1 and counts.get("failures") == 3 and
              proc.stderr.count("memory frame:") == 3, proc.stderr)
        print("PASS memory frame: stores beyond both 64 KiB margins and into code rejected")
    print("11 checker tests passed")


if __name__ == "__main__":
    main()
