"""Capture the upstream style_forms suite using the landed producer probes."""
import os, re, sys, subprocess, struct, json
from pathlib import Path
from run import API, RUST
import workspace as ws

out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
here=Path(__file__).resolve().parent
lengths=API/"lengths/oracle"
tree=API/"tree/oracle/adapter"

def probes():
    return "\n".join((lengths/f).read_text() for f in ["values.lsrk","probe.lsrk","replay.lsrk"])+ "\n"+(tree/"admission.lsrk").read_text().split("@export_abi\npub fn la_tree_project_uses")[0]

def prepare(capture):
    # Isolate the lengths scratch workspace and reuse its wire encoding.
    sys.path.insert(0,str(lengths/"adapter"))
    original=ws.OUT
    tmp=os.environ["TMPDIR"]
    import overlay
    ws.OUT=overlay.out=out/"style"
    ws.OUT.mkdir(exist_ok=True)
    work=overlay.prepare(capture)
    ws.OUT=original
    os.environ["TMPDIR"]=tmp
    src=work/"layout/api/src"
    path=src/"style/admission.rs"
    s=path.read_text()
    wire=(tree/"admission.rs").read_text().split("fn k_class")[0]
    if capture:
        wire=wire.split("    match tree_k::")[0].replace("->Option<LayoutRefusal>","->[u32;27]")+"    d\n}\n"
        s=ws.method(s,"admission",before="let answer=(||{",after="""
        })();
        let d=k_admission(self,text_style,text.map_or(0,|t|t as u32+1));
        let code=match answer {
            None=>0,
            Some(LayoutRefusal::UnsupportedWritingMode)=>1,
            Some(LayoutRefusal::UnlinkedSolver(name))=>3+["text-transform","text-indent","tab-size","line-height",
                "min-content","max-content","fit-content","stretch","content"].iter().position(|&s|s==name).unwrap() as u32,
            _=>unreachable!(),
        };
        let mut request=vec![100];
        request.extend(d);
        crate::lengths_bridge::record(&request,&[code]);
        answer
""")
    else:
        s=ws.method(s,"admission",body="k_admission(self,text_style,text.map_or(0,|t|t as u32+1))")
        wire=wire.replace("tree_k::","lengths_k::")
    path.write_text(s+"\n"+wire)
    assert (work/"layout/api/tests/style_forms.rs").read_bytes()==(RUST/"layout/api/tests/style_forms.rs").read_bytes()
    return work

def suite(capture,flags=""):
    work=prepare(capture)
    log=out/"style.bin"
    env=dict(os.environ,CARGO_TARGET_DIR=str(out/("capture_target" if capture else "style_target")))
    env.pop("CCC_OVERRIDE_OPTIONS",None)
    if capture:
        log.write_bytes(b"")
        env["LENGTHS_TRACE"]=str(log)
    else:
        env["RUSTFLAGS"]=flags.replace("txn_k=","lengths_k=")
    cmd=["cargo","test","--locked","--offline","-p","exact-layout","--test","style_forms","--","--test-threads=1"]
    p=subprocess.run(cmd,cwd=work,env=env,capture_output=True,text=True)
    if p.returncode:
        print(p.stdout[-1400:],p.stderr[-2200:])
        p.check_returncode()
    result=re.search(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored",p.stdout)
    assert result and int(result[1])>0,p.stdout
    return dict(command=" ".join(cmd),passed=int(result[1]))

def vectors(path=out/"style.bin"):
    data=path.read_bytes()
    pos=0
    records=[]
    while pos<len(data):
        n,m,tag=struct.unpack_from("<III",data,pos)
        end=pos+8+4*(n+m)
        assert end<=len(data)
        records.append(data[pos:end])
        pos=end
    return records

def replay(records):
    text=[]
    admissions=0
    for i,r in enumerate(records):
        n,m,tag=struct.unpack_from("<III",r)
        if tag==100:
            admissions+=1
            assert n==28 and m==1
            *inputs,answer=struct.unpack_from("<28I",r,12)
            text.append(f"pub fn test_la_txn_admit_{i}() -> bool:\n\tvar d: FixedArray[u32, 27]=fixed_new()")
            for j,x in enumerate(inputs):
                if x: text.append(f"\td[{j}]={x}")
            text.append(f"\treturn la_tree_project_admission(d.as_slice())=={answer}")
        else:
            lit="".join(f"\\x{b:02x}" for b in r)
            text.append(f'pub fn test_la_txn_style_{i}() -> u32:\n\treturn la_lengths_replay(b"{lit}")')
    return "\n".join(text)+"\n",admissions

def check(code, test, flags):
    capture=suite(True)
    rows=vectors()
    assert (here/"style.bin").read_bytes()==b"".join(rows)
    cases,admissions=replay(sorted(set(rows)))
    result=test(code+"\n"+cases,"style_cases")
    adapted=suite(False,flags)
    assert adapted["passed"]==capture["passed"]
    return dict(captured=len(rows),unique=len(set(rows)),admissions=admissions,
        test=result,stock=capture,adapter=adapted)
