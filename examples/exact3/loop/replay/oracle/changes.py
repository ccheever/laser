"""Sweep just the new entry files. Each sample uses its own immutable import graph."""
import csv, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
import stage

base=Path('oracle/initial.order').read_text().splitlines()
added=Path('order').read_text().splitlines()[len(base):]
assert Path('order').read_text().splitlines()==base+added
shared=['../types.lsrk','../shared/unit_catalog.lsrk','../shared/tree_digest.lsrk','../schedule/admission.lsrk']

def prior(c):
    # No earlier fragment calls the new entry points. Replay the original
    # dependency set with its own order, scripts, hashes and fixed vectors.
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)/'replay'
        folder.mkdir()
        for name in ['types.lsrk','shared','schedule']:
            (folder.parent/name).symlink_to((c.root.parent/name).resolve())
        for name in base+['oracle','vendor','mutation-survivors.tsv']:
            (folder/name).symlink_to(c.root/name)
        shutil.copy('oracle/initial.order',folder/'order')
        os.chdir(folder)
        try:
            import cache,regressions
            return cache.named(c),regressions.check(c)
        finally:
            os.chdir(c.root)

def test_file(name):
    return Path('oracle/changes')/(Path(name).stem+'.js')

def probe(binary,name):
    pre=Path('oracle/wasm.js').read_text().split('function compare(')[0]
    script=pre+Path('oracle/changes/common.js').read_text()+test_file(name).read_text()
    subprocess.run(['node','-',binary],input=script,text=True,check=True,timeout=60)

def test(name,fast):
    stage.assemble(Path('.'),Path('order').read_text().splitlines())
    subprocess.run([os.environ['LASER'],'build','replay.lsrk','--dev','--lean','--target=wasm32',
                    '-o','sample.wasm'],check=True)
    probe('sample.wasm',name)
    if not fast:
        subprocess.run(['node','oracle/wasm.js','sample.wasm','oracle/vectors.jsonl'],check=True)

def sweep(name):
    deps=base+[name]
    files=deps+['oracle/changes.py','oracle/initial.order','oracle/stage.py','oracle/wasm.js',
                'oracle/changes/common.js',test_file(name),'oracle/vectors.jsonl','oracle/examples.jsonl',
                *sorted(Path('vendor/base').glob('*.lsrk'))]
    version=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    hashes={str(f):hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in files+shared}
    out=test_file(name).with_suffix('.tsv')
    stamp=out.with_suffix('.json')
    info=dict(compiler=version,inputs=hashes)
    if not out.exists() or not stamp.exists() or json.loads(stamp.read_text())!=info:
        with tempfile.TemporaryDirectory() as d:
            for f in files:
                dest=Path(d)/f
                dest.parent.mkdir(exist_ok=True,parents=True)
                shutil.copy(f,dest)
            (Path(d)/'order').write_text('\n'.join(deps)+'\n')
            run='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/changes.py '+name
            args=['kmutate',name,'--root','.', '--fast',run+' fast','--run',run+' full',
                  '--max','8','--jobs','1','--timeout','300','--out',out.resolve()]
            r=subprocess.run(args,cwd=d,env=dict(os.environ,REPLAY_LOOP=str(Path('..').resolve())))
            assert r.returncode in (0,1) and out.exists()
            stamp.write_text(json.dumps(info,indent=2)+'\n')
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert len(rows)==8 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    return rows

if __name__=='__main__':
    if len(sys.argv)>2:
        test(sys.argv[1],sys.argv[2]=='fast')
    else:
        rows=sweep(sys.argv[1])
        print([r for r in rows if r['result']!='refused'])

def verify(c):
    reasons=list(csv.DictReader(open('oracle/changes/equivalent.tsv'),delimiter='\t'))
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    findings={}
    survivors=[]
    for name in added:
        probe(c.stage/'replay.wasm',name)
        rows=sweep(name)
        missed=[key(r) for r in rows if r['result']=='SURVIVED']
        survivors+=missed
        findings[name]=dict(sampled=len(rows),refused=len(rows)-len(missed),equivalent=missed)
    assert sorted(survivors)==sorted(key(r) for r in reasons if r['reason'].strip()),survivors
    return findings
