import re, os, subprocess, pathlib
cases = [
    ("0x7f800000)!=0x7f800000","0x7f000000)!=0x7f000000","finite_edge"),
    ("if text[i]==1:", "if text[i]<=1:", "nul_origin"),
    ("write: gh_changed(r:, fields: key)","write: true","write_plan"),
    ("const GH_MAX_AUDIO_SAMPLE_RATE: u32=192000","const GH_MAX_AUDIO_SAMPLE_RATE: u32=192001","audio_limits"),
    ("const GH_MIN_AUDIO_SAMPLE_RATE: u32=8000","const GH_MIN_AUDIO_SAMPLE_RATE: u32=8001","audio_limits"),
    ("const GH_PAUSE_OS_AUDIO: u32=8","const GH_PAUSE_OS_AUDIO: u32=9","audio_limits"),
    ("const GH_PAUSE_INTERRUPTED: u32=4","const GH_PAUSE_INTERRUPTED: u32=5","audio_limits"),
    ("const GH_PAUSE_HIDDEN: u32=2","const GH_PAUSE_HIDDEN: u32=3","audio_limits"),
    ("const GH_PAUSE_WORLD: u32=1","const GH_PAUSE_WORLD: u32=2","audio_limits"),
    ("r.has_fields=false","r.has_fields=true","identity"),
    ("return r.fields^1","return r.fields","identity"),
    ("if m.event>=65: return 65","if m.event>=65: return 0","payload_mode"),
    ("tag: 4, released: false, event: 0","tag: 0, released: false, event: 0","payload_mode"),
    ("live[as_u32(m.event)]=1","live[as_u32(m.event)]=0","slots"),
    ("intensity:, sharpness:","intensity: sharpness, sharpness:","abi"),
    ("suffix: b\" exceeds the record","suffix: b\" exceeds a record","abi"),
    ("GhCounts(admitted: 0","GhCounts(admitted: 1","abi"),
    ("GH_MAX_RECORD_BYTES: u64=65536","GH_MAX_RECORD_BYTES: u64=65537","record_overflow"),
    ("or stage.full or","or false or","latched"),
    ("r.fields!=fields","r.fields==fields","record_once"),
    ("r.sequence+=1","r.sequence+=2","record_limit"),
    ("if r.sequence==18446744073709551615: return 2","if r.sequence==18446744073709551614: return 2","record_overflow"),
    ("b: b\"wake\"): rank=1","b: b\"wake\"): rank=0","marks"),
    ("q[2]=1","q[2]=0","tick_failure"),
    ("q[1]=as_u8(count)","q[1]=0","restored_order"),
    ("q[p+8]=as_u8(tag)","q[p+8]=0","focus_save"),
    ("r.fields=fields","r.fields=0","record_once"),
    ("age*%rate/billion","age/(billion/rate)","periods"),
    ("if i>=limit:", "if i>=limit and tag!=1:", "shared_limit"),
    ("end: 0, admitted: 0, clamped: 0", "end: 0, admitted: as_u32(q[0]), clamped: 0", "waiter"),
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
    parts=re.split(r"(?m)(?=^(?:@export_abi|(?:pub )?fn |(?:pub )?record |const ))",src)
    functions={}
    for part in parts:
        name=re.match(r"(?:pub )?fn (\w+)",part)
        if name:
            functions[name[1]]=part
    selected=set()
    def visit(name):
        if name in selected: return
        selected.add(name)
        for callee in re.findall(r"\b((?:gh|base)_\w+)\(",functions[name]):
            visit(callee)
    visit(root)
    return "".join(part for part in parts if not part.startswith("@") and
        (part not in functions.values() or any(functions[f]==part for f in selected)))
def refuse(src,old,new,test):
    name="test_gh_"+test
    assert src.count(old)==1, old
    pathlib.Path("bad.lsrk").write_text(isolate(src.replace(old,new),"test_gh_"+test))
    p = subprocess.run([os.environ["LASER"],"test","bad.lsrk"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert p.returncode and "FAIL test_gh_"+test in p.stdout, (old,p.stdout)
    print("refused",test,old)

for old,new,test in cases:
    refuse(src,old,new,test)

# These checks rely on entire recorded input sequences.
vectors = pathlib.Path("vectors.lsrk").read_text()
api = pathlib.Path("api.lsrk").read_text()
root = pathlib.Path(__file__).resolve().parents[1]
def replay(path):
    return subprocess.run(["bash", "oracle/sweep.sh", "seeded", str(path.resolve())],
                          cwd=root).returncode
assert replay(pathlib.Path("api.lsrk")) == 0
for old,new in [
    ("for i in 8..<text.len:", "for i in 9..<text.len:"),
    ("if tag==2: limit=", "if tag>=2: limit="),
    ("nx>=-1.0", "nx>-1.0"),
    ("nx<=1.0", "nx<1.0"),
    ("ny>=-1.0", "ny>-1.0"),
    ("ny<=1.0", "ny<1.0"),
    ("depth>=0.0", "depth>0.0"),
    ("depth<=1.0", "depth<1.0"),
    ("gh_finite(v:) and v>=0.0", "v>=0.0"),
    ("pixels[4*i+2]=r","pixels[4*i+2]=0"),
    ("GH_MAX_POST_BYTES: u64=65536","GH_MAX_POST_BYTES: u64=65535"),
    ("if released: q[p+9]=1","if released: q[p+9]=0"),
    ("q[row+9]=1","q[row+9]=0"),
    ("s[slot-1]=time","s[slot-1]=0"),
    ("if pos!=src.len: return GH_INVALID","if pos>src.len: return GH_INVALID"),
    ("return base_validate(s:)==as_u64(s.len)","return true"),
    ("run.pending+=1","run.pending+=0"),
]:
    assert vectors.count(old)==1,old
    bad = pathlib.Path("bad.lsrk")
    bad.write_text(api.replace(old,new))
    status = replay(bad) if old in api else 0
    if status == 0:
        bad.write_text(vectors.replace(old,new))
        p=subprocess.run([os.environ["LASER"],"test","bad.lsrk"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert p.returncode and "FAIL test_gh_vector_" in p.stdout,(old,p.stdout[:500])
    else:
        assert status == 42, (old, status)
    print("refused vector",old)
