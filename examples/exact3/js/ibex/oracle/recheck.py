"""Reapply initial survivors to the current K and report the failing test."""
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from mutate import build_wasm, joined, source


def read(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("file","line","column","was","became"))


def change(text, row):
    lines = text.splitlines(keepends=True)
    i, j = int(row["line"])-1, int(row["column"])-1
    if lines[i].strip() != row["source"]:
        # A historical helper lost its export attribute on update 6.
        # Only relocate an exact source line with one unique match.
        i, = [n for n,line in enumerate(lines) if line.strip()==row["source"]]
    line = lines[i]
    assert line.strip() == row["source"] and line.startswith(row["was"], j)
    after = j + len(row["was"])
    new = row["became"]
    if new == "(removed)":
        assert row["was"] == "not" and line[after] == " "
        after += 1
        new = ""
    lines[i] = line[:j] + new + line[after:]
    return "".join(lines)


def check(name, program, temp):
    src = Path(temp)/"check.lsrk"
    code, count = joined(name, program)
    src.write_text(code)
    wasm = build_wasm(src)
    run = subprocess.run(["node","oracle/wasm.js",wasm], capture_output=True, text=True, timeout=60)
    if run.returncode:
        failed = re.search(r"Error: (laser_test_ibx_\w+)",run.stderr)
        if not failed:
            raise RuntimeError(run.stderr[-1000:])
        return failed[1]
    assert int(run.stdout.split()[-1]) == count
    if name == "payloads":
        labels = subprocess.run(["node","oracle/label_rows.js",wasm],capture_output=True,text=True,timeout=60)
        if labels.returncode:
            if "Error: laser_test_ibx_label_rows" in labels.stderr:
                return "laser_test_ibx_label_rows"
            raise RuntimeError(labels.stderr[-1000:])
    if name == "wire":
        limit = subprocess.run(["node","oracle/wire_limit.js",wasm],capture_output=True,text=True,timeout=60)
        if limit.returncode:
            if "Error: laser_test_ibx_list_count_limit" in limit.stderr:
                return "laser_test_ibx_list_count_limit"
            raise RuntimeError(limit.stderr[-1000:])
    if name == "strings":
        subprocess.run(["node","oracle/text_limit.js",wasm],check=True)
    return None


def main():
    samples = ["oracle/kmutate.tsv","oracle/audit-sample.tsv","oracle/storage-sample.tsv","oracle/serial-survivors.tsv","oracle/paused-survivors.tsv"]
    rows = [row for file in samples for row in read(file)]
    reasons = {key(row) for row in read("mutation-survivors.tsv") if row["reason"].strip()}
    survivors = list({key(row):row for row in rows if row["result"] == "SURVIVED"}.values())
    assert reasons <= {key(row) for row in survivors}
    targets = set(sys.argv[1:]) or {Path(r["file"]).stem for r in survivors}
    work = Path(os.environ["CARGO_TARGET_DIR"])
    work.mkdir(exist_ok=True,parents=True)
    for name in sorted(targets):
        selected = [r for r in survivors if r["file"] == name+".lsrk" and key(r) not in reasons]
        if not selected:
            continue
        with tempfile.TemporaryDirectory(dir=work) as temp:
            body = source(name)
            assert check(name,body,temp) is None, name
            for row in selected:
                if row["file"]=="local.lsrk" and row["source"]=="if ids.len<2 or (complete and id==0): return 4294967295":
                    # The old guard conflated key zero with a vacant row.
                    # These three historical edits were rejected on that source.
                    # The new header and the occupied zero case have direct tests.
                    assert row["source"] not in body and "pub record IbxPending:" in body
                    print("RETIRED",*key(row),sep="\t",flush=True)
                    continue
                failed = check(name,change(body,row),temp)
                if not failed:
                    raise AssertionError(f"still survived {key(row)}")
                print("REJECTED", *key(row), failed, sep="\t", flush=True)


if __name__ == "__main__":
    main()
