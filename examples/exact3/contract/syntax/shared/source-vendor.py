"""Assemble the production grammar and normalizer beside the lease API."""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

shared = Path(__file__).resolve().parent
src = shared.parent
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=out) as work:
    subprocess.run([sys.executable, "-B", src/"oracle/join.py", work,
                    "lex","tree","members","walk","cursor","expr","decl","view","steps","normalize"],check=True)
    joined = (Path(work)/"joined.lsrk").read_text()
body=joined+(src/"cursor/assembly.lsrk").read_text()+(shared/"source_calls.lsrk").read_text()+(shared/"source_functions.lsrk").read_text()+(shared/"source_members.lsrk").read_text()+(shared/"source_nodes.lsrk").read_text()+(shared/"source_kernel.lsrk").read_text()
# Keep the transitive closure of these two functions. None of the
# intermediate modules exposes an arena to the host ABI.
body=re.sub(r'^@export_abi\n|^pub ', '', body, flags=re.M)
parts=re.split(r'(?=^(?:record|sum|fn|const) \w+)',body,flags=re.M)
decls={}
for part in parts[1:]:
    name=part.split()[1].split('(')[0].split(':')[0]
    assert name not in decls,name
    decls[name]=part
public={'cs_source_kernel','cs_normalize_merged'}
needed=set(public)
todo=list(needed)
while todo:
    body=decls[todo.pop()]
    words=set(re.findall(r'\b\w+\b',re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)))
    more=(words & decls.keys())-needed
    todo.extend(more)
    needed.update(more)
(out/'grammar.lsrk').write_text(''.join(('pub ' if name in public else '')+decls[name]
                                       for name in decls if name in needed))
for name in ['document.lsrk','source.lsrk']:
    shutil.copyfile(shared/name,out/name)
