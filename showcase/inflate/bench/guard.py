#!/usr/bin/env python3
"""Guard-page valid-input smoke check, separate from the frozen timing executable."""
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
EXT = HERE.parents[2].parent / "_src/a0"
PIN = "c8c56a20f8f621e6a966b716b31f1dedab6a41e3"
BUILD = EXT / "build"


def main():
    binary = BUILD / "inflate-guard"
    subprocess.run(["cc", "-O3", "-g", "-mcpu=native", "-I", str(EXT / ("libdeflate-" + PIN)),
                    str(HERE / "guard.c"), str(BUILD / "libdeflate/libdeflate.a"),
                    str(BUILD / "libincumbent.a"), "-lz", "-lpthread", "-lm", "-o", str(binary)], check=True,
                   env={**__import__("os").environ, "TMPDIR": str(BUILD)})
    rows = [json.loads(l) for l in (HERE / "corpus.jsonl").read_text().splitlines()]
    results = []
    for row in rows:
        result = subprocess.check_output([str(binary), str(EXT / row["input"]), str(EXT / row["output"])], text=True)
        results.append({"id": row["id"], **json.loads(result)})
    (HERE / "recorded/guard.json").write_text(json.dumps({"calls": sum(r["guarded_calls"] for r in results),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "cases": results}, indent=2) + "\n")


if __name__ == "__main__":
    main()
