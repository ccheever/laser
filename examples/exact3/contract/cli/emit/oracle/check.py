import gzip, csv, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
rust = Path(os.environ.get('RUST_TREE','.')).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve().parent / 'emit'
work.mkdir(exist_ok=True)
laser = os.environ['LASER']
from join import assemble
from vectors import diagnostics, tests, read, invalid
from native import compare
from integration import stock, suites, counts, diff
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
                if f.endswith('.rlib') and Path(f).name.startswith(('libserde_json-', 'libexact_forma-', 'libcontract_lower-')):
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
    names=['rust','rust_json','rust_with_options','module_rust','typescript','typescript_exporting','emit_invalid']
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
    code+=Path('oracle/protocol.lsrk').read_text()
    code+=''.join(tests(cases))+''.join(invalid(cases))
    for i,row in enumerate(Path('oracle/fields.tsv').read_text().splitlines()):
        s,want=row.split('\t')
        code+=f'''
pub fn test_cli_emit_field_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,64]=fixed_new()
	if cli_emit_name(s: b"{s}", field: true, edit dst: dst.as_mut_slice())!={len(want)}: return false
	return dst.as_slice().eq_at(0,b"{want}")
'''
    (work/'replay.lsrk').write_text(code)
    s=run(2,[laser,'test','replay.lsrk','--json','--pilot-fuel','20000000'])
    arm=json.loads(s)
    assert arm['ok'] and arm['passed']==code.count('pub fn test_cli_') and arm['fuel_exhausted']==0
    assert set(arm['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    report['laser_test']=arm
    shutil.copyfile('oracle/run.rs',work/'run.rs')
    run(2,['rustc','--edition=2024','-Awarnings','run.rs','-L','.','-lstatic=emit','-o','runner'])
    report['native_calls']=compare(work,cases)
    s=run(2,['node',root/'oracle/wasm.js','emit.wasm','combined.jsonl'])
    report['wasm_cases']=int(s.split()[-1])
    assert report['wasm_cases']==len(cases)
    s=run_sweep(work,rust)
    report['name_pairs']=int(s.split()[-1])
    assert report['name_pairs']>=1000000
    report['rungs']['2'].append(dict(command='rustc -O -Awarnings --edition=2024 sweep.rs -L . -lstatic=emit -o sweep && ./sweep',
                                     exit=0, pairs=report['name_pairs']))
    run(2,['rustc','-O',root/'oracle/debug.rs','-o','debug'])
    assert subprocess.check_output([work/'debug'])==Path('escapes.lsrk').read_bytes()

def audit_results():
    jobs=[]
    for f in Path('order').read_text().split():
        if f in ('escapes.lsrk','declarations.lsrk'): continue
        entries=list(csv.DictReader((work/(f+'.tsv')).open(),delimiter='\t'))
        assert len(entries)==2 and all(r['file']==f for r in entries)
        jobs.extend(entries)
    known={tuple(row[:4]) for row in list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:] if row[4]}
    equivalent=[r for r in jobs if r['result']=='SURVIVED' and tuple(r[k] for k in ('file','line','was','became')) in known]
    report['audit']=dict(equivalent=equivalent,command='python3 oracle/audit.py',attempted=len(jobs),
                         refused=sum(r['result']=='refused' for r in jobs),
                         survivors=[r for r in jobs if r['result']!='refused' and r not in equivalent])
    with Path('mutation-results.tsv').open('w') as out:
        writer=csv.DictWriter(out,fieldnames=list(jobs[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(jobs)
    if report['audit']['survivors']: report['failed_steps'].append('mutations')
    report['rungs']['2'].append(dict(command=report['audit']['command'],refused=report['audit']['refused'],
                                    equivalent=len(equivalent),survived=len(report['audit']['survivors'])))

def record_integration():
    results=report['integration']
    report['rungs']['3']=[dict(command=x['command'],exit=x['exit'],passed=x['passed'],failed=x['failed'])
                          for x in [results['stock'],results['adapter']]]
    for name in ('stock','adapter'):
        if results[name]['exit'] or results[name]['missing'] or not results[name]['dependent']:
            report['failed_steps'].append(name)

    for name in ('stock_runtime','adapter_runtime'):
        if results[name]['exit'] or not results[name]['answers'] or results[name]['generated_per_client']<1000000:
            report['failed_steps'].append(name)
    if results['stock_runtime']['answers']!=results['adapter_runtime']['answers']:
        report['failed_steps'].append('runtime count')

def audit_job(env):
    return subprocess.call(['python3','-Bu','oracle/audit.py'],env=env,cwd=root)

def directed_job(env):
    rc=subprocess.call(['python3','-Bu','oracle/directed.py'],env=env,cwd=root)
    return rc

def writer_job():
    command=['./writers','1000000']
    p=subprocess.run(command,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(p.stdout[-1500:])
    return dict(command=' '.join(command),exit=p.returncode,output=p.stdout[-1500:])

def main(mode):
    if mode not in ('check','build','bench','replay','--group'):
        raise SystemExit('usage: ./check.sh [build|bench|replay|--group]')
    fixtures=work.parent/'fixtures'
    fixtures.mkdir(exist_ok=True)
    os.environ['TMPDIR']=str(fixtures)
    code=build()
    if mode=='build': return
    if mode=='bench':
        Path('bench.json').write_text(json.dumps(bench(work,root,rustc),indent=2)+'\n')
        return
    replay(code)
    if mode=='replay': return
    # Two check workers plus the two Cargo jobs. Each gets its own scratch files.
    workers=ThreadPoolExecutor(max_workers=2)
    env=os.environ.copy()
    audit=workers.submit(audit_job,env)
    other=workers.submit(directed_job,env)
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
    os.environ['CARGO_TARGET_DIR']=target
    workers.shutdown(wait=True)
    if audit.result(): report['failed_steps'].append('kmutate')
    else: audit_results()
    if other.result(): report['failed_steps'].append('directed')
    else:
        report['directed']=json.loads((work/'directed.json').read_text())
        report['rungs']['2'].append(dict(command=report['directed']['command'],refused=report['directed']['refused']))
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
