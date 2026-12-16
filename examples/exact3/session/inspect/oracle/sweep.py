"""Fast mutation replay uses one file's cases, then all shared vectors."""
import os
from pathlib import Path
import re
import subprocess
import sys
from assemble import assemble
from render import replay

name=sys.argv[1]
fast=len(sys.argv)>2
groups={
    "position":"place|unpublished",
    "select":"target|present|loans|named_refusals|unpublished|describe",
    "style":"style|reference_pages|candidate|losing|visits|unpublished",
    "studio":"board|json_pages|reply|named_refusals",
    "property":"property|invalid_property|invalid_suggestion|sc_",
    "lookup":"located|ios|routes|revision|matches|private_refusals|unpublished",
    "development":"extent|mount|optional_revision",
}
dest=Path(os.environ["KMUTATE_ROOT"])/"build"
dest.mkdir(exist_ok=True)
source=assemble(dest,"replay",{})
tests=replay(name)
if fast:
    def select(match):
        return match[0] if re.match("("+groups[name]+"|edge_"+name+")",match[1]) else ""
    tests=re.sub(r"^pub fn test_ses_inspect_(\w+).*?(?=^(?:pub fn |fn |const |record )|\Z)",select,tests,flags=re.M|re.S)
count=tests.count("pub fn test_")
assert count>0
(dest/"mutant.lsrk").write_text(source+tests)
subprocess.run([os.environ["LASER"],"build","mutant.lsrk","--lean","--dev","--target=wasm32","-o","mutant.wasm"],
               cwd=dest,check=True)
result=subprocess.check_output(["node","oracle/wasm.js",dest/"mutant.wasm"],text=True)
assert int(result)==count
