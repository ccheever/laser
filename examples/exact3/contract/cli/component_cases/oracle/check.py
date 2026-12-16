import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

if not __debug__:
    raise RuntimeError("the comparison requires Python assertions")
env = os.environ
root = Path.cwd()
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
work = target / 'component'
assert mode in ('check','capture','replay','bench','differential','costs')
work.mkdir(exist_ok=True)
out=work/'results'
(out/'oracle').mkdir(parents=True,exist_ok=True)
env['TMPDIR'] = str(work)
env['CARGO_TARGET_DIR']=str(target)
env.pop('COMPONENT_PARENT',None)
laser = env['LASER']
needs_rust=mode in ('capture','differential','check')
rust = Path(env['RUST_TREE']).resolve() if needs_rust else root
if needs_rust:
    env['RUST_TREE']=str(rust)
    assert (rust/'contract/cli/Cargo.toml').is_file()
info = dict(host=platform.platform(),compiler_pin=env['K_PIN'],exact3_pin=env['EXACT3_PIN'],
            rustc=subprocess.check_output(['rustc','--version'], text=True).strip(),
            rungs={'1':[], '2':[], '3':[]})

def run(*argv,cwd=work,rung=2,fail=False,suite=False):
    args=list(map(str,argv))
    command=' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$GROUP')
    if rust!=root: command=command.replace(str(rust),'$RUST_TREE')
    result=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE)
    data=result.stdout
    row=dict(command=command,exit=result.returncode)
    info['rungs'][str(rung)].append(row)
    if 'test' in args and args[0]==laser:
        report=json.loads(data)
        entry,=report['entries']
        assert not report['entry_errors'] and entry['path']==args[2] and entry['status']=='complete',str(report)[:700]
        names=re.findall(r'^(?:pub )?fn (test_\w+)\(', (work/args[2]).read_text(),re.M)
        assert names and sorted(names)==sorted(t['name'] for t in entry['tests'])
        assert report['passed']+report['failed']==len(names) and not report['fuel_exhausted']
        row.update({key:report[key] for key in ['passed','failed','arms']})
        if fail:
            assert result.returncode==1 and not report['ok'] and report['failed']>0
            return data
        if not report['ok'] or not all(t['status']=='passed' for t in entry['tests']):
            print(str(report['failures'])[:900])
            raise RuntimeError(command)
        print(args[2],report['passed'],'passed')
    if suite:
        tests=re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',data,re.M)
        row['passed']=sum(status=='ok' for _,status in tests)
        row['failed']=[name for name,status in tests if status=='FAILED']
        assert tests and result.returncode==(101 if row['failed'] else 0)
        if row['failed']: row['output']=data[data.index('failures:'):].replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE')
        print(args[0],row['passed'],'passed,',len(row['failed']),'failed')
        return data
    if result.returncode:
        print(data[-1000:])
        result.check_returncode()
    m=re.search(r'(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)',data)
    if m:
        a,n=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=n-a)
    return data

def cargo():
    data=run('cargo','test','--offline','--locked','-p','contract','--test','compiled_components',
             '--test','it','--no-run','--message-format=json',cwd=rust)
    artifacts=[json.loads(s) for s in data.splitlines() if s.startswith('{')]
    env['EXACT_ROOT']=str(rust)
    for a in artifacts:
        if a.get('executable') and a['target']['name'] in ('it','compiled_components'):
            name=a['target']['name']
            shutil.copy(a['executable'],work/('stock_'+name))
    libs={a['target']['name']:Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith('.rlib')}
    paths={Path(f).parent for a in artifacts for f in a.get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))}
    def compile_test(name,deps,extra=()):
        args=['--edition=2024',name+'.rs','-o',name,*extra]
        for dep in deps: args+=['--extern',dep+'='+str(libs[dep])]
        for path in sorted(paths): args+=['-L','dependency='+str(path)]
        (work/(name+'.args')).write_text('\n'.join(args)+'\n')
        run('rustc','@'+name+'.args')
    return compile_test

def vector(name,data):
    path=root/'oracle'/name
    (work/name).write_text(data)
    if mode=='capture':
        (out/'oracle'/name).write_text(data)
        return
    assert data==path.read_text(), f'Rust differs from {name}, see {work/name}'

def test(source,name='cases',fail=False):
    (work/(name+'.lsrk')).write_text(source)
    run(laser,'test',name+'.lsrk','--json','--pilot-fuel','200000000',fail=fail)

from replay import stage, replay, verify_base
source=stage(root,work)
info['snapshot']=verify_base(root)
if needs_rust:
    import csv
    rows=list(csv.DictReader((root/'coverage.csv').open()))
    assert len(set(r['rust_path'] for r in rows))==len(rows)
    for item in rows:
        assert (rust/item['rust_path']).read_bytes().count(b'\n')==int(item['rust_lines'])
        assert item['kind']=='test' and item['status'] in ('partial','replayed')
    info['coverage']=dict(files=len(rows),lines=sum(int(r['rust_lines']) for r in rows))
    compile_test=cargo()
    orig=(rust/'contract/cli/tests/compiled_components.rs').read_text()
    (work/'fixture.rs').write_text(orig[orig.index('fn fixture_source'):orig.index('struct StubData')])
    shutil.copy('oracle/growth.rs',work)
    compile_test('growth',['contract'])
    vector('growth.tsv',run('./growth'))
    from harvest import harvest
    info["rust_cases"]=harvest(root,rust,work,compile_test,run,mode)
    if mode=='capture':
        print('Generated reference vectors in',out/'oracle')
        sys.exit()

