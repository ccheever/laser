"""Build all Rust responses into executable K assertions."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

def byte_literal(value):
    return 'b"' + ''.join('\\x' + value[i:i+2] for i in range(0, len(value), 2)) + '"'

def rows():
    return [json.loads(row) for row in Path("oracle/vectors.jsonl").read_text().splitlines()]

def source():
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines() if p)

def tests(data):
    parts = []
    for i, row in enumerate(data):
        lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
        for field in ("nodes", "bindings", "events"):
            lines.append(f"\tlet {field}={byte_literal(row[field])}")
        def check(fn, args, key):
            expected = row[key] if isinstance(key, str) else key
            lines.append(f"\tif at_selection_{fn}({args})!={str(expected).lower()}: return false")
        check("required_inputs", f"nodes:, timer_count: {row['timers']}", "required")
        check("reports", "nodes:, events:", "reports")
        for event, answer in row["handles"]:
            check("field_handles", f"nodes:, events:, event: {event}", answer)
        check("field_submit", "nodes:, events:", "submit")
        check("field_completion", "nodes:, events:", "completion")
        check("field_insets", "nodes:, bindings:", "field_edges")
        check("content_insets", "nodes:, bindings:, kind: 1", "text_edges")
        parts.append("\n".join(lines + ["\treturn true\n"]))
    return "\n".join(parts)

def replay(folder, program, data):
    path = folder / "selection_test.lsrk"
    path.write_text(program + "\n" + tests(data))
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    result = subprocess.run([env["LASER"], "test", path.name], cwd=folder, env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (folder / "native.log").write_text(result.stdout)
    print(result.stdout[:950], flush=True)
    if result.returncode or "3-arm parity" not in result.stdout:
        raise SystemExit(1)
    passed, total = map(int, re.search(r"(\d+)/(\d+) passed", result.stdout).groups())
    if passed != total or total != len(data):
        raise SystemExit(1)
    return passed

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        replay(Path(tmp),source(),rows())
