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

def vendors():
    snap = sorted(p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit())[-1]
    result = {}
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        name = path.relative_to("vendor")
        original = Path("../..")/name
        if name.parts[0]=="base":
            original = snap / path.name
            print(f"{path} = snapshot {snap.name}")
        assert path.read_bytes()==original.read_bytes(),path
        result[str(name)] = str(original)
    run("rustc","--edition=2024","oracle/unicode.rs","-O","-o",tmp/"unicode")
    table = run(tmp/"unicode")
    assert table==re.search(r'KH_ESCAPES: Slice\[u8\]=b"([^"]+)"', read("vendor/plan/kernel-helpers/debug.lsrk"))[1]
    return dict(sources=result,debug_toggles=len(table)//16)

vendor = read("vendor/base/text.lsrk","vendor/grants/text.lsrk","vendor/grants/codec.lsrk",
              "vendor/grants/sha256.lsrk","vendor/plan/kernel-helpers/types.lsrk",
              "vendor/plan/kernel-helpers/debug.lsrk")
prod = vendor + read("types.lsrk","reload/status.lsrk","reload/shape.lsrk","reload/metrics.lsrk","reload/labels.lsrk", "reload/ring.lsrk", "reload/wake.lsrk")
hot=read("reload/hot.lsrk")
prod+=hot.split("\n",1)[1]
suite = read("oracle/status.lsrk","oracle/shape.lsrk","oracle/hot.lsrk","oracle/metrics.lsrk","oracle/labels.lsrk","oracle/ring.lsrk","oracle/wake.lsrk")
vectors = Path("oracle/vectors.txt")
if mode=="replay":
    print(test(prod+suite+vectors.read_text()))
    sys.exit()
data['rustc'] = run("rustc","--version").strip()
assert data['rustc'].startswith('rustc 1.100.1 ')
data["vendor"]=vendors()
shutil.copyfile("types.lsrk",tmp/"types.lsrk")
(tmp/"hot.lsrk").write_text(hot)
run(laser,"check",tmp/"hot.lsrk")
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
faults += [('b"waiting_for_match"): return 3','b"waiting_for_match"): return 1'),
           ('b"errors-only"): return 1','b"errors-only"): return 0'),
           ('if sqlite: return 2','if sqlite: return 1'),
           ('if (mask&4)!=0:', 'if (mask&4)==0:')]
faults += [("return (upper+u32_to_f64(as_u32(us)))/1000.0","return (upper+u32_to_f64(as_u32(us)))/100.0"),
           ("if cmp<0: lo=mid+1","if cmp>0: lo=mid+1"),
           ("ends[at]=start+key.len","ends[at]=start"),
           ("if step==2:", "if step==3:")]
faults += [("if s[0]==0 or s[2]==0:", "if s[0]!=0 or s[2]==0:"),
           ("if role==6:", "if role==5:"),("ticket: s[4]+1","ticket: s[4]+2"),
           ("if interval: return 2","if interval: return 1"),
           ("if migrate_object: return 3","if migrate_object: return 2")]
faults += [('name: b"state"','name: b"State"'), ('if cursor==5 and (mask&8)==0:', 'if cursor==5 and (mask&8)!=0:')]
faults += [("if arg>=3: words", "if arg>3: words"), ("words[i]=packet[i]", "words[i]=packet[0]"), ("cell[0]=value\n\t\treturn 6","cell[0]=value\n\t\treturn 3")]
for a,b in faults:
    assert prod[len(vendor):].count(a)==1,a
    mutant=tmp/"mutant.lsrk"
    target=next(p.stem for p in Path("reload").glob("*.lsrk") if a in p.read_text())
    prefix=vendor if target=="labels" else ""
    if target=="metrics": prefix=read("vendor/base/text.lsrk")
    selectors={"status":"status","shape":"shape","hot":"hot","ring":"ring","wake":"wake","labels":"labels|diagnostics","metrics":"metric"}
    matches="".join(block for block in re.split("(?=pub fn test_)",answers)
                    if re.match("pub fn test_tui_("+selectors[target]+")",block))
    mutant.write_text(prefix+("" if target=="hot" else read("types.lsrk"))+read("reload/"+target+".lsrk").replace(a,b)+read("oracle/"+target+".lsrk")+matches)
    run(laser,"test",mutant,reject=True)
data["rung2"] = dict(tests_per_arm=n,arms=["native O3","ASan/UBSan","Pilot"],
                     wasm=n,vectors=answers.count("if not tui_"),mutations_refused=len(faults))
env["TUI_ABI"]=str(tmp/"tui.rs")
shutil.copyfile("oracle/generated.rs",crate/"examples/generated.rs")
cargo("rustc","--example","generated","--","-Copt-level=3","-L",tmp,"-lstatic=tui")
tot,invalid,refused=map(int,run(Path(env["CARGO_TARGET_DIR"])/"debug/examples/generated").split())
assert tot>=1_000_000 and 0<invalid<tot and 0<refused<tot
data["rung2"].update(generated_per_parser=tot,invalid_utf8=invalid,overlay_errors=refused)
(crate/"examples/generated.rs").unlink()
from integrate import install,count
import audit
audit.start(tmp)
stock=count(cargo("test","--tests","--","--test-threads=1"))
negative=audit.observe(tmp)
expected=audit.instrument(tmp)
install(crate,tmp)
adapted=count(cargo("test","--tests","--","--test-threads=1"))
assert adapted==stock
tests=audit.observe(tmp)
audit.start(tmp)
adapted_answers=cargo("run","--quiet","--example","harvest")
assert adapted_answers+trace==answers,"runtime differential failed"
data["rung3"]["adapter_vectors"]=adapted_answers.count("if not tui_")
data["rung3"]["calls"]=audit.verify(expected,negative,tests,audit.observe(tmp))
data["rung3"]["bypass"]=audit.bypass(tmp,expected,answers[:-len(trace)])
data["rung3"].update(stock=stock,adapter=adapted)
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
print(data["rung1"],data["rung2"])
