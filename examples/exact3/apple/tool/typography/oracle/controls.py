"""Each focused fault must build and fail a named assertion."""
from pathlib import Path
import subprocess, tempfile
import hashlib, sweeps, providers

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

def check(work,laser,env):
    # Only run the smallest fixed corpus needed for each deliberate change.
    js=Path("oracle/wasm.js").resolve()
    results={}
    provider=providers.providers()
    indices={"sizes":(0,2),"geometry":(2,5),"readback":(5,10),"reference":(10,14),
             "support":(14,16),"probes":(16,20),"runner":(20,22)}
    with tempfile.TemporaryDirectory(dir=work) as folder:
        for name,(start,end) in indices.items():
            source=Path(name+".lsrk").read_text()
            helpers,fast,full,_=sweeps.pieces(name,provider)
            # Include late reply and malformed job checks for the runner.
            tests=(full if name=="runner" else fast).replace("pub fn test_","@export_abi\npub fn test_")
            for label,old,new in [("control","",""),*faults[start:end]]:
                assert old in source,(name,label)
                program=helpers+"\n"+source.replace(old,new,1)+"\n"+tests
                (Path(folder)/"fault.lsrk").write_text(program)
                subprocess.run([laser,"build","fault.lsrk","--dev","--lean","--target=wasm32","-o","tests.wasm"],
                               cwd=folder,env=env,check=True,stdout=subprocess.DEVNULL)
                p=subprocess.run(["node",str(js),str(tests.count("pub fn test_"))],cwd=folder,capture_output=True,text=True)
                if label=="control":
                    assert not p.returncode,(name,p.stderr)
                    continue
                assert p.returncode and "Error: laser_test_at_typography_" in p.stderr,(label,p.stderr)
                results[label]=dict(test=p.stderr.split("Error: laser_test_at_typography_")[1].split()[0],
                    sha256=hashlib.sha256(program.encode()).hexdigest())
    assert len(results)==len(faults)
    print(len(results),"focused faults refused",flush=True)
    return results
