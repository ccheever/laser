#!/usr/bin/env python3
"""Measure the frozen Lean constructors without parsing their printed syntax.

Run from any directory. Builds only the existing FragmentV1 lemma dependency;
compiles the frozen term modules (not ZContract) in a disposable temp directory.
"""
# @ref LLP 0002.003#4-sequence-gates-and-cost — reproducible S3 sizing evidence.
import os
import ast
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
VALIDATOR = ROOT / "validator"


def run(args, **kwargs):
    return subprocess.run(args, cwd=VALIDATOR, check=True, text=True, **kwargs)


def main():
    run(["lake", "build", "Validator.Showcase.FragmentV1Lemmas"])
    with tempfile.TemporaryDirectory(prefix="laser-s3-measure-") as directory:
        work = Path(directory)
        for source in (HERE / "ir").glob("*.lean"):
            if source.name != "ZContract.lean":
                shutil.copyfile(source, work / source.name)
        shutil.copyfile(HERE / "measure_lowering.lean", work / "Measure.lean")
        env = dict(os.environ, LEAN_PATH=directory)
        # Frozen module names are dependency-ordered, including P0000 before Z.
        for source in sorted(work.glob("F*.lean")) + [work / "Program.lean"]:
            run(["lake", "env", "lean", f"--root={directory}", "-o",
                 str(source.with_suffix(".olean")), str(source)], env=env)
        result = run(["lake", "env", "lean", f"--root={directory}", "--run",
                      str(work / "Measure.lean")], env=env, capture_output=True)
        print(result.stdout, end="")
        rows = [line.split("\t") for line in result.stdout.splitlines()]
        graph = {r[0]: [c.strip() for c in r[3].strip("[]").split(",") if c.strip()]
                 for r in rows}

        def depth(name, stack=()):
            assert name not in stack, f"cycle: {stack + (name,)}"
            return 1 + max((depth(c, stack + (name,)) for c in graph[name]), default=0)

        assert len(rows) == 18
        assert all(sum(ast.literal_eval(r[2])) == int(r[1]) for r in rows)
        assert all("runtime:safe" not in r[10] for r in rows)
        assert all(int(r[15]) <= 64 for r in rows)
        print("SUMMARY", {"functions": len(rows), "locals": sum(int(r[1]) for r in rows),
                          "calls": sum(map(len, graph.values())), "acyclic": True,
                          "callDepth": max(map(depth, graph)),
                          "guards": [sum(ast.literal_eval(r[5])[i] for r in rows)
                                     for i in range(5)],
                          "accessChecks": sum(int(r[6]) for r in rows),
                          "conversionTests": sum(int(r[12]) for r in rows),
                          "expressionDepth": max(int(r[15]) for r in rows)})
        offset = 80  # Ten host callee-save registers; LR belongs to the root frame.
        for row in rows:
            size = (8 * int(row[1]) + 16 * int(row[13]) + 8 * int(row[14]) + 520 + 15) // 16 * 16
            print("FRAME", row[0], offset, size)
            offset += size
        print("FRAME_BYTES", offset)


if __name__ == "__main__":
    main()
