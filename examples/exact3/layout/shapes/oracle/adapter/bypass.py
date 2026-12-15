"""Require a value assertion to fail for each skipped K entry in scratch."""
import json
import os
from pathlib import Path
import re
import subprocess

d = Path(os.environ["TMPDIR"])
src = d / "integrated/layout/shapes/src/lib.rs"
original = src.read_text()
assert original == Path(__file__).with_name("lib.rs").read_text()
faults = {
    "new": "Self { shape, origin: LayoutPoint::default(), shape_margin: LayoutUnit::ZERO, wrap_flow: WrapFlow::Clear }",
    "free_inline_segments": "Vec::new()",
    "next_band_y": "None",
}
failures = {}
try:
    for name, answer in faults.items():
        start = original.index("{", original.index(f"pub fn {name}(")) + 1
        src.write_text(original[:start] + f"\n    return {answer};" + original[start:])
        run = subprocess.run(["cargo", "test", "--offline", "--locked", "-p", "exact-layout-shapes",
                              "--test", "exclusions", "--", "--nocapture", "--test-threads=1"],
                             cwd=d / "integrated", stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (d / f"bypass-{name}.log").write_text(run.stdout)
        result = re.search(r"test result: FAILED\. \d+ passed; (\d+) failed;", run.stdout)
        assert run.returncode and result and "assertion" in run.stdout, run.stdout
        failures[name] = int(result[1])
        assert failures[name] > 0
        print("Rejected adapter bypass", name, failures[name], "failed tests")
finally:
    src.write_text(original)
(d / "bypass.json").write_text(json.dumps(failures))
