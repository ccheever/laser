import os, shutil, re
from pathlib import Path
import platform
import json
import subprocess
import sys

env = os.environ
laser = env["LASER"]
tmp = Path(env["TMPDIR"])
mode = sys.argv[1] if len(sys.argv)>1 else "check"
data = dict(compiler=env["K_PIN"], rust=env["EXACT3_PIN"], host=platform.platform(),
            commands=[], rung3={"dependent": "none at pin", "claimed": False})

def run(*args, cwd=None, reject=False):
    label = " ".join(map(str,args)).replace(laser, "laser").replace(str(tmp), "$TMPDIR")
    label = label.replace(env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR")
    print(label, flush=True)
    p = subprocess.run(args,cwd=cwd, text=True, capture_output=True)
    data['commands'].append(dict(command=label, exit=p.returncode))
    if (p.returncode != 0) != reject or (reject and 'FAIL test_' not in p.stdout+p.stderr):
        (tmp/"failure.log").write_text(label+"\n"+p.stdout+p.stderr)
        print((p.stdout+p.stderr)[-3000:])
        raise RuntimeError(label)
    return p.stdout

def cargo(verb,*args):
    return run("cargo",verb,"--locked","--offline","-p","exact-tui-stub",*args,cwd=work)

def read(*files):
    return "\n".join(Path(f).read_text() for f in files)

def test(code):
    path = tmp/"cases.lsrk"
    path.write_text(code)
    r = json.loads(run(laser,"test",path,"--json"))
    assert r["ok"] and r["passed"]>0
    return r["passed"]

prod = read("types.lsrk", "reload/ring.lsrk", "reload/wake.lsrk")
suite = read("oracle/ring.lsrk","oracle/wake.lsrk")
vectors = Path("oracle/vectors.txt")
if mode=="replay":
    print(test(prod+suite+vectors.read_text()))
    sys.exit()
data['rustc'] = run("rustc","--version").strip()
assert data['rustc'].startswith('rustc 1.100.1 ')
src = tmp/"tui.lsrk"
src.write_text(prod)
archive = tmp/"libtui.a"
build = json.loads(run(laser,"build",src,"--release","--lean","--emit-abi",tmp,
                       "--static-lib",archive,"--json"))
assert build["ok"] and build["verification_mode"]=="lean4"
data["rung1"] = dict(approved=build["lean_approved"],
                     residual=build["lean_total"]-build["lean_approved"])
if mode=="k":
    print(data["rung1"])
    sys.exit()
from sandbox import work, crate, prepare
prepare()
if mode=="bench":
    from bench import measure
    measure(cargo,crate,tmp)
    sys.exit()
answers = cargo("run","--quiet","--example","harvest")
shutil.copyfile(crate/"src/wake.rs",tmp/"wake.rs")
shutil.copyfile("oracle/wake.rs",tmp/"trace.rs")
run("rustc","--edition=2024",tmp/"trace.rs","-o",tmp/"trace")
trace=run(tmp/"trace")
answers+=trace
data["wake_traces"]=trace.count("pub fn test_")
if mode=="record":
    vectors.write_text(answers)
assert answers==vectors.read_text(), "oracle drift"
cases = prod+suite+answers
n = test(cases)
wasm = tmp/"tui.wasm"
run(laser,"build",tmp/"cases.lsrk","--release","--lean","--target=wasm32","-o",wasm)
assert int(run("node","oracle/wasm.js",wasm))==n
faults = [("count>=2", "count>2"), ("if count==cap:", "if count!=cap:")]
faults += [("op==7 and reply>0","op==7 and reply>=0"),
           ("0x100000006","0x200000006"),("if reply<0: return 8","if reply<0: return 10"),
           ("|as_u64(mask)", "&as_u64(mask)"), ("if op==14: return 15","if op==14: return 0")]
for a,b in faults:
    assert prod.count(a)==1
    mutant=tmp/"mutant.lsrk"
    mutant.write_text(prod.replace(a,b)+suite+answers)
    run(laser,"test",mutant,reject=True)
data["rung2"] = dict(tests_per_arm=n,arms=["native O3","ASan/UBSan","Pilot"],
                     wasm=n,vectors=answers.count("if not tui_"),mutations_refused=len(faults))
from integrate import install,count
stock=count(cargo("test","--tests","--","--test-threads=1"))
install(crate,tmp)
adapted=count(cargo("test","--tests","--","--test-threads=1"))
assert adapted==stock
data["rung3"].update(stock=stock,adapter=adapted)
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
print(data["rung1"],data["rung2"])
