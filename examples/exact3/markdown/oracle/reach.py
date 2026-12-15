"""Independently replay on a copy of the native output with function entry counters."""
from pathlib import Path
import json
import re
import subprocess
from check import D

# Require generated code and at least one runtime call for every local implementation.
owners = {}
for path in sorted(Path(".").glob("*.lsrk")):
    if path.stem.endswith("_test"):
        continue
    for name in re.findall(r"^(?:pub )?fn (\w+)\(", path.read_text(), re.M):
        owners[name] = path.name
names = sorted(owners)
code = (D/"k/md.c").read_text()
for i, name in enumerate(names):
    signature = rf"^(?:static )?uint32_t laser_{name}\(.*\) \{{"
    code, n = re.subn(signature, lambda m: m[0]+f"\n    visited[{i}]=1;", code, flags=re.M)
    if n != 1:
        raise ValueError(f"expected one native definition of {name}, found {n}")
probe = D/"reach.c"
probe.write_text(f"unsigned char visited[{len(names)}];\n"+code)
subprocess.run(["clang","-O2","-ffp-contract=off","-I",D/"k",probe,"oracle/replay.c",f"-DMD_ENTRIES={len(names)}","-o",D/"reach"],check=True)
words,count,_ = (D/"sizes").read_text().split()
bits, summary = subprocess.check_output([D/"reach",D/"vectors.bin",words,count],text=True).splitlines()
if len(bits)!=len(names) or not set(bits)<={"0","1"}:
    raise ValueError(summary)
hits = {name:{"source":owners[name],"visited":int(bit)} for name,bit in zip(names,bits)}
(D/"reach.json").write_text(json.dumps(hits,indent=2)+"\n")
missing = [name for name,bit in zip(names,bits) if bit=="0"]
print(f"matched {bits.count('1')}/{len(names)} function entries, {summary}")
if missing:
    raise SystemExit("unreached: "+", ".join(missing))
