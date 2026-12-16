"""Re-run the exact non-equivalent survivors on their new private tests.

Give each changed call path a distinct name within each Wasm build.
Only one occurrence on the indicated source line is changed. Each test
must return its expected value or contract failure on the original path.
"""
import csv
import json
from pathlib import Path
import re
import subprocess

from gate import LASER, OUT, bridge, portable, run


def witness():
    return group(False)+group(True)


def group(delivery):
    if delivery:
        source=bridge()+Path("oracle/delivery_tests.lsrk").read_text()
    else:
        source = portable() + "\n".join(Path("oracle", f"{name}.lsrk").read_text()
                                  for name in ("replay", "records", "audit", "contracts", "span_tests", "paged_tests"))
    pattern = r"(?m)^(?:pub )?fn (\w+)\(.*(?:\n\t.*)*"
    functions = {m[1]: m[0] for m in re.finditer(pattern, source)}
    with open("oracle/witnesses.tsv") as cases:
        rows = [r for r in csv.DictReader(cases, delimiter="\t")
                if (r["file"]=="oracle/delivery.lsrk")==delivery]
    copies = []
    tests = []
    for i, row in enumerate(rows):
        lines = Path(row["file"]).read_text().splitlines()
        at = int(row["line"])-1
        line = lines[at]
        assert line.count(row["was"]) == 1, row
        before = next(j for j in range(at, -1, -1) if lines[j].startswith(("fn ", "pub fn ")))
        name = lines[before].split("fn ", 1)[1].split("(")[0]
        body = functions[name].splitlines()
        assert body[at-before] == line, row
        body[at-before] = line.replace(row["was"], row["became"])
        test = "test_la_text_" + row["test"]
        tests.append(test)
        changed = {name}
        def visit(f):
            if f not in functions:
                # The imported posting sibling stays unchanged.
                assert f.startswith("la_post_")
                return False
            if f not in changed:
                callees = set(re.findall(r"\b(la_\w+)\(", functions[f])) - {f}
                if any([visit(c) for c in callees]):
                    changed.add(f)
            return f in changed
        assert visit(test), row
        renamed = {f: f"la_trial_{i}_{f}" for f in changed}
        renamed[test] = f"test_fault_{i}"
        for f in sorted(changed):
            code = "\n".join(body) if f == name else functions[f]
            if f != test:
                code = code.removeprefix("pub ")
            copies.append(re.sub(r"\b\w+\b", lambda m: renamed.get(m[0], m[0]), code))
    path = OUT/("delivery_faults.lsrk" if delivery else "witness.lsrk")
    args=[] if delivery else ["--wasm-ld-arg", "-z", "--wasm-ld-arg", "stack-size=1048576"]
    module = path.with_suffix(".wasm")
    path.write_text((source+"\n"+"\n".join(copies)+"\n").replace(
        "pub fn test_", "@export_abi\npub fn test_"))
    subprocess.run([LASER, "build", path, "--target=wasm32", "--dev", "--force-all-checks",
                    *args, "-o", module], check=True)
    survived = json.loads(run("node", "oracle/witness.mjs", module, *tests))
    if survived:
        raise AssertionError([rows[i] for i in survived])
    print("New witnesses rejected", len(rows), "mutations")
    return len(rows)


if __name__ == "__main__":
    witness()
