import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = Path('oracle/vectors.tsv')
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
one = report['rung1'] = dict(commands=[])
two = report['rung2'] = dict(commands=[])

def run(stage, *cmd, reject=False, **options):
    label = shlex.join(list(map(str,cmd)))
    for name in ('EXPR_HARVEST','LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR'):
        if env.get(name): label=label.replace(env[name],'$'+name)
    stage['commands'].append(label)
    print(label,flush=True)
    p = subprocess.run(cmd,text=True,capture_output=True,**options)
    if bool(p.returncode)!=reject:
        raise RuntimeError(p.stdout[-2500:]+p.stderr[-3500:])
    return p.stdout

def tree_copy():
    tree = work/'reference'
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    return tree

def harvest():
    tree=tree_copy()
    src=tree/'web/src'
    from inject import inject
    inject(src)
    path=work/'vectors.tsv'
    result=run(two,'cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p',
               'exact-static-web','--lib','web_expressions_harvest',env=dict(env,EXPR_VECTORS=str(path)))
    assert '1 passed' in result
    if mode=='harvest': shutil.copyfile(path,vectors)
    assert path.read_bytes()==vectors.read_bytes()

from vectors import tests
from join import join

def main():
    report['rustc']=run(two,'rustc','--version').strip()
    if mode in ['combined','check']:
        from combined import combined
        combined(work,report.setdefault('joined',dict(commands=['./check.sh combined'])))
        if mode=='combined': return
    if mode=='focused':
        return run(two,'python3','-B','oracle/quick.py','focused')
    if mode=='collect':
        previous=json.loads((work/'replay.json').read_text())
        assert previous['compiler_pin']==env['K_PIN'] and previous['rust_pin']==env['EXACT3_PIN']
        report.update(previous)
        assert 'failure' not in previous
        report['joined']=json.loads((work/'combined.json').read_text())
        trace=json.loads(Path('oracle/calls.json').read_text())
        report['focused']=dict(command=trace['command'],passed=trace['passed'],
                               direct=len(trace['observed']),trace='oracle/calls.json',
                               constant='The retained-row hourly fixture reads the identical JS constant from number_rows.lsrk.')

        from audit import summarize
        from join import files
        stage=report.setdefault('mutations',dict(commands=['./check.sh mutate']))
        count=summarize(work,files,stage)
        report['rung3']=json.loads((work/'integrated.json').read_text())
        report['rung3']['note']='Partial forwarding. Original crate run interrupted for disk usage. Earlier batches precede the lower merge. Relinked results use the updated archive.'
        report['rung3']['routes_initial']=dict(passed=83,failed=8,ignored=21,output='oracle/failures/routes-initial.txt')
        report['rung3']['matched_stock']={}
        for label in ['library','web00','web04','dependent','relinked_library','relinked_dependent']:
            result=report['rung3'].get(label,{})
            if not result.get('output'): continue
            data=Path(result['output']).read_text()
            control='stock-exact-'+('web-routes-check' if label.endswith('dependent') else 'static-web')+'.txt'
            stock=Path('../oracle/failures',control).read_text()
            names=re.findall(r'(?m)^test (.+) \.\.\. FAILED$',data)
            report['rung3']['matched_stock'][label]=dict(control=control,observed=len(names),
                missing=[name for name in names if f'test {name} ... FAILED' not in stock])
        if count: raise RuntimeError(f'{count} unreviewed mutation survivors')
        return
    if mode in ['turn','check','harvest','vectors','replay']:
        from turn import turns
        turns(work,run,two,mode in ['turn','harvest'])
    if mode=='turn': return
    if mode=='mutate':
        from audit import sweep
        from join import files
        return sweep(work,sys.argv[2:] or files)
    if mode=='relink':
        from integration import integrate
        return integrate(work,run,json.loads((work/'integrated.json').read_text()),relink=True)
    if mode=='batches':
        from integration import integrate
        return integrate(work,run,json.loads((work/'integrated.json').read_text()),True)
    if mode=='replay':
        path=work/'verified.tsv'
        output=run(two,env['EXPR_HARVEST'],'web_expressions_harvest',env=dict(env,EXPR_VECTORS=str(path)))
        assert '1 passed' in output and path.read_bytes()==vectors.read_bytes()
        two['oracle']='Rust test binary from oracle/quick.py using Cargo --offline --locked test dependencies'
    if mode=='integrate':
        tree_copy()
        from integration import integrate
        return integrate(work,run,report.setdefault('rung3',dict(commands=[])))
    if mode in ['check','harvest','vectors']: harvest()
    if mode=='harvest': return
    assert mode in ['check','k','fast','bench','vectors','replay']
    source=join(work)
    path=work/'expressions.lsrk'
    path.write_text(source)
    for target in ['native64','wasm32']:
        log=json.loads(run(one,laser,'verify',path,'--target='+target,'--lean','--json'))
        assert log['ok'] and log['lean_certify_ok']
        n=log['lean_approved_sites']
        one[target]=dict(approved=n,residual=log['lean_total_sites']-n)
    run(one,laser,'build',path,'--release','--lean','--emit-abi',work,'--static-lib',work/'libexpressions.a')
    run(one,laser,'build',path,'--release','--lean','--target=wasm32','-o',work/'expressions.wasm')
    if mode=='bench':
        from bench import benchmark
        return benchmark(run,two,work)
    body='\n'.join([Path('oracle/replay.lsrk').read_text(),*tests(two)])
    replay=work/'replay.lsrk'
    replay.write_text(source+'\n'+body)
    log=json.loads(run(two,laser,'test',replay,'--json'))
    assert log['ok'] and log['passed']==body.count('pub fn test_web_')
    assert log['arms']==['native-o3','native-asan-ubsan','pilot']
    two.update(passed=log['passed'],arms=log['arms'])
    print(log,flush=True)
    two["wasm"]=json.loads(run(two,"node","oracle/wasm.mjs",work/"expressions.wasm"))
    if mode in ['fast','k','replay']: return
    from audit import sweep, summarize
    from join import files
    stage=report.setdefault('mutations',dict(commands=['./check.sh mutate']))
    sweep(work,files)
    count=summarize(work,files,stage)
    if mode=='check':
        from integration import integrate
        integrate(work,run,report.setdefault('rung3',dict(commands=[])))
    if count: raise RuntimeError(f'{count} unreviewed mutation survivors')

try:
    main()
except Exception as e:
    report['failure']=str(e)
    raise
finally:
    if mode=='replay': (work/'replay.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode in ['vectors','check','collect']: Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
