"""Replay the committed vectors in wasm for each independent source mutation."""
import csv,os,re,subprocess,sys,shutil
from pathlib import Path

home=Path(__file__).resolve().parents[1]
def definition(text, name):
    return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',text)[0]

def trial():
    # Retain the unchanged definitions referenced by the joined source.
    # The ordinary test and build also check the full module graph.
    vendor=next((home/'vendor/base').glob('*/text.lsrk')).read_text()
    types=(home/'../types.lsrk').read_text()
    body=[definition(types,n) for n in ['WebNeeds','WebControlSource','WebDecision','WebAdmission']]
    body.extend(definition(vendor,n) for n in ['base_scalar','base_validate'])
    codec=(home/'vendor/base/006/json.lsrk').read_text()
    body.extend(definition(codec,n) for n in ['BASE_JSON_HEX','base_escape','base_quote'])
    body.extend(re.sub(r'^from .+? import .+$','',p.read_text(),flags=re.M) for p in sorted(Path('.').glob('*.lsrk')))
    body.append((home/'oracle/private.lsrk').read_text())
    src=Path('probe.lsrk').resolve()
    src.write_text('\n'.join(body))
    wasm=src.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--lean','--release','-o',wasm],
                   check=True,stdout=subprocess.DEVNULL,timeout=60)
    subprocess.run(['node','oracle/wasm.mjs',wasm],cwd=home,check=True,timeout=20)

def audit(work,limit=5):
    root=work/'seeds'
    root.mkdir(exist_ok=True)
    for p in home.glob('*.lsrk'):
        shutil.copyfile(p,root/p.name)
    summary={}
    for p in sorted(root.glob('*.lsrk')):
        out=work/(p.stem+'.tsv')
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$MUTATOR"'
        run=['kmutate',str(p),'--root',str(root),'--max',str(limit),'--seed','1172',
             '--jobs','1','--timeout','100','--out',str(out),'--run',cmd]
        a=subprocess.run(run,env=dict(os.environ,MUTATOR=str(Path(__file__).resolve())),text=True,capture_output=True)
        (work/(p.stem+'.mutation.log')).write_text(a.stdout+a.stderr)
        if a.returncode not in [0,1] or 'unchanged copy passed' not in a.stdout+a.stderr:
            raise RuntimeError((a.stdout+a.stderr)[-1000:])
        with out.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        summary[p.name]=[r for r in rows if r['result']!='refused']
        print(p.name,len(rows),len(summary[p.name]),flush=True)
    return summary

if __name__=='__main__':
    if len(sys.argv)==1: trial()
    else: audit(Path(os.environ['TMPDIR']),int(sys.argv[1]))
