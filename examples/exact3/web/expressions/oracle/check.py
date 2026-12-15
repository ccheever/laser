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
    for name in ('LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR'):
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
    shutil.copyfile('oracle/harvest.rs',src/'web_harvest.rs')
    with (src/'expr.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_harvest.rs"] mod web_harvest;\n')
    path=work/'vectors.tsv'
    result=run(two,'cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p',
               'exact-static-web','--lib','web_expressions_harvest',env=dict(env,EXPR_VECTORS=str(path)))
    assert '1 passed' in result
    if mode=='harvest': shutil.copyfile(path,vectors)
    assert path.read_bytes()==vectors.read_bytes()

def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def tests():
    rows=vectors.read_text().splitlines()
    two['vectors']=len(rows)
    for i,row in enumerate(rows):
        kind,tag,data,status,answer=row.split('\t')
        assert kind=='wire'
        args=bytes.fromhex(data)
        yield f"""pub fn test_web_expressions_{i}() -> bool:
    facets fuel
    return web_expressions_replay(flags: {tag}, src: {literal(args[4:])}, error: {status}, expected: {literal(bytes.fromhex(answer))})
""".replace('    ','\t')

def main():
    report['rustc']=run(two,'rustc','--version').strip()
    if mode in ['check','harvest','vectors']: harvest()
    if mode=='harvest': return
    for src in Path('vendor/base/006').glob('*.lsrk'):
        shutil.copyfile(src,work/src.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    source=Path('number_rows.lsrk').read_text()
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
    body='\n'.join([Path('oracle/replay.lsrk').read_text(),*tests()])
    replay=work/'replay.lsrk'
    replay.write_text(source+'\n'+body)
    log=json.loads(run(two,laser,'test',replay,'--json'))
    assert log['ok'] and log['passed']==body.count('pub fn test_web_')
    assert log['arms']==['native-o3','native-asan-ubsan','pilot']
    two.update(passed=log['passed'],arms=log['arms'])
    print(log,flush=True)
    two["wasm"]=json.loads(run(two,"node","oracle/wasm.mjs",work/"expressions.wasm"))
    two['refused']=[]
    for good,bad in [('hits!=1','hits==0'),('flags&3','flags&1'),('$retain(row.value,','$retain(row.other,')]:
        assert source.count(good)==1
        replay.write_text(source.replace(good,bad)+'\n'+body)
        fault=json.loads(run(two,laser,'test',replay,'--json',reject=True))
        assert fault['failed']>0
        two['refused'].append(good)

try:
    main()
except Exception as e:
    report['failure']=str(e)
    raise
finally:
    if mode=='bootstrap':
        report['origin']='Standalone Rust number_rows.rs and events::replace_once with plan flags. Full Cargo verification pending.'
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode in ['vectors','check']: Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
