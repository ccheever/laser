"""Small independent replay for the property cursor and parser requests."""
from pathlib import Path
import hashlib,os,subprocess,tempfile
import run
from focus import focus

here=Path(__file__).resolve().parent
def inputs():
    src=(here.parent/"dispatch.lsrk").read_text()
    fixture=(here/"dispatch_tests.lsrk").read_text()
    body=focus(run.code(),src,fixture)
    return body.split(src),fixture

def sweep(refresh=False):
    parts,fixture=inputs()
    content=(here.parent/"dispatch.lsrk").read_text()
    digest=hashlib.sha256((os.environ['K_PIN']+content.join(parts)+fixture).encode()+Path(__file__).read_bytes()).hexdigest()
    saved=here/"dispatch.sweep"
    if not refresh:
        assert saved.read_text().splitlines()[0]==digest
        return digest
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)
        stage=path/"source"
        stage.mkdir()
        (stage/"dispatch.lsrk").write_text(content)
        (stage/"before").write_text(parts[0])
        (stage/"after").write_text(parts[1]+fixture)
        cmd='cat before dispatch.lsrk after > cases.lsrk && "$LASER" test cases.lsrk --json'
        result=subprocess.run(["kmutate","dispatch.lsrk","--root",".","--jobs","2","--max","40","--run",cmd,"--out",path/"result"],cwd=stage)
        assert result.returncode in (0,1)
        saved.write_text(digest+"\n"+(path/"result").read_text())
if __name__=="__main__":
    sweep(True)
