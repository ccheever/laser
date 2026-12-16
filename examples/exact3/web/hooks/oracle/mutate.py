from hashlib import sha256
from pathlib import Path
import csv,json,os,shutil,subprocess,sys
from join import join

home=Path(__file__).resolve().parents[1]
work=Path(os.environ['TMPDIR'])
def trial():
    here=Path.cwd()
    body=join(here)
    (here/'trial.lsrk').write_text(body+(home/'oracle/private.lsrk').read_text()+(home/'oracle/owner_tests.lsrk').read_text()+(home/'oracle/append_tests.lsrk').read_text())
    wasm=here/'trial.wasm'
    subprocess.run([os.environ['LASER'],'build',here/'trial.lsrk','--release','--target=wasm32','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm],cwd=home,check=True)

def inputs(name):
    paths=['private.lsrk','observed.tsv','vectors.tsv','wasm.mjs']
    if name in ('hooks.lsrk','project.lsrk','publication.lsrk'): paths.append('owner_tests.lsrk')
    if name=='hooks.lsrk': paths.append('append_tests.lsrk')
    return sha256(b''.join((home/'oracle'/p).read_bytes() for p in paths)).hexdigest()

def audit(limit):
    seeds=work/'faults'
    seeds.mkdir(exist_ok=True)
    for path in [*home.glob('*.lsrk'),home/'order']:
        shutil.copyfile(path,seeds/path.name)
    shutil.copytree(home/'vendor',seeds/'vendor',dirs_exist_ok=True)
    saved=json.loads((home/'oracle/sweep.json').read_text())
    summary={}
    for stale in seeds.glob('*.lsrk'):
        if not (home/stale.name).exists(): stale.unlink()
    for path in sorted(seeds.glob('*.lsrk')):
        digest=sha256(path.read_bytes()).hexdigest()
        prior=saved.get(path.name,{})
        if prior.get('inputs')==inputs(path.name) and prior.get('sha256')==digest and prior.get('compiler_pin') and prior.get('tried')==limit:
            summary[path.name]=prior
            print(path.name,'retained',prior['compiler_pin'],flush=True)
            continue
        out=work/(path.stem+'-faults.tsv')
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$MUTATOR"'
        args=['kmutate',str(path),'--root',str(seeds),'--max',str(limit),'--seed','1172','--jobs','1',
              '--timeout','480','--out',str(out),'--run',cmd]
        env=dict(os.environ,HOOK_WEB=str(home.parent),MUTATOR=str(Path(__file__).resolve()))
        p=subprocess.run(args,env=env,text=True,capture_output=True)
        (work/(path.stem+'-faults.log')).write_text(p.stdout+p.stderr)
        assert p.returncode in (0,1) and 'unchanged copy passed' in p.stdout+p.stderr,(p.stdout+p.stderr)[-1000:]
        with out.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        summary[path.name]=dict(inputs=inputs(path.name),compiler_pin=os.environ["K_PIN"],sha256=digest,tried=len(rows),survived=[r for r in rows if r['result']!='refused'])
        print(path.name,summary[path.name],flush=True)
    (work/'faults.json').write_text(json.dumps(summary,indent=2))
    return summary

if __name__=='__main__':
    if len(sys.argv)>1:audit(int(sys.argv[1]))
    else:trial()
