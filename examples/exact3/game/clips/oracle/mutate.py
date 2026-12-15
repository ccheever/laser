"""Run the copied production modules against the immutable Rust corpus."""
import os, subprocess, tempfile
from pathlib import Path
root=Path.cwd()
source="\n".join((root/m).read_text() for m in (root/"modules").read_text().split())
source+="\n"+(root/"oracle/replay.lsrk").read_text()
prefix="gcx"
groups=[]
for row in (root/"oracle/vectors.txt").read_text().splitlines():
    tag,count,encoded=row.split()
    blob="".join(f"\\x{x:02x}" for x in bytes.fromhex(encoded))
    groups.append(tag)
    source+=f'\n@export_abi\npub fn test_{prefix}_{tag}() -> bool:\n\treturn {prefix}_replay_{tag}(b"{blob}")\n'
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    suite=Path(tmp)/"suite.lsrk"
    suite.write_text(source)
    result=subprocess.run([os.environ["LASER"],"test",suite,"--target=native64"],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(result.stdout[-1200:])
    if result.returncode or f"{len(groups)}/{len(groups)} passed" not in result.stdout:
        raise SystemExit(1)
