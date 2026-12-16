"""Run the import examples with one vendor module per consuming crate."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
style = here.parents[1]
sys.path.insert(0, str(style / "oracle"))
from test_report import complete

laser = os.environ["LASER"]
bundles = {"lower": ["value", "resolve", "scale", "shadows"], "cli": ["tree", "computed", "mono", "theme"]}


def client(entries):
    imports = {}
    bodies = []
    for entry in entries:
        path = here / (entry + "_tests.lsrk")
        first, body = path.read_text().split("\n", 1)
        prefix = 'from "api.lsrk" import '
        assert first.startswith(prefix), path
        imports.update(dict.fromkeys(first[len(prefix):].split(", ")))
        bodies.append(body)
    return prefix + ", ".join(imports) + "\n" + "\n".join(bodies)


def check(folder, name, entries):
    folder.mkdir()
    module = folder / "api.lsrk"
    host = folder / "client.lsrk"
    wasm = folder / "client.wasm"
    subprocess.run([sys.executable, "-B", here.parent / "vendor.py", module, *entries],
                   cwd=folder, check=True)
    host.write_text(client(entries))
    tests = json.loads(subprocess.check_output([laser, "test", host, "--json"]))
    complete(tests, [host])
    assert tests["ok"] and tests["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    proof = json.loads(subprocess.check_output(
        [laser, "build", host, "--release", "--lean", "--target=wasm32", "-o", wasm, "--json"]))
    assert proof["ok"] and proof["verification_mode"] == "lean4"
    executed = json.loads(subprocess.check_output(["node", style / "oracle/wasm.mjs", wasm]))
    assert len(executed) == tests["passed"] == host.read_text().count("pub fn test_") > 0
    print(name, tests["passed"], proof["checks_elided"], proof["checks_emitted"], flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as scratch:
        for name, entries in bundles.items():
            check(Path(scratch) / name, name, entries)
