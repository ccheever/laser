import fcntl, gzip, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
rust = Path(os.environ.get('RUST_TREE','.')).resolve()
# Clones sharing Cargo artifacts never share a linker destination.
# A checkout also publishes tracked evidence, so serialize its runs.
target_dir = Path(os.environ['CARGO_TARGET_DIR']).resolve()
key = hashlib.sha256(os.fsencode(root)).hexdigest()[:20]
work = target_dir.parent / ('contract-emit-'+key)
os.environ['EMIT_WORK']=str(work)
if __name__=='__main__':
    if sys.argv[1:]==['work']:
        print(work)
        raise SystemExit(0)
    guard=Path('order').open()
    fcntl.flock(guard,fcntl.LOCK_EX)
    print('emit work',work)
work.mkdir(parents=True,exist_ok=True)
laser = os.environ['LASER']
from join import assemble
from vectors import diagnostics, replay_tests, read
from native import compare
from integration import stock, suites, integration_failures
from capture import harvest
from sweep import run_sweep
from measure import bench
from concurrent.futures import ThreadPoolExecutor

report = dict(host=platform.platform(),failed_steps=[], compiler_pin=os.environ['K_PIN'],
              exact3_pin=(Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
              rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1':[], '2':[], '3':[]})

def run(rung, args, cwd=work):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,text=True)
    s=p.stdout
    line=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$EMIT')
    entry=dict(command=line,exit=p.returncode)
    report['rungs'][str(rung)].append(entry)
    print(line,s[-550:])
    if p.returncode:
        entry['failure']=s[-1800:]
        raise RuntimeError(line)
    return s

def rustc(source,binary,extra=()):
    command=['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json']
    with (work/'cargo.log').open('w') as log:
        subprocess.run(command,cwd=rust,stdout=log,check=True)
    report['rungs']['2'].append(dict(command=' '.join(command),exit=0))
    files=[Path(f) for line in (work/'cargo.log').read_text().splitlines()
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['rustc','--edition=2024','-O','-C','panic=abort','-C','lto=thin','-C','codegen-units=2',source,'-o',work/binary]
    if binary=='bench':
        for line in (work/'cargo.log').read_text().splitlines():
            msg=json.loads(line)
            if msg.get('profile',{}).get('opt_level')=='0': continue
            for f in msg.get('filenames',[]):
                if f.endswith('.rlib') and Path(f).name.startswith(('libserde_json-', 'libexact_forma-', 'libcontract_lower-', 'libcontract_types-', 'libcontract_syntax-')):
                    args.extend(['--extern',msg['target']['name']+'='+f])
    for name in ['contract','exact_plan']:
        lib=next(x for x in files if x.name=='lib'+name+'.rlib' or x.name.startswith('lib'+name+'-'))
        args.extend(['--extern',name+'='+str(lib)])
    for folder in sorted({x.parent for x in files}):
        args.extend(['-L','dependency='+str(folder)])
    args.extend(extra)
    (work/'compile.args').write_text('\n'.join(map(str,args[1:]))+'\n')
    run(2,['rustc','@compile.args'])

def build():
    run(1,['python3','../../../base/refresh.py','vendor/base'],root)
    files=Path('order').read_text().split()
    code=assemble(work,files)
    report['source_sha256']=hashlib.sha256(code.encode()).hexdigest()
    (work/'emit.lsrk').write_text(code)
    s=run(1,[laser,'build','emit.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libemit.a'])
    a,b=map(int,re.search(r'LEAN (\d+)/(\d+)',s).groups())
    report.update(approved=a,residual=b-a)
    names=['rust','rust_json','rust_with_options','module_rust','typescript','typescript_exporting','emit_invalid','emit_driver','emit_batch','emit_overlay','emit_lease','emit_editor']
    exports=sum((['--wasm-export','laser_cli_'+n] for n in names),[])
    run(1,[laser,'build','emit.lsrk','--lean','--release','--target=wasm32',*exports,'-o','emit.wasm'])
    return code

def replay(code):
    data=gzip.decompress(Path('oracle/vectors.jsonl.gz').read_bytes())
    cases=read(data)
    report['harvested']=len(cases)
    cases.extend(diagnostics())
    (work/'combined.jsonl').write_text(''.join(json.dumps(c,ensure_ascii=False)+'\n' for c in cases))
    (work/'pinned.jsonl').write_bytes(data)
    report['vectors']=len(cases)
    report['refusals']=sum(1-ok for _,_,_,ok,_ in cases)
    assert len(cases)>0 and report['refusals']>0
    report['direct_cases']={group:sorted({label.split('::',1)[1] for label,*_ in cases if label.startswith(group+'::')})
                            for group in ('rust_shapes','typescript')}
    report['vector_sha256']=hashlib.sha256(data).hexdigest()
    code+=replay_tests(cases)
    (work/'replay.lsrk').write_text(code)
    s=run(2,[laser,'test','replay.lsrk','--json','--pilot-fuel','20000000'])
    arm=json.loads(s)
    assert arm['ok'] and arm['passed']==code.count('pub fn test_cli_') and arm['fuel_exhausted']==0
    assert set(arm['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert arm['entry_errors']==0 and [(e['path'],e['status']) for e in arm['entries']]==[('replay.lsrk','complete')]
    assert all(t['status']=='passed' for t in arm['entries'][0]['tests'])
    report['laser_test']=arm
    shutil.copyfile('oracle/run.rs',work/'run.rs')
    run(2,['rustc','--edition=2024','-Awarnings','run.rs','-L','.','-lstatic=emit','-o','runner'])
    report['native_calls']=compare(work,cases)
    s=run(2,['node',root/'oracle/wasm.js','emit.wasm','combined.jsonl'])
    report['wasm_cases']=int(s.split()[-1])
    assert report['wasm_cases']==len(cases)
    os.environ['EMIT_BINDINGS']=str(work/'abi/emit.rs')
    run(2,['rustc','--edition=2024','-O','-Awarnings',root/'oracle/driver.rs','-L','.','-lstatic=emit','-o','driver'])
    report['driver_cases']=int(run(2,['./driver','1000000']).split()[-1])
    assert report['driver_cases']>=1000000
    s=run_sweep(work,rust)
    report['name_pairs']=int(s.split()[-1])
    assert report['name_pairs']>=1000000
    report['rungs']['2'].append(dict(command='rustc -O -Awarnings --edition=2024 sweep.rs -L . -lstatic=emit -o sweep && ./sweep',
                                     exit=0, pairs=report['name_pairs']))
    run(2,['rustc','-O',root/'oracle/debug.rs','-o','debug'])
    assert subprocess.check_output([work/'debug'])==Path('escapes.lsrk').read_bytes()

def record_integration():
    results=report['integration']
    report['rungs']['3']=[dict(command=x['command'],exit=x['exit'],passed=x['passed'],failed=x['failed'])
                          for x in [results['stock'],results['adapter']]]
    bad=integration_failures(results)
    report['failed_steps'].extend(bad)
    report['rung3_passed']=not bad and not any(results[n]['exit'] for n in ('stock','adapter'))
    print('paired integration',bad,'common failures',results['common_failures'],'rung 3',report['rung3_passed'])

def writer_job():
    command=['./writers','1000000']
    p=subprocess.run(command,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(p.stdout[-1500:])
    return dict(command=' '.join(command),exit=p.returncode,output=p.stdout[-1500:])

def main(mode):
    if mode not in ('check','build','bench','replay','--group'):
        raise SystemExit('usage: ./check.sh [build|bench|replay|--group]')
    fixtures=work/'fixtures'
    fixtures.mkdir(exist_ok=True)
    os.environ['TMPDIR']=str(fixtures)
    code=build()
    if mode=='build': return
    if mode=='bench':
        Path('bench.json').write_text(json.dumps(bench(work,root,rustc),indent=2)+'\n')
        return
    replay(code)
    if mode=='replay': return
    from mutations import mutations
    workers=ThreadPoolExecutor(max_workers=1)
    env=os.environ.copy()
    os.environ['EMIT_BINDINGS']=str(work/'abi/emit.rs')
    rustc(root/'oracle/writers.rs','writers',['-Awarnings','-L','.','-lstatic=emit'])
    writers=workers.submit(writer_job)
    rustc(root/'oracle/errors.rs','errors')
    answers=run(2,['./errors'])
    assert answers==Path('oracle/errors.tsv').read_text()
    report['rungs']['2'][-1]['diagnostics']=len(answers.splitlines())
    rustc(root/'oracle/fields.rs','fields')
    fields=run(2,['./fields'])
    assert fields==Path('oracle/fields.tsv').read_text()
    report['rungs']['2'][-1]['fields']=len(fields.splitlines())
    target=os.environ['CARGO_TARGET_DIR']
    tree=stock(work,rust)
    path=harvest(work,tree)
    report['rungs']['2'].append(dict(command='cargo test --offline --locked -p contract --test emit_capture -- --test-threads=1',exit=0))
    assert path.read_bytes()==(work/'pinned.jsonl').read_bytes()
    report['rungs']['2'][-1]['matched']=report['harvested']
    tests_dir=tree/'contract/cli/tests'
    for tmp in ('emit_capture.rs','it/capture_typescript.rs','it/capture_rust_shapes.rs','emit_view/view.rs','emit_view/errors.rs'):
        (tests_dir/tmp).unlink()
    if mode=='check':
        report['integration']={}
        suites(work,rust,tree,report['integration'])
        record_integration()
        # Separate dependency probe with the stock writers. The driver
        # owns dispatch only. This is not an emitter integration result.
        run(1,['python3','-B','oracle/driver_cases.py'],root)
        report['driver_probe']=json.loads((work/'driver-cases.json').read_text())
    os.environ['CARGO_TARGET_DIR']=target
    workers.shutdown(wait=True)
    report['audit'],report['directed']=mutations(work,env)
    if report['audit']['survivors']: report['failed_steps'].append('mutations')
    for key in ('audit','directed'):
        result=report[key]
        report['rungs']['2'].append(dict(command=result['command'],refused=result['refused'],cached=result['cached']))
    row=writers.result()
    report['rungs']['2'].append(row)
    n=re.search(r'plans (\d+)',row['output'])
    if row['exit'] or not n or int(n[1])<1000000: report['failed_steps'].append('writer sweep')
    else: report['generated_plans']=int(n[1])

if __name__=='__main__':
    mode=sys.argv[1] if len(sys.argv)>1 else 'check'
    try:
        main(mode)
    except Exception as e:
        report['failed_steps'].append(str(e))
        raise
    finally:
        path=Path('evidence.json') if mode in ('check','--group') else work/(mode+'.json')
        path.write_text(json.dumps(report,indent=2)+'\n')
    raise SystemExit(int(bool(report['failed_steps'])))
