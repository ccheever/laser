"""Native comparison with committed vectors in a kmutate copy of Forma."""
from pathlib import Path
import os
import re
import struct
import subprocess
import sys

from production import blob, library
from design import chunks

target = sys.argv[1]
modules = {
    "name": ["name", "lex"], "lex": ["lex"], "conditions": ["conditions"],
    "selectors": ["selectors"], "budget": ["budget"],
    "grammar": ["syntax"], "fmt": ["fmt"],
}
keys = dict(name="NAMES", lex="LEX", selectors="PICKS", budget="WORK", conditions="CONDS")
body = library()
# Compile the production dependency closure needed for this stream.
for module in ["name", "selectors", "lex", "budget", "conditions", "grammar", "fmt"]:
    needed = {
        "name": {"name", "lex"}, "lex": {"name", "lex"},
        "selectors": {"selectors"}, "budget": {"budget"},
        "conditions": {"name", "conditions"},
        "grammar": {"name","lex","conditions","grammar"},
        "fmt": {"name","lex","conditions","grammar","fmt"},
    }
    if module not in needed[target]:
        code = re.sub(r"(?m)^from .*\n", "", Path(f"core/{module}.lsrk").read_text())
        body = body.replace(code, "")
tests = ""
for entry in modules[target]:
    raw = Path(f"oracle/{entry}.txt").read_text()
    replay = Path(f"oracle/{entry}.lsrk").read_text()
    if entry in ("syntax", "fmt"):
        helper = "forma_read_design" if entry == "syntax" else "forma_read_layout"
        tests += replay + chunks(raw, "VECTORS", helper, blob)
    else:
        if entry == "name":
            rows = [bytes.fromhex(v) for v in raw.splitlines()]
            data = b"".join(struct.pack("<I", len(row)-1) + row for row in rows)
        else:
            data = bytes.fromhex(raw)
        tests += blob(keys[entry], data) + replay
calls = re.findall(r"^pub fn (test_\w+)\(", tests, re.M)
assert calls
main = "pub fn main() -> u32:\n" + "".join(
    f"\tif not {call}(): return {i+1}\n" for i, call in enumerate(calls)) + "\treturn 0\n"
path = Path(os.environ.get("KMUTATE_ROOT", os.environ["TMPDIR"])) / f"probe_{target}.lsrk"
path.write_text(body + tests + main)
run = subprocess.run([os.environ["LASER"], "run", path, "--entry", "main", "--release"],
                     stdout=subprocess.PIPE, text=True)
sys.exit(0 if run.returncode == 0 and run.stdout.strip() == "0" else 1)
