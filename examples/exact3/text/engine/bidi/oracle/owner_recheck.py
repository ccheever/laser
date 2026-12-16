"""Run only the native survivors against the added, independent unit tests."""
import os, subprocess, sys, json
from pathlib import Path

folder=Path(__file__).resolve().parent
tmp=Path(os.environ["TMPDIR"])
direction=[
    ("job.size<total","false"),("job.pure!=0","job.pure==0"),
    ("job.phase>=22","job.phase>22"),("result<0","result<=0"),
    ("job.phase!=23) or index","job.phase==23) or index"),
    ("level>256 or","level>256 and"),("level!=255 or","level!=255 and"),
    ("visual[0]==0","visual[0]!=0"),("visual[1]-1==visual[5]","visual[1]-1!=visual[5]"),
    ("cls>=23","cls>23"),("job.phase!=21 or","job.phase!=21 and"),
    ("line.len or indices","line.len and indices"),
]
css=[
    ("w.pending!=0 or stage","w.pending==0 or stage"),
    ("w.pending!=0 or stage!=2","w.pending!=0 or stage==2"),
    ("if meta.len==2: return te_css_export","if true: return te_css_export"),
    ("while index<visible.len:","while index<=visible.len:"),
    ("meta[2]=as_u32(index==visible.len)\n\t\treturn true","meta[2]=as_u32(index==visible.len)\n\t\treturn false"),
    ("columns.len-1).limit!=size: return false","columns.len-1).limit!=size: return true"),
    ("while word_at<ends.at(segment_at):","while false:"),
    ("kind>3 or byte>m.size","kind>=3 or byte>m.size"),
    ("kind>3 or byte>m.size","kind>3 or byte>=m.size"),
    ("kind>3 or byte>m.size: return false","kind>3 or byte>m.size: return true"),
    ("if stage!=2: return -3","if true: return -3"),
    ("if result==0: stage=5","if result!=0: stage=5"),
    ("if result==0: stage=5","if false: stage=5"),
]
scarce=[("if status==4: job.phase","if false: job.phase")]

def probe(group,routine,run_mutants):
    mode="direction" if group=="scarce" else group
    unit="te_"+mode
    owner={"direction":"TeDirectionOwner","css":"TeCssOwner"}[mode]
    root=tmp/("guard_"+group)
    root.mkdir(exist_ok=True)
    source=(tmp/(unit+".lsrk")).read_text()
    if group=="scarce":
        needle="order: Arena[u32]=arena_new(0)"
        assert source.count(needle)==1
        source=source.replace(needle,"order: Arena[u32]=arena_new(4)")
    results=[]
    for old,new in [("","")]+(routine if run_mutants else []):
        if old: assert source.count(old)==1,old
        (root/(unit+".lsrk")).write_text(source.replace(old,new) if old else source)
        env=dict(os.environ,TMPDIR=str(root))
        def run(*args,check=True):
            return subprocess.run(args,cwd=root,env=env,text=True,stdout=subprocess.PIPE,check=check)
        run(os.environ["LASER"],"build",unit+".lsrk","--owner",owner,"--lean","--dev",
            "--emit-abi",unit,"--static-lib","lib"+unit+".a")
        run("rustc","--edition=2021","--cfg",mode,"--cfg",group,"--test","-L","native=.",
            "-l","static="+unit,folder/"owner_guards.rs","-o","compare")
        args=["./compare"]
        if group=="scarce": args+=["--exact","refused_order"]
        proc=run(*args,check=False)
        print(group,old,new,proc.returncode,flush=True)
        if old:
            assert proc.returncode!=0 and "test result: FAILED" in proc.stdout,proc.stdout
            results.append([old,new])
        else: assert proc.returncode==0 and "0 passed;" not in proc.stdout,proc.stdout
    return results

if __name__=="__main__":
    for name in sys.argv[1:]:
        assert name in ("scarce","direction","css")
        results=probe(name,globals()[name],True)
        (tmp/(name+"-followup.json")).write_text(json.dumps(results))
