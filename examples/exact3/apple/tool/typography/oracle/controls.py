"""Each focused fault must build and fail a named assertion."""
from pathlib import Path
import json, subprocess, tempfile, os
import runner, sweep, sizes

faults=[
    ("size key","1069-exponent","1070-exponent"),
    ("distinct sizes","key!=second","key==second"),
    ("inclusive tolerance","delta<=tolerance","delta<tolerance"),
    ("baseline array","errors=errors|64","errors=errors|0"),
    ("pixel identity","errors=errors|128","errors=errors|0"),
    ("strict epsilon","d<0.000001","d<=0.000001"),
    ("kernel tracking","values.read_u64_le(24)","values.read_u64_le(16)"),
    ("tabular width","w>0.0","w>=0.0"),
    ("ink flags","flags[3]==2","flags[3]==1"),
    ("paragraph count","ink!=lines","ink==lines"),
    ("heading","index==12:","index==11:"),
    ("white space","white==3:","white==2:"),
    ("letter units","index<8: kern","index<7: kern"),
    ("dynamic size","fields[10]=19","fields[10]=18"),
    ("stage order","turn%3","turn%2"),
    ("seed acceptance","failures!=0 and matched","failures!=0 or matched"),
    ("source edit","if first: break","if not first: break"),
    ("selection marker","bad custom break","bad custom bake"),
    ("reset marker","poolRemovedView must clear","poolRemovedView must omit"),
    ("probe flags","index<17:","index<16:"),
    ("stop on failed read","operation<=14: next=15","operation<14: next=15"),
    ("child cleanup","if job[2]!=0: next=18","if job[2]==0: next=18"),
]

def check(work,laser,env,passed):
    source=(work/"typography.lsrk").read_text()
    traces=list(map(json.loads,Path("oracle/runner.jsonl").read_text().splitlines()))
    tests=sweep.suite()+"\n"+runner.cases(traces).replace("pub fn test_","@export_abi\npub fn test_")
    tests+="\n"+sizes.cases(list(map(json.loads,Path("oracle/sizes.jsonl").read_text().splitlines()))).replace("pub fn test_","@export_abi\npub fn test_")
    js=Path("oracle/wasm.js").resolve()
    results={}
    with tempfile.TemporaryDirectory(dir=work) as folder:
        for label,old,new in [("control","",""),*faults]:
            assert old in source
            (Path(folder)/"fault.lsrk").write_text(source.replace(old,new,1)+tests)
            subprocess.run([laser,"build","fault.lsrk","--dev","--lean","--target=wasm32","-o","tests.wasm"],
                           cwd=folder,env=env,check=True,stdout=subprocess.DEVNULL)
            p=subprocess.run(["node",str(js),str(tests.count("pub fn test_"))],cwd=folder,capture_output=True,text=True)
            if label=="control":
                assert not p.returncode,p.stderr
                continue
            assert p.returncode and "Error: laser_test_at_typography_" in p.stderr,(label,p.stderr)
            results[label]=p.stderr.split("Error: laser_test_at_typography_")[1].split()[0]
    print(len(results),"focused faults refused",flush=True)
    return results
