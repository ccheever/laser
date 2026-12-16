from pathlib import Path
import json,os,subprocess,tempfile,shutil
from assembly import assemble
from stage import stage_process
from edges import digest

def inputs():
    return digest([Path('oracle/late.js'),Path('oracle/late.py')])

def test(work,mutate):
    script=Path('oracle/wasm.js').read_text().split('function compare(')[0]+Path('oracle/late.js').read_text()
    def run(path):
        return subprocess.run(['node','-',path],input=script,text=True,capture_output=True,timeout=30)
    base=run(work/'art.wasm')
    assert base.returncode==0,base.stderr
    if not mutate: return
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        stage_process(folder)
        for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,folder)
        code=Path('products.lsrk').read_text().splitlines(keepends=True)
        assert 'answer==LO_ARTIFACTS_GROW or answer' in code[303]
        code[303]=code[303].replace(' or ',' and ')
        (folder/'artifacts.lsrk').write_text(assemble(Path('products.lsrk'),''.join(code)))
        wasm=folder/'late.wasm'
        subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--target=wasm32','--lean','--dev','-o',wasm],cwd=folder,check=True,stdout=subprocess.DEVNULL)
        p=run(wasm)
        assert p.returncode==1 and 'AssertionError' in p.stderr,p.stderr
        (work/'late.json').write_text(json.dumps(dict(inputs=inputs(),line=304,refused=p.returncode),indent=2)+'\n')

if __name__=='__main__': test(Path(os.environ['CARGO_TARGET_DIR'])/'artifacts',True)
