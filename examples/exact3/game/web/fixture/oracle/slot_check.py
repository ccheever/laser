import os,subprocess,json,hashlib
from pathlib import Path as P
work=P(os.environ["CARGO_TARGET_DIR"])/"tiny"/"fixture"
laser=os.environ["LASER"]
commands=[]
def run(*args):
    commands.append(" ".join(map(str,args)).replace(laser,"$LASER").replace(str(work),"$WORK"))
    r=subprocess.run(args,text=True,stdout=subprocess.PIPE)
    if r.returncode:raise RuntimeError(r.stdout[:2000])
    return r.stdout
src=work/"slots.lsrk"
src.write_bytes(P("oracle/slots.lsrk").read_bytes())
(work/"registry.lsrk").write_bytes(P("registry.lsrk").read_bytes())
r=json.loads(run(laser,"test",src,"--json","--native-timeout-ms","3600000"))
assert r["ok"] and not r["entry_errors"] and r["passed"]>0
assert len(r["entries"])==1 and r["entries"][0]["status"]=="complete"
assert P(r["entries"][0]["path"]).resolve()==src.resolve()
from slot_replay import replay
registry=P("registry.lsrk").read_text()
n=replay(work,registry,commands)
assert n==r["passed"]
faults=[("a.len<b.len","a.len<=b.len"),("cursor>low","cursor>low+1"),("n==slots.len or ","")]
fault_dir=work/"slot_faults"
fault_dir.mkdir(exist_ok=True)
for old,new in faults:
    assert registry.count(old)==1
    replay(fault_dir,registry.replace(old,new),commands,True)
data=dict(refused_mutations=len(faults),commands=commands,laser_test=n,wasm=n,arms=r["arms"],sha256=hashlib.sha256(src.read_bytes()+P("registry.lsrk").read_bytes()).hexdigest())
p=work/"evidence.json"
e=json.loads(p.read_text())
assert e["laser_pin"]==os.environ["K_PIN"]
e["slots"]=data
(work/"slots.json").write_text(json.dumps(data,indent=2)+"\n")
if "registry" in e:p.write_text(json.dumps(e,indent=2)+"\n")
print(data)
