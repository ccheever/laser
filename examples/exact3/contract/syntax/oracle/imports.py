"""Probe the frozen records with the current compiler in a scratch directory."""
from pathlib import Path
import re, json, os, subprocess

source = (Path(__file__).resolve().parents[1]/"shared.lsrk").read_text()
records = re.findall(r'^record (\w+):.*\n((?:  .*\n)+)',source,re.M)
def write(name,text):
    Path(name+'.lsrk').write_text(text)
def run(*args):
    r = subprocess.run([os.environ['LASER'],*args],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    return r.returncode, r.stdout.strip()
eligible, rejected = [], {}
for name,body in records:
    members = re.findall(r'^  (\w+): (\w+)',body,re.M)
    write('fields',f'pub record {name}:\n{body}')
    write('reader',f'from "fields.lsrk" import {name}\npub fn cs_probe(x: {name}) -> {members[0][1]}:\n  return x.{members[0][0]}\n')
    code,log=run('check','reader.lsrk')
    if code:
        rejected[name] = log
        continue
    eligible.append(name)
assert len(records)==len(re.findall('^record ',source,re.M))
Path('imports.json').write_text(json.dumps(dict(accepted=eligible,rejected=rejected),indent=2))
print(f"{len(eligible)}/{len(records)} records accepted",len(re.findall('^sum ',source,re.M)),"sums")
print("Rejected:",", ".join(rejected))
print(next(iter(rejected.values()),''))
write("fields",''.join(f'pub record {name}:\n{body}\n' for name,body in records if name in eligible))
entries = []
for name,body in records:
    if name not in eligible: continue
    members=re.findall(r'^  (\w+): (\w+)',body,re.M)
    args=', '.join(f'{field}: {i}' for i,(field,ty) in enumerate(members,1))
    entries.append(f"pub fn test_cs_{name}() -> bool:\n  let value={name}({args})\n  return value.{members[-1][0]}=={len(members)}\n")
write("reader",'from "fields.lsrk" import '+', '.join(eligible)+'\n'+''.join(entries))
code,log=run("test","reader.lsrk")
print(log[:450])
assert code==0
