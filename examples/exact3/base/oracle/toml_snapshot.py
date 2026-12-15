"""Run the TOML owner's full oracle on snapshot 006 in an isolated copy."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
d = Path(tempfile.mkdtemp(dir=target.parent, prefix="config_source_"))
print(d,flush=True)
shutil.copytree("toml",d,dirs_exist_ok=True)
for name in ("position.lsrk", "reader.lsrk"):
    shutil.copyfile(Path("snapshot/006/toml")/name,d/name)
vendor=d/"vendor/base"
shutil.copyfile("text.lsrk",vendor/"text.lsrk")
# The owner's join expects a single number module. Include the actual
# record definitions, as in the base standalone check.
fields=Path("fields.lsrk").read_text().replace("pub record ","record ")
number=re.sub(r"(?m)^from .*\n","",Path("number.lsrk").read_text())
(vendor/"number.lsrk").write_text(fields+"\n"+number)
contracts=d/"oracle/contracts.lsrk"
contracts.write_text(contracts.read_text()+"\n"+Path("oracle/toml_edges.lsrk").read_text().replace("pub fn test_base_toml_edges","fn bt_edges"))
# The original contract is the single import test. Invoke the extra
# checks from it so the import and joined runs both evaluate them.
contracts.write_text(contracts.read_text().replace("pub fn test_bt_retry() -> bool:\n\tfacets no_gc, fuel\n",
    "pub fn test_bt_retry() -> bool:\n\tfacets no_gc, fuel\n\tif not bt_edges(): return false\n"))
assert "if not bt_edges()" in contracts.read_text()
# Both publication modes link arrays, now at separate sites.
rules=d/"oracle/mutations.tsv"
rules.write_text(rules.read_text().replace("array-order\te[tail+11]=n\te[tail+11]=0",
    "array-order\tif tail!=0: e[tail+11]=n\tif tail!=0: e[tail+11]=0\n"
    "document-order\telse: e[tail+11]=n\telse: e[tail+11]=0"))
# Test the shortened initialization loop on deliberately reused storage
# first. A stale link can cycle inside the full mutated reader. Keep all
# other mutants and the unchanged control on the complete replay.
focused=Path("oracle/toml_faults.lsrk").read_text()
(d/"oracle/first.lsrk").write_text(focused)
replay=d/"oracle/replay.lsrk"
replay.write_text(focused+"\n"+replay.read_text())
mutator=d/"oracle/mutate.py"
body=mutator.read_text()
before="source.write_text(code.replace(before,after)+tests)"
assert body.count(before)==1
mutator.write_text(body.replace(before,
    'probe=Path("oracle/first.lsrk").read_text() if name=="zero-loop" else tests\n'
    '        source.write_text(code.replace(before,after)+"\\n"+probe)'))
subprocess.run([d/"check.sh"],check=True)
