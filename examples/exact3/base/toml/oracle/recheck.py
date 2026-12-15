"""Run from the crate or its kmutate copy. Uses committed K alone."""
import json
import os
from pathlib import Path
import re
import subprocess
from bounded import bounded
from linker import prepare_linker
import sys
import tempfile

parts = ["vendor/base/fields.lsrk","vendor/base/text.lsrk", "position.lsrk"]
vectors = Path("oracle/vectors.lsrk").read_text()
if sys.argv[1:] == ["project"]:
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk","projection.lsrk","oracle/project_tests.lsrk"]
    vectors=Path("oracle/projections.lsrk").read_text()+"\n"+Path("oracle/project_edges.lsrk").read_text()
elif sys.argv[1:] == ["render"]:
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk","oracle/render_tests.lsrk"]
    vectors=Path("oracle/renderings.lsrk").read_text()
elif sys.argv[1:] == ["map"]:
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","map.lsrk"]
    vectors=Path("oracle/map_tests.lsrk").read_text()
elif sys.argv[1:] == ["encode"]:
    parts+=["vendor/base/number.lsrk","reader.lsrk","diagnostic.lsrk","render.lsrk",
            "encode.lsrk","oracle/encode_tests.lsrk"]
    vectors=Path("oracle/encodings.lsrk").read_text()
elif sys.argv[1:] == ["position"]:
    vectors = vectors[vectors.index("pub fn test_position_0"):]
else:
    parts += ["vendor/base/number.lsrk", "reader.lsrk","diagnostic.lsrk",
              "oracle/replay.lsrk", "oracle/contracts.lsrk"]
with tempfile.TemporaryDirectory() as tmp:
    prepare_linker(Path(tmp))
    path = Path(tmp) / "replay.lsrk"
    path.write_text("\n".join(re.sub(r"(?m)^from .*\n", "", Path(p).read_text())
                              for p in parts) + "\n" + vectors)
    cmd = [os.environ["LASER"], "test", path, "--json"]
    # kmutate owns the process group and records timeout separately. An
    # inner timeout would escape its group and look like a refused mutant.
    if os.environ.get("KMUTATE_ROOT"):
        result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE)
    else:
        result = bounded(cmd, text=True, stdout=subprocess.PIPE, timeout=480)
    print(result.stdout)
    result.check_returncode()
    verdict = json.loads(result.stdout)
    assert verdict["ok"] and verdict["passed"] == path.read_text().count("pub fn test_")
