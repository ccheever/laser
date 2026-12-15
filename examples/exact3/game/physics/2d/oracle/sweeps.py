"""Drive the environment-selected Rust sweep input generators on both test binaries."""
from pathlib import Path
import csv,hashlib,json,os,re,subprocess,sys,tempfile
from results import summary

def replay(target,game,out):
    root=target/'debug/build/exact-game-physics-2d'
    binary,=[p for p in root.glob('*/out/exact_game_physics_2d-*') if p.is_file() and os.access(p,os.X_OK)]
    out.mkdir(parents=True,exist_ok=True)
    source=(game/'physics/2d/tests/unit/tunnels.rs').read_text()
    assert 'for i in 0..size * 4 {' in source
    families={key:4*int(n) for key,n in re.findall(r'\("([a-z]+)", \w+_case, (\d+)\)',source)}
    assert len(families)==10
    with (game/'physics/core/tests/sweep/families.csv').open() as f:
        banks={r['family']:(r['set'],int(r['cases'])) for r in csv.DictReader(f) if r['tier']=='2'}
    assert families=={k:n for k,(kind,n) in banks.items() if kind=='seeded'}
    env={k:v for k,v in os.environ.items() if not k.startswith('SWEEP_')}
    def drive(name,keys,*filters,**options):
        path=out/(name+'.log')
        with path.open('w') as f:
            p=subprocess.run([binary,'--ignored','--show-output','--test-threads=1',*filters],
                cwd=game/'physics/2d',env=dict(env,SWEEP_CASES=','.join(map(str,keys)),**options),
                stdout=f,stderr=subprocess.STDOUT)
        print(name,len(keys),p.returncode,flush=True)
    for family,size in families.items():
        args=['tunnel_tests::generated_sweeps','--exact']
        with tempfile.TemporaryDirectory(dir=out) as folder:
            drive(family+'_capture',[0,size-1],*args,SWEEP_FAMILY=family,SWEEP_RECORD=folder)
            files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(Path(folder).iterdir())}
            (out/(family+'.json')).write_text(json.dumps(files))
        drive(family,range(size),*args,SWEEP_FAMILY=family)
    for family,(kind,size) in banks.items():
        if kind=='seeded':continue
        prefix='sweep_families::' if family=='chain_regions' else 'sweep_families::generated::'
        for div in ([1,64] if kind=='grid' else [1]):
            drive(family+'_'+str(div),range(size),prefix+family,'--exact',
                  SWEEP_FAMILY=family,SWEEP_DIVISIONS=str(div))
    (out/'banks.json').write_text(json.dumps(banks))
    (out/'sizes.json').write_text(json.dumps(families))

def compare(folder):
    a,b=[folder/name for name in ['reference','adapter']]
    sizes=json.loads((a/'sizes.json').read_text())
    assert sizes==json.loads((b/'sizes.json').read_text())
    banks=json.loads((a/'banks.json').read_text())
    assert banks==json.loads((b/'banks.json').read_text())
    result={'command':'python3 oracle/sweeps.py TARGET GAME OUT (stock and adapted)',
            'banks':banks,'indices':'each family 0..cases','grid_divisions':[1,64],'other_divisions':[1],
            'capture_indices':'first and last in each tunnel family','captures':{}}
    for key,size in sizes.items():
        files,other=[json.loads((path/(key+'.json')).read_text()) for path in (a,b)]
        expected={f'{i}-1.{ext}' for i in [0,size-1] for ext in ['bin','geo']}
        equal=files==other and set(files)==expected
        result['captures'][key]={'same':equal,'reference':files}
        if not equal:result['captures'][key]['adapter']=other
    keys=[*sizes,*(k+'_capture' for k in sizes)]
    for family,(kind,size) in banks.items():
        if kind!='seeded':
            keys.extend(family+'_'+str(div) for div in ([1,64] if kind=='grid' else [1]))
    def logs(path):
        parts=[(path/(key+'.log')).read_text() for key in keys]
        assert all('running 1 test\n' in part for part in parts)
        return ''.join(parts)
    left,right=logs(a),logs(b)
    result['runs']=summary(left,right)
    result['different_logs']=[]
    for key in keys:
        def output(path):
            text=(path/(key+'.log')).read_text()
            text=re.sub(r'finished in [0-9.]+s','finished',text)
            return re.sub(r'\(\d+\) panicked','panicked',text)
        if output(a)!=output(b):result['different_logs'].append(key)
    result['product_law_lines']=len(re.findall(r'^product-law ',left,re.M))
    return result

if __name__=='__main__':replay(*map(Path,sys.argv[1:]))
