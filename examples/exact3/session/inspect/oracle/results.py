"""Keep parent totals and the full diagnostic of a failed subprocess."""
from pathlib import Path
import json
import os
import re

SUMMARY = re.compile(
    r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; "
    r"\d+ measured; (\d+) filtered out;[^\n]*", re.M)


def summarize(log, row, selected, dest, tree, temp):
    totals = [0, 0, 0]
    failures = []
    blocks = []
    cursor = 0
    for match in SUMMARY.finditer(log):
        if not selected and match[4] != "0":
            continue
        counts = list(map(int, match.groups()[:3]))
        totals = [a + b for a, b in zip(totals, counts)]
        if counts[1]:
            target = log[cursor:match.end()]
            detail = target[target.index("failures:"):] if "failures:" in target else target
            blocks.append(detail)
            names = detail.rsplit("failures:\n", 1)[-1]
            failures.extend(re.findall(r"^    (\S+)$", names, re.M))
        cursor = match.end()
    row.update(zip(("passed", "failed", "ignored"), totals))
    row["failures"] = failures
    if row["exit"]:
        if not blocks or re.search(r"^error(?:\[E\d+\]|: (?:couldn.t read|doctest))", log, re.M):
            blocks.append(log[-4000:])
        raw = "\n".join(blocks)
        for path, alias in [(dest, "$BUILD"), (tree, "$RUST_TREE"), (temp, "$TMPDIR"),
                            (dest.parent, "$TARGET")]:
            raw = raw.replace(str(path), alias)
        row["output"] = raw


if __name__ == "__main__":
    # Regenerate only the summaries from an existing check, without discarding
    # any failed process exit or inferring a pass from the number of tests.
    dest = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"inspect_all"
    path = Path("evidence.json")
    data = json.loads(path.read_text())
    section = data["rung3"]
    for key, row in section.items():
        if isinstance(row, dict) and "command" in row:
            before = tuple(row[k] for k in ("passed", "failed", "ignored"))
            summarize((dest/(key+".log")).read_text(), row,
                      key == "same_length" or key.endswith("_hourly"),
                      dest, Path(os.environ["RUST_TREE"]), Path(os.environ["TMPDIR"]))
            assert before == tuple(row[k] for k in ("passed", "failed", "ignored"))
            assert len(row["failures"]) == row["failed"], key
    path.write_text(json.dumps(data, indent=2)+"\n")
