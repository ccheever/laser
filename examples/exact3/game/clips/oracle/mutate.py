from source import joined
"""Run the copied K against every committed answer. No Rust checkout needed."""
import os, resource, subprocess, sys, tempfile
from pathlib import Path

here=Path.cwd()
prefix="gcx"
vectors=(here/"oracle/vectors.txt").read_text()
indexed=sys.argv[1:]==["indexed"]
fast=sys.argv[1:]==["curves"]
if fast:
    groups_to_run={"curves","rotations","packed_large","requests","segments"}
    vectors="\n".join(row for row in vectors.splitlines() if row.split()[0] in groups_to_run)
    assert {row.split()[0] for row in vectors.splitlines()}==groups_to_run
manifest="indexed.modules" if indexed else "modules"
source=joined(here, manifest)
if indexed:
    from model_tests import model_tests
    source,names,_=model_tests(source,vectors)
    groups=[n[len("laser_"):] for n in names]
else:
    source+="\n"+(here/"oracle/replay.lsrk").read_text()
    groups=[]
    for row in vectors.splitlines():
        tag,count,encoded=row.split()
        blob="".join(f"\\x{x:02x}" for x in bytes.fromhex(encoded))
        groups.append(f"test_{prefix}_{tag}")
        source+=f'\n@export_abi\npub fn {groups[-1]}() -> bool:\n\treturn {prefix}_replay_{tag}(b"{blob}")\n'

assert groups and len(groups)==len(set(groups))
source+="\n@export_abi\npub fn run_vectors() -> u32:\n\tfacets fuel\n"
for i,group in enumerate(groups,1):
    source+=f"\tif not {group}(): return {i}\n"
source+="\treturn 0\n"
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    suite=Path(tmp)/"suite.lsrk"
    suite.write_text(source)
    # A broken loop must also stop the executable launched by the compiler.
    # The CPU limit is inherited by each child, even after a parent exits.
    resource.setrlimit(resource.RLIMIT_CPU, (30, 31))
    result=subprocess.run([os.environ["LASER"],"run",suite,"--entry","run_vectors"],
        text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=tmp,timeout=120)
    answer=result.stdout.strip()
    if result.returncode or answer!="0":
        print(groups[int(answer)-1] if answer.isdecimal() and 0<int(answer)<=len(groups) else answer[-1200:])
        raise SystemExit(1)
print(f"{len(groups)} vector groups passed")
