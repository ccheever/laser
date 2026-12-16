from source import joined as join_modules
"""Rebuild the reference, generate framed little-endian cases and test the K owner."""
from results import validate
import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

s, target = (Path(os.environ[x]) for x in ('S','CARGO_TARGET_DIR'))
r = Path(os.environ.get('R',s/'unused'))
laser = os.environ['LASER']
bench = sys.argv[1:] == ['bench']
log = []
ev = dict(host=platform.platform(),
          commands=log, rungs={}, passed=False)
def run(*args, cwd=None, reject=False, env=None):
    args = list(map(str,args))
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       text=True, env=env)
    command = ' '.join(args).replace(str(s),'$S').replace(str(r),'$R').replace(str(target),'$TARGET').replace(laser,'$LASER').replace(str(Path.cwd()),'$CRATE')
    log.append(dict(command=command, status=p.returncode))
    if (p.returncode != 0) != reject:
        log[-1]['output'] = p.stdout[-4000:]
        print(p.stdout[-4000:],flush=True)
        raise RuntimeError(command)
    return p.stdout

def parity(path,group=None):
    raw=run(laser,'test',path,'--json','--native-timeout-ms','3600000',reject=group is not None)
    assert log[-1]['status']==int(group is not None)
    log[-1]['parity']=validate(path,raw,group)
    return log[-1]['parity']['tests']

def compiler_pin():
    env='K_PIN' if os.environ.get('K_PIN') else 'LASER_PIN'
    pin=run('printenv',env).strip()
    assert re.fullmatch('[0-9a-f]{40}',pin),pin
    assert not os.environ.get('LASER_PIN') or pin==os.environ['LASER_PIN']
    return pin

def artifacts(deps):
    messages=run('cargo','build','--offline','--locked','--release','--message-format=json-render-diagnostics',
                 *[a for d in deps for a in ('-p','exact-game-'+d)],cwd=r)
    libraries={}
    directories=set()
    for line in messages.splitlines():
        if not line.startswith('{'): continue  # Cargo progress uses stderr.
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact': continue
        for name in obj['filenames']:
            path=Path(name)
            if path.suffix in ('.rlib','.dylib','.so','.dll','.rmeta'):
                directories.add(path.parent)
            if path.suffix=='.rlib':
                libraries[obj['target']['name']]=path
    return libraries,sorted(directories)

