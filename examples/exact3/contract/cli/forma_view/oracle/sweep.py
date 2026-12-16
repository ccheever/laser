from pathlib import Path as P
from refusals import refusals
from stage import stage_vendor
import hashlib,os,subprocess,sys,json,shutil,tempfile
# Keep the sweep's per-file dependency list stable across independent changes.
def files(name):
    if name=="temporary":return ['temporary']
    if name in ('dispatch','writer'):return [P(f).stem for f in P('sources.txt').read_text().splitlines()]
    if name=='pairs':return ['writer','pairs','dispatch']
    if name in ('shadow','overrides'):return ['imports','writer','base',name,'dispatch']
    if name=='server':return ['writer','packages','server','dispatch']
    if name=='icons':return ['icon_imports','writer','packages','explain','server','icons','dispatch']
    if name=='base':return ['imports','writer','base','dispatch']
    if name=='reach':return ['imports','writer','packages','base','reach','dispatch']
    if name in ('answers','explain','packages'):return ['writer',name,'dispatch']
    return [P(f).stem for f in P('sources.txt').read_text().splitlines()]
def selected(name):
    ops=dict(shadow=[23],pairs=[24],overrides=[20],icons=[21,22],server=[17,18,19],base=[13,14],reach=[15,16],answers=range(1,5),packages=range(5,11),explain=[11,12],temporary=['temp'])
    lines=P('oracle/vectors.jsonl').read_text().splitlines()+refusals()
    return [line for line in lines if name not in ops or json.loads(line)[0] in ops[name]]
def stage(name):
    parts=files(name)
    src=[]
    for part in parts:
        text=P(part+'.lsrk').read_text()
        if part=='dispatch' and name not in ('writer','dispatch'):
            active={json.loads(row)[0] for row in selected(name)}
            text='\n'.join(line for line in text.splitlines() if not line.startswith('\tif op==') or int(line.split('==')[1].split(':')[0]) in active)
        if part=='writer' and 'packages' not in parts:
            text='\n'.join(line for line in text.splitlines() if not line.startswith(('from "digest','from "codec')))
        src.append(text)
    return '\n'.join(src)
def run(name):
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        stage_vendor(d)
        (d/'view.lsrk').write_text(stage(name))
        (d/'rows.jsonl').write_text('\n'.join(selected(name))+'\n')
        subprocess.run([os.environ['LASER'],'build','view.lsrk','--release','--lean','--target=wasm32','-o','view.wasm'],cwd=d,check=True)
        subprocess.run(['node',P('oracle/wasm.mjs').resolve()],cwd=d,check=True,timeout=5)
def fingerprint(name):
    h=hashlib.sha256()
    for s in [stage(name),*selected(name),os.environ['K_PIN']]:h.update(s.encode())
    for p in [P(__file__),P('oracle/wasm.mjs'),P('oracle/stage.py'),P('oracle/refusals.py'),*sorted(P('vendor').rglob('*.lsrk'))]:
        if p.suffix!='.lsrk' or ('from "'+p.name+'"') in stage(name) or p.name in ['fields.lsrk','pull.lsrk','radix.lsrk']:h.update(p.read_bytes())
    return h.hexdigest()
def sweep(name):
    path=P('oracle/mutations')/(name+'.tsv')
    path.parent.mkdir(exist_ok=True)
    fp=fingerprint(name)
    stamp=path.with_suffix('.sha256')
    if stamp.exists() and stamp.read_text().strip()==fp and path.exists():return
    fast='python3 -B oracle/sweep.py run '+name
    cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2','--run',fast,'--out',str(path.resolve())]
    path.unlink(missing_ok=True)
    p=subprocess.run(cmd)
    if p.returncode not in [0,1] or not path.exists():raise RuntimeError(name)
    assert fp==fingerprint(name) and 'timed out' not in path.read_text() and len(path.read_text().splitlines())>1
    stamp.write_text(fp+'\n')
if __name__=='__main__':
    if sys.argv[1]=='run':run(sys.argv[2])
    else:
        for name in sys.argv[1:]:sweep(name)
