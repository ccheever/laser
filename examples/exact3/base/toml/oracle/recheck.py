"""Run from the crate or its kmutate copy. Uses committed K alone."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from bounded import bounded
from linker import prepare_linker
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("group", choices=["reader", "position", "project", "render", "map", "encode"], nargs="?", default="reader")
parser.add_argument("--wasm", action="store_true")
args = parser.parse_args()


def run(cmd):
    # kmutate owns the process group and records timeout separately. An
    # inner timeout would escape its group and look like a refused mutant.
    if os.environ.get("KMUTATE_ROOT"):
        result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE)
    else:
        result = bounded(cmd, text=True, stdout=subprocess.PIPE, timeout=480)
    print(result.stdout)
    result.check_returncode()
    return result.stdout


parts = ["vendor/base/fields.lsrk","vendor/base/text.lsrk", "position.lsrk"]
vectors = Path("oracle/vectors.lsrk").read_text()
if args.group == "project":
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk","projection.lsrk","oracle/project_tests.lsrk"]
    vectors=Path("oracle/projections.lsrk").read_text()+"\n"+Path("oracle/project_edges.lsrk").read_text()
elif args.group == "render":
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk","oracle/render_tests.lsrk"]
    vectors=Path("oracle/renderings.lsrk").read_text()
elif args.group == "map":
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","map.lsrk"]
    vectors=Path("oracle/map_tests.lsrk").read_text()
elif args.group == "encode":
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk",
            "encode.lsrk","oracle/encode_tests.lsrk"]
    vectors=Path("oracle/encodings.lsrk").read_text()
elif args.group == "position":
    vectors = vectors[vectors.index("pub fn test_position_0"):]
else:
    parts += ["vendor/base/number.lsrk", "reader.lsrk","diagnostic.lsrk",
              "oracle/replay.lsrk", "oracle/contracts.lsrk"]
with tempfile.TemporaryDirectory() as tmp:
    prepare_linker(Path(tmp))
    path = Path(tmp) / "replay.lsrk"
    path.write_text("\n".join(re.sub(r"(?m)^from .*\n", "", Path(p).read_text())
                              for p in parts) + "\n" + vectors)
    count = path.read_text().count("pub fn test_")
    if args.wasm:
        wasm = path.with_suffix(".wasm")
        run([os.environ["LASER"], "build", path, "--target=wasm32", "--lean", "--dev", "-o", wasm])
        assert int(run(["node", "oracle/wasm.js", wasm])) == count
    else:
        verdict = json.loads(run([os.environ["LASER"], "test", path, "--json"]))
        assert verdict["ok"] and verdict["passed"] == count
        assert set(verdict["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
