"""Only reuse seeded faults. Always rebuild, re-observe Rust and run positive cases."""
import hashlib,json,os,re,runpy,shutil,subprocess,sys
from pathlib import Path
import spec
from slots import providers

files=providers+["oracle/fast.py","oracle/audit.py","check.sh","../vendor/base/007/digest.lsrk","../oracle/group.py","../oracle/test_report.py","oracle/spec.py",
    "oracle/reference.rs","oracle/trace.rs","oracle/replay.lsrk","oracle/vectors",
    "oracle/view.py","oracle/view.lsrk","oracle/selectors","oracle/view.rs",
    "oracle/slots.py","oracle/slots.lsrk","oracle/slot_bounds.rs",
    "oracle/slot_controls.py","oracle/surface_slots-mutations.tsv"]

def digest(result):
    inputs={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in files}
    data=[os.environ['K_PIN'],os.environ['EXACT3_PIN'],inputs,result]
    return hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest()

def current():
    cache=json.loads(Path("oracle/seeded.json").read_text())
    if digest(cache["result"])==cache["sha256"]:
        return cache

def positive(cache):
    # group.py has a single hook for the lane's additional seeded faults.
    # Leave generate(), the full test and both oracle runs enabled.
    result=cache["result"]
    assert all(result["refused"][a+" -> "+b]>0 for a,b in spec.faults)
    assert len(result["refused"])==len(spec.faults)+10
    spec.faults=[]
    runpy.run_path("../oracle/group.py",run_name="__main__")
    p=Path("evidence.json")
    e=json.loads(p.read_text())
    def run(cmd,cwd=Path(".")):
        output=subprocess.check_output(cmd,cwd=cwd,text=True,stderr=subprocess.STDOUT)
        command=" ".join(cmd).replace(os.environ["LASER"],"$LASER")
        if cwd!=Path("."): command=f"cd $TMPDIR/{cwd.name} && "+command
        e["commands"].append(dict(command=command,exit=0))
        return output
    # view-* exits after its Rust comparison and three-arm replay.
    work=Path(os.environ["TMPDIR"])/"view"
    log=run(["python3","oracle/view.py","view-compare"])
    print(log,flush=True)
    passed=int(re.search(r"selectors (\d+)",log)[1])
    output=run([os.environ["LASER"],"build","gm_view.lsrk","--release","--lean",
                "--emit-abi","abi","--static-lib","libview.a"],work)
    a,t=map(int,re.search(r"LEAN (\d+)/(\d+)",output).groups())
    e["rung1"]["view_graph"]=dict(approved=a,residual=t-a)
    e["rung2"]["vectors"]["selectors"]=len(Path("oracle/selectors").read_text().splitlines())
    e["rung2"]["passed"]+=passed
    e["rung2"]["refused"]=result["refused"]
    e["rung2"]["first_refusal"]=result["first_refusal"]
    e["rung2"]["seeded_cache"]=cache["sha256"]
    p.write_text(json.dumps(e,indent=2)+"\n")

def bounds(cache):
    work=Path(os.environ["TMPDIR"])/"slots"
    shutil.copyfile("oracle/slot_bounds.rs",work/"slot_bounds.rs")
    commands=[]
    for args in [["rustc","--edition=2024","-O","slot_bounds.rs","-L",".","-lstatic=slots","-o","bounds"],["./bounds"]]:
        output=subprocess.check_output(args,cwd=work,text=True)
        commands.append(dict(command="cd $TMPDIR/slots && "+" ".join(args),exit=0))
    result=cache["result"]["slot_controls"]
    assert result["probes"]==output.splitlines()
    print(result["probes"],flush=True)
    p=Path("evidence.json")
    e=json.loads(p.read_text())
    e["rung2"]["slot_controls"]=dict(result,commands=commands,cached=cache["sha256"])
    p.write_text(json.dumps(e,indent=2)+"\n")

if __name__=="__main__":
    cache=current()
    if sys.argv[1]=="check":
        if cache: positive(cache)
        else:
            subprocess.run(["python3","../oracle/group.py","check"],check=True)
            subprocess.run(["python3","oracle/view.py","check"],check=True)
    elif sys.argv[1]=="bounds":
        if cache: bounds(cache)
        else: subprocess.run(["python3","oracle/slot_controls.py"],check=True)
    else: raise ValueError(sys.argv)
