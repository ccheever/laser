import re, os, subprocess, pathlib
cases = [
    ("age*%rate/billion","age/(billion/rate)","periods"),
    ("if i>=limit:", "if i>=limit and tag!=1:", "shared_limit"),
    ("admitted: 0, clamped: 0", "admitted: as_u32(q[0]), clamped: 0", "waiter"),
    ("<=stamp: break", "<stamp: break", "ties"),
    ("run.start=run.end", "run.start=0", "once"),
    ("run.error=failure", "run.error=0", "tick_failure"),
    ("run.end=as_u32(q[1])","run.end=0","restored_order"),
    ("length=4294967294","length=4294967295","focus_save"),
    ("start: run.start","start: 0","pause_and_retry"),
    ("rank=2","rank=1","marks"),
    ("bias: f32=0.5","bias: f32=0.75","session_pixels"),
    ("w<=epsilon","w==epsilon","behind"),
    ("rows[5*i]=a.id","rows[5*i]=0","pan"),
    ("half-ny*half","half+half","project"),
    ("return 0.75","return 0.76","scale"),
    ("value>0.0","value>=0.0","bad_scale"),
    ("return 4-level","return 3-level","scale"),
    ("ceiling>15: return 15","ceiling>15: return 30","pressure"),
    ("request=required|optional","request=required","capabilities"),
    ("GH_HAPTIC_NOTIFY_WARNING: u8=5","GH_HAPTIC_NOTIFY_WARNING: u8=4","capabilities"),
    ("if stamp>=began: return k","if stamp>=began: return 1","stamps_choose_their_tick"),
]
src = pathlib.Path("host.lsrk").read_text()
def isolate(src,root):
    # Compile just the selected test and its transitive callees for each fault.
    parts=re.split(r"(?m)(?=^(?:@export_abi|(?:pub )?fn |record |const ))",src)
    functions={}
    for part in parts:
        name=re.match(r"(?:pub )?fn (\w+)",part)
        if name:
            functions[name[1]]=part
    selected=set()
    def visit(name):
        if name in selected: return
        selected.add(name)
        for callee in re.findall(r"\b(gh_\w+)\(",functions[name]):
            visit(callee)
    visit(root)
    return "".join(part for part in parts if not part.startswith("@") and
        (part not in functions.values() or any(functions[f]==part for f in selected)))
for old,new,test in cases:
    assert src.count(old)==1, old
    pathlib.Path("bad.lsrk").write_text(isolate(src.replace(old,new),"test_gh_"+test))
    p = subprocess.run([os.environ["LASER"],"test","bad.lsrk"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert p.returncode and "FAIL test_gh_"+test in p.stdout, (old,p.stdout)
    print("refused",test)
