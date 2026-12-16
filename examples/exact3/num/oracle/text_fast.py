"""Select only the joined formatter's fixed tests and Rust vectors."""
from pathlib import Path
import os
import re

d = Path(os.environ["d"])
tests = (d/"direct.lsrk").read_text() + Path("oracle/vectors.lsrk").read_text()
chunks = re.split(r"(?=^pub fn test_num_)", tests, flags=re.M)
selected = []
for chunk in chunks:
    if not chunk.startswith("pub fn test_num_"):
        continue
    case = re.split(r"\n(?=\S)", chunk, maxsplit=1)[0]
    if re.search(r"num_(?:debug\w*|check_text|format|bad_format)\(", case):
        selected.append(case)
assert selected
helpers = []
for name in ("num_equal", "num_rejected", "num_bad_format", "num_check_text"):
    helpers.append(re.search(r"^fn "+name+r"\(.*?(?=\n\S)", tests, re.M | re.S)[0])
(d/"trial.lsrk").write_text((d/"num.lsrk").read_text() + "\n".join(helpers + selected) + "\n")