def rust():
    ev['rustc']=run('rustc','--version',cwd=r).strip()
    ev['exact3']=run('printenv','EXACT3_PIN').strip()
    assert ev['rustc'].startswith('rustc 1.100.1 '),ev['rustc']
    deps = ['scenario','core','data','render-core','replay','input']
    libraries,directories=artifacts(deps)
    flags=['--edition=2021','-O','-Coverflow-checks=yes']
    for path in directories:
        flags.extend(['-L','dependency='+str(path)])
    for d in deps:
        name='exact_game_'+d.replace('-','_')
        flags.extend(['--extern',f'{name}={libraries[name]}'])
    src = Path('oracle/bench.rs' if bench else 'oracle/vectors.rs').resolve()
    if bench: flags += ['-L',s,'-lstatic=sc']
    run('rustc',*flags,src,'-o',s/'stock',cwd=r)
    if bench:
        result=run('time','-l' if sys.platform=='darwin' else '-v',s/'stock')
        (s/'bench.txt').write_text(result)
        print(result)
        return
    run('rustc',*flags,Path('oracle/cli.rs').resolve(),'-o',s/'stock-cli',cwd=r)
    run('rustc',*flags,Path('oracle/feedback_probe.rs').resolve(),'-o',s/'stock-feedback',cwd=r)
    from scale import measure
    measure(s,r,run,flags,ev)
    from generate import compare
    compare(s,r,run,flags,ev)
    stock=run('cargo','test','--offline','--locked','-p','exact-game-scenario',cwd=r)
    (s/'stock-tests.log').write_text(stock)
    dependent=run('cargo','test','--offline','--locked','-p','exact-game-playtest',cwd=r)
    (s/'stock-playtest.log').write_text(dependent)
    ev['stock_playtest']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',dependent)))
    ev['stock_tests']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',stock)))
    assert ev['stock_tests']>0
    raw=run(s/'stock')
    from workspace import harvest
    raw+=harvest(s,r,run,ev)
    (s/'vectors.txt').write_text(raw)
    ev['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    from cases import cases
    tests=cases(raw,ev)
    print(ev["vectors"],flush=True)
    return tests

def main():
    from base import snapshots
    ev['base']=snapshots()
    ev['laser']=compiler_pin()
    ev['compiler_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    # Resolve native-only imports in the fixed join. Original files stay byte-identical.
    body=join_modules()
    from audit import audit,float_literals
    ev['source_audit']=audit(body)
    float_literals('\n'.join(Path(x).read_text() for x in Path('modules').read_text().split() if not x.startswith('vendor/')))
    # The ABI still requires a single input. Separately compile the full
    # operation join against the original, unmodified record sibling.
    records=Path('types.lsrk').read_text()
    kinds=re.findall(r'^pub record (\w+):',records,re.M)
    assert body.count(records)==1 and kinds
    (s/'types.lsrk').write_text(records)
    (s/'operations.lsrk').write_text('from "types.lsrk" import '+', '.join(kinds)+'\n'+body.replace(records,''))
    run(laser,'check','operations.lsrk',cwd=s)
    src=s/'sc.lsrk'
    src.write_text(body)
    ev['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
    verified={}
    for arch in ['native64','wasm32']:
        stats=json.loads(run(laser,'verify',src,'--lean','--target='+arch,'--json'))
        n=stats['lean_approved_sites']
        verified[arch]=dict(approved=n,residual=stats['lean_total_sites']-n)
    # A compiler transition requires review of a fresh pair of totals.
    # Never silently disable the check because an evidence file is stale.
    baseline=json.loads(Path('lean-baseline.json').read_text())
    assert baseline['laser']==ev['laser'],('review the Lean baseline for this compiler',ev['laser'])
    for arch,counts in verified.items():
        assert counts['residual']<=baseline[arch]['residual'],(arch,counts,baseline[arch])
    ev['lean_baseline']=baseline
    ev['rungs'][1]=verified
    print(verified,flush=True)
    run(laser,'build',src,'--lean','--release','--emit-abi',s/'abi' )
    run('clang','-std=c11','-O3','-ffp-contract=off','-c',s/'abi/sc.c','-o',s/'sc.o')
    run('ar','rcs',s/'libsc.a',s/'sc.o')
    if sys.argv[1:]==['build']:
        run(laser,'build',src,'--target=wasm32','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'sc.wasm')
        return
    if not bench:
        from policy import policy
        policy(s,r,run,ev)
    if not bench:
        from receipts import verify
        ev['sweep_inputs']=verify()
    tests=rust()
    if bench: return
    replay='\n'.join(x.read_text() for x in sorted(Path('oracle').glob('*.lsrk')))
    tests['protocol']=''
    tests['frozen']=''
    tests['payload']=''
    tests['session']=''
    tests['bounds']=''
    tests['audit']=''
    tests['tree']=''
    tests['rows']=''
    tests['space']=''
    tests['runtime']=''
    tests['sources']=''
    tests['pins']=''
    tests['drive_items']=''
    tests['directory']=''
    tests['limits']=''
    suite=s/'suite.lsrk'
    suite.write_text(body+replay+''.join(tests.values()))
    ev['suite_audit']=audit(suite.read_text())
    count=parity(suite)
    print(count,'native tests passed per arm',flush=True)
    run(laser,'build',suite,'--target=wasm32','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'suite.wasm')
    wasm=run('node','oracle/wasm.mjs',s/'suite.wasm')
    assert int(wasm.split()[0])==count
    from paths import observe
    observe(s,run,laser,suite,ev)
    from adapter.overlay import integrated
    integrated(s,r,run,ev)
    ev['rungs'][3]=ev.pop('integration')
    from controls import controls
    assert (s/'vectors.txt').read_bytes()==Path('oracle/vectors.txt').read_bytes()
    named=controls(s/'named')
    killed=list(named['refused'])
    ev['named_mutations']=named
    ev['rungs'][2]=dict(vectors=sum(ev['vectors'].values()),mutations=killed,
                        controls=named["groups"],tests_per_arm=count,wasm=wasm.strip())
    print(wasm.strip(),len(killed),'mutations refused',flush=True)
    assert compiler_pin()==ev['laser']
    assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==ev['compiler_sha256']
    ev['passed']=True
try:
    main()
finally:
    if not sys.argv[1:]: (s/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
