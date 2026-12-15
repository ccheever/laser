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
    if name == "strings":
        subprocess.run(["node","oracle/text_limit.js",wasm],check=True)
    return None


def main():
    rows = read("oracle/kmutate.tsv")
    reasons = {key(row) for row in read("mutation-survivors.tsv") if row["reason"].strip()}
    survivors = [row for row in rows if row["result"] == "SURVIVED"]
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
                failed = check(name,change(body,row),temp)
                if not failed:
                    raise AssertionError(f"still survived {key(row)}")
                print("REJECTED", *key(row), failed, sep="\t", flush=True)


if __name__ == "__main__":
    main()
