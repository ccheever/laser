"""Probe the frozen records with the current compiler in a scratch directory."""
from pathlib import Path
import json
import os
import re
import subprocess

source = (Path(__file__).resolve().parents[1]/"shared.lsrk").read_text()
records = dict(re.findall(r'^record (\w+):.*\n((?:  .*\n)+)',source,re.M))
assert len(records)==len(re.findall('^record ',source,re.M))
members = {name: re.findall(r'^  (\w+): (\w+)',body,re.M) for name,body in records.items()}


def build(name, prefix="value"):
    """Read back every scalar, including fields reached through nested records."""
    operands, checks = [], []
    for i, (field, ty) in enumerate(members[name], 1):
        path = f"{prefix}.{field}"
        if ty in records:
            arg, nested = build(ty, path)
            checks.extend(nested)
        else:
            arg = "true" if ty=="bool" else str(i)
            checks.append(f"{path}=={arg}")
        operands.append(f"{field}: {arg}")
    return name+"("+", ".join(operands)+")", checks


def test(name):
    value, checks = build(name)
    return (f"pub fn test_cs_{name}() -> bool:\n  let value={value}\n"
            +"".join(f"  if not ({check}): return false\n" for check in checks)
            +"  return true\n")


def write(names, readers):
    Path("fields.lsrk").write_text("".join(f"pub record {n}:\n{records[n]}\n" for n in names))
    Path("reader.lsrk").write_text('from "fields.lsrk" import '+', '.join(names)+'\n'
                                   +''.join(test(n) for n in readers))


def run(*args):
    return subprocess.run([os.environ['LASER'],*args],text=True,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT)


eligible, rejected = [], {}
for name in records:
    needed = {name}
    while True:
        extra = {t for n in needed for _,t in members[n] if t in records} - needed
        if not extra:
            break
        needed.update(extra)
    write([n for n in records if n in needed], [name])
    result = run("check","reader.lsrk")
    if result.returncode:
        rejected[name] = result.stdout
    else:
        eligible.append(name)

Path("imports.json").write_text(json.dumps(dict(accepted=eligible,rejected=rejected),indent=2))
sums=len(re.findall('^sum ',source,re.M))
print(f"{len(eligible)}/{len(records)} records accepted",sums,"sums")
if rejected:
    print("Rejected:",", ".join(rejected))
    raise SystemExit(next(iter(rejected.values())))
write(eligible,eligible)
for args in (["test","reader.lsrk"],
             ["build","reader.lsrk","--release","--lean","--target=native64"],
             ["build","reader.lsrk","--release","--lean","--target=wasm32"]):
    result=run(*args)
    print(result.stdout[:600])
    result.check_returncode()
