"""Run stock and adapted Rust side by side. Compare each framed result."""
import json,os,re,subprocess,sys,tempfile
from pathlib import Path
group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
from run import run,scratch
from integrate import flags_for

def build(arm):
    root=scratch/arm
    path=root/"text/engine/src/lines/hyphen.rs"
    original=path.read_bytes()
    try:
        path.write_bytes(original+b"\n"+(group/"oracle/generated.rs").read_bytes())
        env=dict(os.environ,**(flags_for(True) if arm!="stock" else {}))
        log=run("cargo","test","--locked","--offline","--release","-p","exact-text","--lib",
                "--no-run","--message-format=json",cwd=root,env=env)
        paths=[r["executable"] for r in map(json.loads,(line for line in log.splitlines() if line.startswith('{'))) if r.get("executable")]
        assert len(paths)==1
        return paths[0]
    finally: path.write_bytes(original)

def compare(count):
    paths=[build(a) for a in ["stock","integrated"]]
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        pipe=Path(tmp)/"answers"
        os.mkfifo(pipe,0o600)
        children=[]
        try:
            for path,arm in zip(paths,("stock","integrated")):
                children.append(subprocess.Popen([path,"selection_generated","--nocapture"],cwd=scratch,
                    env=dict(os.environ,TE_PIPE=str(pipe),TE_ARM=arm,TE_COUNT=str(count)),
                    stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True))
            logs=[p.communicate(timeout=3600)[0] for p in children]
        finally:
            for p in children:
                if p.poll() is None:
                    p.kill()
                    p.wait()
    matches=[]
    for p,log in zip(children,logs):
        if p.returncode: print(log[-1500:])
        matches.append(re.findall(r"TE_GENERATED (\d+) (\d+) (\d+)",log))
    assert all(p.returncode==0 for p in children) and matches[0]==matches[1]
    (cases,lines,polls),=matches[1]
    assert int(cases)==count
    return dict(cases=int(cases),lines=int(lines),balance_polls=int(polls),seed="49cebfde714c081b")

if __name__=="__main__": print(compare(int(sys.argv[1])))