cases=replay(root,info)
(work/'component.lsrk').write_text(source)
build=[laser,'build','component.lsrk','--release','--lean']
run(*build,'--static-lib','libcomponent.a','--emit-abi','abi',rung=1)
header=(work/'abi/component.rs').read_text().splitlines()[0]
revision=re.search(r'laserc \(git ([0-9a-f]+)\)',header).group(1)
assert info['compiler_pin'].startswith(revision)
info['binding_revision']=revision
if mode=='bench':
    for name in ('bench.rs','growth.tsv'): shutil.copy('oracle/'+name,work)
    run('rustc','--edition=2024','-O','bench.rs','-L','.','-l','static=component')
    p=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    samples=p.stdout.read()
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    print(samples+'max_rss_bytes '+str(usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)))
    sys.exit()
if mode!='costs':
    def native(name,*flags):
        shutil.copy(root/'oracle'/(name+'.rs'),work)
        run('rustc','--edition=2024','-O',*flags,name+'.rs','-L','.','-l','static=component')
    native('generated')
    counts=json.loads(run('./generated'))
    info['generated_pairs']=dict(seed=1191,by_route=counts,total=sum(counts))
    print('generated pairs',sum(counts))
    if needs_rust:
        reviewed=(rust/'contract/cli/tests/compiled_components/reviewed.rs').read_text()
        start=reviewed.index('pub fn alias_chain(')
        (work/'alias_source.rs').write_text(reviewed[start:reviewed.index('\n}',start)+2])
        info['alias_overflow']={}
        for checks,debug in [('yes','no'),('no','yes')]:
            native('alias_check','-C','overflow-checks='+checks,'-C','debug-assertions='+debug)
            info['alias_overflow'][checks]=json.loads(run('./alias_check',checks))
        print('alias [success,panic] by overflow setting',info['alias_overflow'])

def wasm(program,body,unit):
    names=re.findall(r'^pub fn (test_\w+)\(',body,re.M)
    assert names
    driver='\n@export_abi\npub fn cli_component_suite() -> u32:\n'
    for i,name in enumerate(names,1): driver+=f'\tif not {name}(): return {i}\n'
    (work/unit).write_text(program+body+driver+'\treturn 0\n')
    run(laser,'build',unit,'--release','--lean','--target=wasm32','--wasm-export','laser_cli_component_suite','-o','component.wasm',rung=1)
    run('node',root/'oracle/wasm.js')
    info['wasm_passed']=info.get('wasm_passed',0)+len(names)

if mode!='costs':
    test(source+cases)
    test(source.replace('<=350','<350')+cases,'growth_fault',True)
    wasm(source,cases,'suite.lsrk')

import costs
program=costs.cases(root)
test(program,'cost_cases')
wasm('',program,'cost_suite.lsrk')
if mode=='costs': sys.exit()

def validate(root):
    import csv
    saved=json.loads((root/'oracle/sweep.json').read_text())
    actual=[]
    for entry in saved.values():
        for row in csv.DictReader(entry['results'],delimiter='\t'):
            if row['result']=='SURVIVED':
                actual.append(tuple(row[k] for k in ('file','line','was','became')))
            else:
                assert row['result']=='refused',row
    ledger=[]
    with (root/'mutation-survivors.tsv').open() as stream:
        for row in csv.DictReader(stream,delimiter='\t'):
            assert row['reason']
            ledger.append(tuple(row[k] for k in ('file','line','was','became')))
    assert sorted(ledger)==sorted(actual),actual

def save():
    (out/'evidence.json').write_text(json.dumps(info,indent=2)+'\n')

save()
if mode=='check':
    from sweep import sweep
    info['mutations']=sweep(root,work)
    validate(root)
    save()
    from integrate import compare,clean
    from record import logs
    stock,adapted=compare()
    info['rungs']['3']=[stock,adapted]
    logs(out,work,[stock,adapted],clean)
    info['new_failures']={k:sorted(set(adapted[k]['failed'])-set(stock[k]['failed'])) for k in ['contract','exact-agent-mcp']}
    save()
    import gzip
    assert gzip.decompress(Path('oracle/costs.jsonl.gz').read_bytes())==(work/'costs.jsonl').read_bytes()
    assert stock['assigned']==adapted['assigned']
    for group in ['contract','exact-agent-mcp']:
        assert stock[group]['inventory']==adapted[group]['inventory'],group
        assert stock[group]['ignored']==adapted[group]['ignored'],group
        assert not set(adapted[group]['failed'])-set(stock[group]['failed']),group
    assert not set(adapted['aborted'])-set(stock['aborted'])
    assert stock['corpus']==adapted['corpus']
    print('Matched the reference corpus with no new suite failures.')
print('Evidence in',out)
