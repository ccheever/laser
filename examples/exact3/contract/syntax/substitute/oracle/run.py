import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path as P

group = P(__file__).resolve().parents[1]
oracle = group / "oracle"
src = P(os.environ["RUST_TREE"]) / "contract/syntax/src"
laser = os.environ["LASER"]
commands = []
def run(*args):
    commands.append(" ".join(map(str,args)).replace(str(P.cwd()),".").replace(str(laser),"laser"))
    return subprocess.check_output(args,text=True)

libs = [P(f) for l in open("artifacts.json") for f in json.loads(l).get("filenames",[]) if f.endswith(".rlib")]
syntax, = [f for f in libs if f.name.startswith("libcontract_syntax")]
flags = [x for p in sorted({f.parent for f in libs}) for x in ["-L","dependency="+str(p)]]
flags += ["--extern",f"contract_syntax={syntax}","--extern","su=libsu.rlib","-L","."]
test = (src/"inline/tests.rs").read_text().split("fn calls_without_locals_")[1]
P("actions.txt").write_text(test.split('r#"')[1].split('"#')[0])
P("names.rs").write_bytes((oracle/"names.rs").read_bytes())
run("rustc","--edition","2024","-O","-C","panic=abort","names.rs",*flags)
if sys.argv[1]=="bench":
    print(run("./names","bench"),end="")
    sys.exit()
answers=run("./names")
P("names.txt").write_text(answers)
assert answers==(oracle/"names.txt").read_text()
tests=["pub fn test_cs_su_names() -> bool:"]
for line in answers.splitlines():
    count,_,data=line.partition(" ")
    word="".join(f"\\x{x:02x}" for x in bytes.fromhex(data))
    tests.append(f'  if cs_su_shown(b"{word}")!={count}: return false')
tests.append("  return true")
k=P("su.lsrk").read_text()+"\n".join(tests)+"\n"
P("cases.lsrk").write_text(k)
parity=json.loads(run(laser,"test","cases.lsrk","--json"))
assert parity["ok"] and parity["passed"]>0 and [x["status"] for x in parity["entries"]]==["complete"]
mutations=[("name[i]==35","name[i]!=35")]
for old,new in mutations:
    assert k.count(old)==1
    P("bad.lsrk").write_text(k.replace(old,new))
    bad=subprocess.run([laser,"test","bad.lsrk","--json"],stdout=subprocess.PIPE)
    assert bad.returncode==1 and json.loads(bad.stdout)["failed"]>0
native=P("native.log").read_text()
a,t=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",native).groups())
r=t-a
assert a+r==t and f"LEAN {a}/{t}" in P("wasm.log").read_text()
report=dict(host=platform.platform(),rustc=run("rustc","--version").strip(),
    compiler_pin=os.environ["K_PIN"],exact3_pin=os.environ["EXACT3_PIN"],
    compiler_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),
    rungs={1:dict(approved=a,total=t,residual=r,commands=[s.split(" >")[0] for s in (group/"check.sh").read_text().splitlines() if s.startswith('"$LASER"')]),
    2:dict(commands=["cargo build --offline --locked --release -p contract-syntax --message-format=json","./names","laser test cases.lsrk --json","laser test bad.lsrk --json"],
           names=len(answers.splitlines()),passed=parity["passed"],refused=mutations)})
P("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print("Evidence",P.cwd()/"evidence.json")
