import json, os, platform, re, resource, shutil, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
root = Path.cwd()
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
work = target / 'component'
if mode == 'fast':
    work = Path(tempfile.mkdtemp(dir=target))
work.mkdir(exist_ok=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
rust = Path(env.get('RUST_TREE','.')).resolve()
info = dict(host=platform.platform(),compiler_pin=env['K_PIN'],exact3_pin=env['EXACT3_PIN'],
            rustc=subprocess.check_output(['rustc','--version'], text=True).strip(),
            rungs={'1':[], '2':[], '3':[]})

def run(*argv,cwd=work,rung=2,fail=False):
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
        assert entry['path']==args[2] and entry['status']=='complete',str(report)[:700]
        names=re.findall(r'^(?:pub )?fn (test_\w+)\(', (work/args[2]).read_text(),re.M)
        assert names and sorted(names)==sorted(t['name'] for t in entry['tests'])
        assert report['passed']+report['failed']==len(names) and not report['fuel_exhausted']
        row.update({key:report[key] for key in ['passed','failed','arms']})
        if fail:
            assert result.returncode==1 and not report['ok'] and report['failed']>0
            return data
        if not report['ok']:
            print(str(report['failures'])[:900])
            raise RuntimeError(command)
        print(args[2],report['passed'],'passed')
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
    if mode=='capture': path.write_text(data)
    assert data==path.read_text(), f'Rust differs from {name}, see {work/name}'

def test(source,name='cases',fail=False):
    (work/(name+'.lsrk')).write_text(source)
    run(laser,'test',name+'.lsrk','--json','--pilot-fuel','200000000',fail=fail)

source=Path('growth.lsrk').read_text()
if mode not in ('fast','bench'):
    compile_test=cargo()
    orig=(rust/'contract/cli/tests/compiled_components.rs').read_text()
    (work/'fixture.rs').write_text(orig[orig.index('fn fixture_source'):orig.index('struct StubData')])
    shutil.copy('oracle/growth.rs',work)
    compile_test('growth',['contract'])
    vector('growth.tsv',run('./growth'))

rows=Path('oracle/growth.tsv').read_text().splitlines()
cases=''
for i,row in enumerate(rows):
    label,a,b,value=row.split('\t')
    cases+=f'pub fn test_cli_component_cases_{label}_{i}() -> bool:\n\treturn cli_component_growth(before: {a}, after: {b})=={value}\n'
if mode=='fast':
    try: test(source+cases)
    finally: shutil.rmtree(work)
    sys.exit()
(work/'component.lsrk').write_text(source)
build=[laser,'build','component.lsrk','--release','--lean']
run(*build,'--static-lib','libcomponent.a','--emit-abi','abi',rung=1)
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
test(source+cases)
test(source.replace('<=350','<350')+cases,'growth_fault',True)
run(*build,'--target=wasm32','--wasm-export','laser_cli_component_growth','-o','component.wasm',rung=1)
info['growth_vectors']=len(rows)
Path('evidence.json').write_text(json.dumps(info,indent=2)+'\n')
