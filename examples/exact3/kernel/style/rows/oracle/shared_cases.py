"""Focus whole declarations from the same API and manifests as the join."""
import hashlib,os,subprocess,sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path("oracle").resolve()))
from focus import focus
here=Path(__file__).parent

def cases(c,body,key):
    fixture=(here/key/"tests.lsrk").read_text()
    original=c.source(["rows/"+key])[:-1]
    code=focus(body,original,fixture)
    assert code.count(original)==1
    return code,fixture,original

def sweep(c,body,key,refresh=False):
    code,fixture,original=cases(c,body,key)
    path=here/(key+".sweep")
    text=(here.parent/(key+".lsrk")).read_text()
    stamp=hashlib.sha256((os.environ['K_PIN']+text+code+fixture).encode()+Path(__file__).read_bytes()).hexdigest()
    if not refresh:
        assert path.read_text().splitlines()[0]==stamp,key
        return
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        stage=tmp/"inputs"
        stage.mkdir()
        (stage/(key+".lsrk")).write_text(text)
        before,after=code.split(original)
        (stage/"before").write_text(before)
        (stage/"after").write_text(after+"\n"+fixture)
        cmd=f"""(cat before; sed 's/^from .* import .*$//' {key}.lsrk; cat after) > test.lsrk && "$LASER" test test.lsrk --json"""
        trial=subprocess.run(["kmutate",key+".lsrk","--root",".","--jobs","2","--max","40","--timeout","120","--run",cmd,"--out",tmp/"log"],cwd=stage)
        assert trial.returncode in (0,1)
        path.write_text(stamp+"\n"+(tmp/"log").read_text())

if __name__=="__main__":
    key=sys.argv.pop()
    import check as c,link
    c.work.mkdir(parents=True,exist_ok=True)
    b=link.production(c,{})
    code,fixture,_=cases(c,b,key)
    p=c.work/(key+"_tests.lsrk")
    p.write_text(code+"\n"+fixture)
    print(p,len(code),flush=True)
    print(c.run(c.laser,"test",p,"--json")[:190],flush=True)
    sweep(c,b,key,True)
