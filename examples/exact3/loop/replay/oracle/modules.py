"""Replay the Rust observations and ABI boundary checks for each kmutate sample."""
import csv,hashlib,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import stage

support=['oracle/wasm.js','oracle/probes.js','oracle/stage.py','oracle/modules.py',
         'oracle/vectors.jsonl','oracle/examples.jsonl','order']
paths=Path('order').read_text().splitlines()
shared=['../shared/tree_digest.lsrk','../shared/unit_catalog.lsrk',
        '../schedule/admission.lsrk','../types.lsrk']
sample=5

def probe(binary):
    with tempfile.TemporaryDirectory() as d:
        script=Path(d)/'test.js'
        script.write_text(Path('oracle/wasm.js').read_text()+'\n'+Path('oracle/probes.js').read_text())
        result=subprocess.check_output(['node',script,binary,*support[4:6]],text=True,timeout=45)
        counts=list(map(int,result.splitlines()))
        assert counts==[len(Path(s).read_text().splitlines()) for s in support[4:6]]
        return counts

def run():
    files=paths+support+sorted(str(p) for p in Path('vendor/base').glob('*.lsrk'))
    digest=hashlib.sha256(subprocess.check_output([os.environ['LASER'],'--version']))
    for path in files+shared:
        digest.update(hashlib.sha256(Path(path).read_bytes()).digest())
    out=Path('oracle/mutations').resolve()
    out.mkdir(exist_ok=True)
    rows=[]
    with tempfile.TemporaryDirectory() as d:
        for s in files:
            dst=Path(d)/s
            dst.parent.mkdir(exist_ok=True,parents=True)
            shutil.copy(s,dst)
        for path in paths:
            if path=='simulate.lsrk':continue
            dest=out/(path+'.tsv')
            stamp=dest.with_suffix('.sha256')
            if not (dest.exists() and stamp.exists() and stamp.read_text().strip()==digest.hexdigest()):
                cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/modules.py probe'
                p=subprocess.run(['kmutate',path,'--root','.', '--run',cmd,'--max',str(sample),'--jobs','1',
                                  '--timeout','240','--out',dest],cwd=d,env=dict(os.environ,REPLAY_LOOP=str(Path('..').resolve())))
                assert p.returncode in (0,1) and dest.exists(),path
                stamp.write_text(digest.hexdigest()+'\n')
            group=list(csv.DictReader(dest.open(),delimiter='\t'))
            assert len(group)==sample and all(r['result'] in ('refused','SURVIVED') for r in group)
            rows.extend(group)
    return rows

if __name__=='__main__':
    if 'probe' in sys.argv:
        stage.assemble(Path('.'),paths)
        subprocess.run([os.environ['LASER'],'build','replay.lsrk','--dev','--lean',
                        '--target=wasm32','-o','check.wasm'],check=True)
        probe('check.wasm')
    else:
        print(len(run()))
