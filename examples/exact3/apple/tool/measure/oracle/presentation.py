"""Replay the test's doubled UIKit inputs, including all nine seeded rules."""
from pathlib import Path
import csv,hashlib,json,os,subprocess,sys,tempfile

def harvest(work,tree):
    from integrate import isolated
    env=isolated(work)
    tool=tree/"apple/tool"
    env["CARGO_MANIFEST_DIR"]=str(tool)
    s=(tool/"tests/launch.rs").read_text()
    case=s[s.index("fn a_session_that_presented_nothing_reports_no_mark()"):]
    result="(case, ran.status.code().unwrap(), said)"
    assert case.count(result)==1
    src=("use std::{fs,path::{Path,PathBuf},process::Command};\n"+
         s[s.index("struct Place("):s.index("/// What the stand-in")]+
         case.replace(result,'println!("{} {} {} {:?}",name,case,ran.status.code().unwrap(),said); '+result)+
         "\nfn main(){a_session_that_presented_nothing_reports_no_mark()}\n")
    (work/"presentation.rs").write_text(src)
    subprocess.run(["rustc","--edition=2021","presentation.rs","-o","presentation"],env=env,cwd=work,check=True)
    data=subprocess.check_output(["./presentation"],env=env,cwd=work,text=True)
    rows=[]
    for line in data.splitlines():
        name,case,status,said=line.split(" ",3)
        rows.append([name,case,int(status),json.loads(said)])
    assert len(rows)==len({(r[0],r[1]) for r in rows})==100
    return "".join(json.dumps(r)+"\n" for r in rows)

def tests():
    import struct
    from cases import b
    def view(label=1,text=1,attached=1,x=0,y=62,w=402,h=21):
        return struct.pack("<BBBIIII",label,text,attached,x,y,w,h)
    hello=view()
    blank=view(text=0)
    cases={"good":blank+hello,"refused":hello,"empty":blank,
           "bare":view(0,0,0,0,0,0,0),"unapplied":hello,
           "detached":blank+view(attached=0),"narrow":view(w=0),
           "flat":view(h=0),"outside":view(y=900),"cut-off":view(y=860)}
    rules="as-written unapplied refused empty bare detached area outside status line".split()
    code=Path("oracle/presentation.lsrk").read_text()
    for i,s in enumerate(Path("oracle/presentation.jsonl").read_text().splitlines()):
        name,case,status,said=json.loads(s)
        args=f"revision: {int(case!='unapplied')},refused: {str(case=='refused').lower()},views: {b(cases[case])},rule: {rules.index(name)}"
        assert status in [0,1] and (not status or not said)
        code+=f"""
@export_abi
pub fn test_presents_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,64]=fixed_new()
	dst[0]=123
	let n=at_measure_presentation({args},edit dst: dst.as_mut_slice())
"""
        if said:
            code+=f"""	if n!={len(said)} or not dst.as_slice().eq_at(0,{b(said)}): return false
	return at_measure_presentation({args},edit dst: dst.as_mut_slice().take_mut({len(said)-1}))== -2
"""
        else:
            code+=f"	return n== {0-status} and dst[0]==123\n"
    # Separate the type check from the bare view's four other failures.
    code+=f"""
@export_abi
pub fn test_presentation_guards() -> bool:
	facets fuel
	if at_measure_presented(revision: 1,refused: false,views: b"",rule: 0): return false
	if at_measure_shows(row: {b(view(label=0))},rule: 0): return false
	if at_measure_shows(row: {b(view(x=1))},rule: 0): return false
	if at_measure_shows(row: {b(view(y=854))},rule: 0): return false
	if at_measure_shows(row: {b(view(x=4294967295))},rule: 0): return false
	return at_measure_shows(row: {b(view(y=853))},rule: 0)
"""
    return code

def replay(stage):
    laser=os.environ["LASER"]
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
        work=Path(temp)
        suite=tests()
        count=suite.count("pub fn test_")
        (work/"suite.lsrk").write_text(suite)
        if stage=="fast":
            subprocess.run([laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"],cwd=work,check=True)
            out=subprocess.check_output(["node",str(Path("oracle/wasm.js").resolve()),str(count)],cwd=work,timeout=5)
            return int(out.split()[0])
        else:
            from check import native
            cmd=[laser,"test","suite.lsrk","--json"]
            r=json.loads(subprocess.check_output(cmd,cwd=work,env=native))
            assert r["ok"] and r["passed"]==count and [(e["path"],e["status"]) for e in r["entries"]]==[("suite.lsrk","complete")]
            return r["passed"]
if __name__=="__main__": print(replay(sys.argv[1]))

def survey(work,version):
    files=["oracle/"+name for name in ("presentation.py","presentation.lsrk","presentation.jsonl","cases.py","check.py","wasm.js")]
    hashes={s:hashlib.sha256(Path(s).read_bytes()).hexdigest() for s in files}
    cmd=["kmutate","oracle/presentation.lsrk","--root",".","--jobs","1","--max","12","--seed","19",
         "--fast","python3 -B oracle/presentation.py fast","--run","python3 -B oracle/presentation.py native"]
    cache=Path("presentation-mutations.json")
    data=dict(inputs=hashes,compiler=version,command=cmd)
    old=json.loads(cache.read_text()) if cache.exists() else {}
    if any(old.get(k)!=v for k,v in data.items()):
        out=work/"presentation.tsv"
        out.unlink(missing_ok=True)
        status=subprocess.run([*cmd,"--out",str(out)]).returncode
        assert status in (0,1)
        with out.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        for r in rows:r.pop("seconds",None)
        old=dict(**data,rows=rows)
        cache.write_text(json.dumps(old,indent=2)+"\n")
    assert len(old["rows"])==12 and all(r["result"]=="refused" for r in old["rows"])
    return len(old["rows"])

def presentation(work,tree,version):
    answers=harvest(work,tree)
    if answers!=Path("oracle/presentation.jsonl").read_text():
        raise RuntimeError("Swift reports changed")
    wasm=replay("fast")
    native=replay("native")
    assert native==wasm==len(answers.splitlines())+1
    return dict(swift=len(answers.splitlines()),native=native,wasm=wasm,mutations=survey(work,version),
                commands=["rustc --edition=2021 presentation.rs -o presentation","./presentation",
                          "python3 -B oracle/presentation.py fast","python3 -B oracle/presentation.py native"])
