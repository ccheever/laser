"""Join the transitive K dependencies of each committed replay in a kmutate copy."""
from pathlib import Path
import os, re, subprocess, sys
target = "owner" if sys.argv[1] == "limited" else sys.argv[1]
modules = Path("oracle/modules").read_text().split()
vectors = Path("oracle/vectors.txt").read_text()
if target=="faults": vectors += "\n"+Path("oracle/boundaries.lsrk").read_text()
if target == 'plan':
    vectors += "\n" + Path("oracle/plan_cases.lsrk").read_text()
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
work = Path.cwd()
if sys.argv[1]=="limited":
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"limited"
    work.mkdir(exist_ok=True)
def run(*args, **kw):
    return subprocess.run(args,cwd=work,check=True,**kw)

if target!="owner":
    (work/"joined.lsrk").write_text(code)
    r = run(os.environ["LASER"],"run","joined.lsrk","--entry","replay_all",text=True,stdout=subprocess.PIPE)
    assert r.stdout.strip()=="12345",r.stdout
else:
    # Force the same failure paths as a refused allocator. Change only the
    # allocation budgets, retaining any seeded change to the owner methods.
    for case in ["session", "limited"]:
        if case=="session" and sys.argv[1]=="limited": continue
        if case=="limited":
            for ty in ["u8","u32"]:
                decl = f"Arena[{ty}]=arena_new(0)"
                assert decl in code
                code=code.replace(decl, f"Arena[{ty}]=arena_new(8)")
        (work/"joined.lsrk").write_text(code)
        run(os.environ["LASER"],"build","joined.lsrk","--release","--lean",
            "--owner","JaSession","--emit-abi",work,"--static-lib","libjoined.a")
        os.environ["K_ABI"] = str(work/"joined.rs")
        test=Path(f"oracle/{case}.rs").read_text().replace("extern crate exact_js_api;", "")
        test=test.replace("fn main() {","fn main() { assert_eq!(k::replay_all().unwrap(),12345);")
        (work/"session.rs").write_text(test)
        run("rustc","--edition","2021","session.rs","-L",".","-l","static=joined","-o","session")
        run("./session")
