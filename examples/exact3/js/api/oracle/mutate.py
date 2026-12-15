"""Join the transitive K dependencies of each committed replay in a kmutate copy."""
from pathlib import Path
import os, re, subprocess, sys
target = sys.argv[1]
modules = Path("oracle/modules").read_text().split()
vectors = Path("oracle/vectors.txt").read_text()
if target=="faults": vectors += "\n"+Path("oracle/boundaries.lsrk").read_text()
if target == 'plan':
    modules += Path("oracle/host_modules").read_text().split()
    vectors = vectors.replace("ja_decode(", "ja_plan_decode(")
# Select whole tests by area. Keep all calls, assertions, data and helper bodies.
prefixes = {
    "faults": ("ja_fault_", "ja_config", "ja_decode_0", "ja_retry", "ja_turns"),
    "dispatch": ("ja_retry","ja_turns","ja_protocol"),
    "decode": ("ja_decode_", "ja_capacity"),
    "plan": ("ja_decode_", "ja_capacity"),
    "types": ("ja_",),
    "owner": ("ja_protocol", "ja_retry", "ja_turns"),
}
if target == "owner": modules.append("owner.lsrk")
joined = "\n".join(Path(f).read_text() for f in modules) + "\n" + vectors
joined = re.sub(r"^(?:@export_abi|from .*)\n", "", joined, flags=re.M)
matches = list(re.finditer(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",joined,re.M))
parts = {}
for i,m in enumerate(matches):
    assert m[1] not in parts
    parts[m[1]] = joined[m.start():matches[i+1].start() if i+1<len(matches) else None]
tests = [name for name in parts if name.startswith('test_') and name[5:].startswith(prefixes[target])]
assert tests
used = set()
stack = list(tests)
if target == "owner": stack.append("JaSession")
while stack:
    name = stack.pop()
    if name not in used:
        used.add(name)
        stack.extend(n for n in re.findall(r"\b\w+\b",parts[name]) if n in parts)
code = "\n".join(v for k,v in parts.items() if k in used)
code += "\npub fn replay_all() -> u32:\n"
code += "".join("\tif not "+name+"(): return 0\n" for name in tests)
code += "\treturn 12345\n"
if target=="owner":
    code=code.replace("pub fn replay_all()", "@export_abi\npub fn replay_all()")
Path("joined.lsrk").write_text(code)
if target!="owner":
    r = subprocess.run([os.environ["LASER"],"run","joined.lsrk","--entry","replay_all"],text=True,stdout=subprocess.PIPE,check=True)
    assert r.stdout.strip()=="12345",r.stdout

if target == "owner":
    subprocess.run([os.environ["LASER"],"build","joined.lsrk","--release","--lean",
        "--owner","JaSession","--emit-abi",".","--static-lib","libjoined.a"], check=True)
    os.environ["K_ABI"] = str(Path("joined.rs").resolve())
    Path("session.rs").write_text(Path("oracle/session.rs").read_text().replace("extern crate exact_js_api;", "").replace("fn main() {","fn main() { assert_eq!(k::replay_all().unwrap(),12345);"))
    subprocess.run(["rustc","--edition","2021","session.rs","-L",".","-l","static=joined","-o","session"],check=True)
    subprocess.run(["./session"],check=True)
