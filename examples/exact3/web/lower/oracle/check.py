import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
rust = Path(env.get('RUST_TREE', '.')).resolve()
evidence = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'],
                host=platform.platform(), failures=[])
stage = evidence['rung1'] = dict(commands=[])


def clean(s):
    s=s.replace(str(Path.cwd().parent),'$WEB')
    for key in ('TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME'):
        if env.get(key):
            s = s.replace(env[key], '$'+key)
    return s


def run(*args, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str,args))))
    stage['commands'].append(label)
    p = subprocess.run(args, text=True, capture_output=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-2000:]+p.stderr[-3000:])
    return p.stdout+p.stderr if args[0]==laser and args[1]=='build' else p.stdout


def build():
    from stage import stage_k
    src=stage_k(work,Path("order").read_text().splitlines())
    for target in ['native64','wasm32']:
        args = ['--emit-abi',work,'--static-lib',work/'libweblower.a'] if target=='native64' else ['--target=wasm32','-o',work/'weblower.wasm']
        log = run(laser,'build',src,'--release','--lean',*args)
        a,n=map(int,re.search(r'(?:LEAN |  )(\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=n-a)
    return src.read_text()


def roster():
    evidence['rustc'] = run('rustc','--version').strip()
    assert evidence['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    log=run('cargo','build','--offline','--locked','-p','exact-plan','--release',
            '--message-format=json','--target-dir',work.parent/'roster',cwd=rust)
    libs=[Path(f) for line in log.splitlines() for f in json.loads(line).get('filenames',[])
          if f.endswith('.rlib')]
    src=work/'roster.rs'
    src.write_text('#[path='+json.dumps(str(rust/'web/src/expr_calls.rs'))+'] mod calls;\n'+Path('oracle/roster.rs').read_text())
    cmd=['rustc','--edition=2021','-O','-Cpanic=abort',src,'-o',work/'roster',
         '--extern','exact_plan='+str(next(f for f in libs if f.name.startswith('libexact_plan')))]
    for d in sorted({f.parent for f in libs}):
        cmd.extend(['-L',d])
    (work/'link.args').write_text('\n'.join(map(str,cmd[7:]))+'\n')
    if mode=='bench':
        cmd+=['--cfg','bench_roster','-L',work,'-lstatic=weblower']
    run(*cmd,env=dict(env,BINDINGS=str(work/'weblower.rs')))
    data=run(work/'roster')
    if mode=='bench':
        print(data,end='')
        Path('oracle/baseline.csv').write_text(data)
        return
    vec=Path('oracle/roster.tsv')
    if mode=='harvest': vec.write_text(data)
    assert data==vec.read_text()
    stage['roster']=len(data.splitlines())


def tests():
    result=[]
    for row in Path('oracle/roster.tsv').read_text().splitlines():
        f,name,check,refusal=row.split()
        b=['false','true'][int(refusal)]
        result.append(f'pub fn test_web_lower_{name}() -> bool:\n\treturn web_call_check({f})=={check} and web_call_can_refuse({f})=={b}\n')
    result.append(Path('oracle/unknown.lsrk').read_text())
    return '\n'.join(result)


def replay(source):
    path=work/'replay.lsrk'
    from replay import replay_vectors
    extra=[p.read_text() for p in sorted(Path('oracle').glob('*_cases.lsrk'))]
    cases='\n'.join([Path("oracle/body_test.lsrk").read_text(),tests(),replay_vectors(),
                     Path("oracle/private.lsrk").read_text(),*extra]).expandtabs(2)
    path.write_text(source+'\n'+cases)
    result=json.loads(run(laser,'test',path,'--json'))
    assert result['ok'] and result['passed']==(source+'\n'+cases).count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'])
    assert result['test_report_version']==2 and result['entry_errors']==0
    entry,=result['entries']
    assert entry['path']==str(path) and entry['status']=='complete'
    assert len(entry['tests'])==result['passed'] and all(t['status']=='passed' for t in entry['tests'])
    assert result['fuel_exhausted']==0 and result['failed']==0
    print({k:v for k,v in result.items() if k!='entries'})
    if mode not in ('k','harvest'):
        from mutations import seed
        seed(work,stage,run,laser,cases)
    stage['wasm']=int(run('node','oracle/wasm.mjs',work/'weblower.wasm'))


try:
    if mode not in ('k','check','seeds','bench','harvest','finite','probe'):
        raise RuntimeError('Unknown check mode '+mode)
    if mode in ('check','probe'):
        from probe import inventory
        inventory()
    source=build()
    stage=evidence['rung2']=dict(commands=[])
    if mode not in ('k','seeds','finite'): roster()
    if mode in ('check','probe'):
        from probe import probe
        evidence['adapter_probe']=probe(work,rust)
    if mode in ('harvest','finite'):
        from fixture import fixture
        evidence['finite']=fixture(work,rust,work,clean,mode=='harvest')
    if mode in ("check","harvest"):
        from verify import verify
        verify(work,rust,stage,run,mode)
        from stress import native, large
        native(work,rust,stage,run)
        if mode=='check': large(work,stage,run)
    if mode not in ('bench','finite','probe'): replay(source)
    if mode=="check": Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if mode=='check':
        from combined import combined
        evidence['combined']=combined(work)
        from integration import integrate
        stage=evidence['rung3']=dict(commands=[])
        failed=integrate(work,rust,stage,clean)
        stage['nonzero_batches']=failed
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        from stock import stock
        from mutate import summary
        control=stock(work,rust,clean)
        Path('oracle/stock.json').write_text(json.dumps(control,indent=2)+'\n')
        evidence['stock']=control
        evidence['stock_web']=stock(work,rust,clean,True)
        Path('oracle/web-stock.json').write_text(json.dumps(evidence['stock_web'],indent=2)+'\n')
        from fixture import fixture
        evidence['finite']=fixture(work,rust,work,clean)
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        evidence['mutation_sweep']=summary(work,True)
        from parity import verify as verify_parity
        evidence['parity']=verify_parity(evidence)
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    if mode in ('k','check','seeds'):
        dest='evidence.json' if mode=='check' else 'oracle/'+mode+'.json'
        Path(dest).write_text(json.dumps(evidence,indent=2)+'\n')
