import os, json, shlex, sys, shutil, platform, subprocess, hashlib
import re
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR']).resolve()
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
evidence = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
def run(*cmd, reject=False, **kwargs):
    label = shlex.join(list(map(str,cmd)))
    for k in ['LASER','TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(k):
            label = label.replace(str(P(env[k]).resolve()),'$'+k).replace(env[k],'$'+k)
    print(label,flush=True)
    stage['commands'].append(label)
    p = subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kwargs)
    if bool(p.returncode)!=reject:
        print(p.stdout[-5000:])
        raise RuntimeError(label)
    return p.stdout

def harvest():
    tree = work/'reference'
    root = P(env['RUST_TREE'])
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    with (tree/'web/src/styles.rs').open('a') as f:
        f.write('\n#[cfg(test)]\ninclude!("harvest.rs");\n')
    shutil.copyfile('oracle/harvest.rs',tree/'web/src/harvest.rs')
    with (tree/'web/src/harvest.rs').open('a') as f:
        for form in ('FORMS','EOF_FORMS'):
            f.write(re.search(r'(?ms)^const '+form+r':.*?^\];',(root/'web/tests/dimensions.rs').read_text())[0]+'\n')
    with (tree/'web/src/keyframes.rs').open('a') as f:
        f.write('\n#[cfg(test)]\ninclude!("frames.rs");\n')
    shutil.copyfile('oracle/frames.rs',tree/'web/src/frames.rs')
    with (tree/'web/src/styles.rs').open('a') as f:
        f.write('\n#[cfg(test)]\ninclude!("generate.rs");\n')
    shutil.copyfile('oracle/generate.rs',tree/'web/src/generate.rs')
    from bypass import probes,faults,dials,discard
    probes(work,tree,run)
    dials(work,tree)
    env['STYLE_LIB']=str(work)
    log = run('cargo' ,'test','--offline','--locked','-p','exact-static-web','--lib',
              'harvest_styles_vectors',cwd=tree,
              env=dict(env,STYLE_FRAMES=str(work/'frames.jsonl'),STYLE_OPTIONS=str(work/'options.jsonl'),STYLE_VECTORS=str(work/'vectors.jsonl'),STYLE_TABLE=str(work/'table.jsonl')))
    stage['harvest_tests']=re.findall(r'(?m)^test (\S*harvest_styles_vectors\w*) \.\.\. ok$',log)
    observers=('harvest','frames','generate','dials','bypass')
    expected=[name for f in observers for name in re.findall(
        r'(?m)^fn (harvest_styles_vectors\w*)\(',P('oracle',f+'.rs').read_text())]
    assert expected and sorted(t.split('::')[-1] for t in stage['harvest_tests'])==sorted(expected),log[-1000:]
    stage['bypasses_refused']=(work/'refused.txt').read_text().splitlines()
    assert sorted(stage['bypasses_refused'])==sorted(faults)
    stage['keyframe_scale']=json.loads((work/'scale.json').read_text())
    assert [r['names'] for r in stage['keyframe_scale']]==[512,1024,2048,4096,8192]
    discard(work,tree,run)
    stage['discard_refused']='reads_local_inset'
    run('rustc','--edition=2021','-Awarnings','-O','oracle/readers.rs','-L',work,'-lstatic=webstyles','-o',work/'readers',
        env=dict(env,BINDINGS=str(work/'webstyles.rs')))
    stage['readers']={}
    for name in ('lengths','options','frames'):
        result=json.loads(run(work/'readers',name,cwd=work))
        assert result['inputs']==(2200000 if name=='lengths' else 1000000) and result['differences']==0
        stage['readers'][name]=result
        print(name,result,flush=True)
    for name in ('lengths','options','frames'):
        (work/(name+'.bin')).unlink()
    fixture=work/'stock-cases.json'
    log=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib',
            'styles_cases_for_the_browser','--','--include-ignored',cwd=tree,
            env=dict(env,EXACT_STYLES_CASES=str(fixture)))
    assert re.search(r'(?m)^test \S*styles_cases_for_the_browser \.\.\. ok$',log),log[-1000:]
    digest=hashlib.sha256(fixture.read_bytes()).hexdigest()
    stock=P('oracle/stock-cases.sha256')
    if mode=='harvest': stock.write_text(digest+'\n')
    assert digest==stock.read_text().strip()
    stage['stock_browser_sha256']=digest
    for name in ['dials.jsonl','names.jsonl','vectors.jsonl','table.jsonl','options.jsonl','frames.jsonl','styles.jsonl','layout.jsonl','aux.jsonl','lengths.jsonl','fonts.jsonl','controls.jsonl']:
        data = (work/name).read_bytes()
        dest = P('oracle')/name
        if mode=='harvest':
            dest.write_bytes(data)
        assert data==dest.read_bytes(),name
        stage[name]=dict(count=len(data.splitlines()),sha256=hashlib.sha256(data).hexdigest())

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'

def replay():
    lines = [P('oracle/validation.lsrk').read_text(),P('oracle/replay.lsrk').read_text(),P('oracle/private.lsrk').read_text()]
    import struct
    from cases import options,frames,style_cases,length_cases,projections,requests,families,dials
    lines.extend([options(),frames(),style_cases(),length_cases(),projections(),requests(),families(),dials()])
    rows=[]
    for row in (P('oracle/vectors.jsonl').read_text()+P('oracle/seeds.jsonl').read_text()).split('\n')[:-1]:
        tag,s,want=json.loads(row)
        s,want=s.encode(),want.encode()
        rows.append(struct.pack('<BHH',tag,len(s),len(want))+s+want)
    for i in range(0,len(rows),48):
        data=''.join('\\x%02x'%x for x in b''.join(rows[i:i+48]))
        lines.append(f'pub fn test_web_styles_escape_{i}() -> bool:\n\tfacets fuel\n\treturn web_styles_test_batch(b"{data}")')
    return '\n'.join(lines)+'\n'

def stage_source():
    newest = max(p for p in P('../../base/snapshot').iterdir() if p.name.isdigit())
    for file in P('vendor/base').glob('*/*.lsrk'):
        assert file.read_bytes()==(newest/file.name).read_bytes()
        print(file.name,'matches snapshot',newest.name)
        shutil.copyfile(file,work/file.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    from dependencies import support
    support()
    return '\n'.join(P(p).read_text() for p in P('order').read_text().splitlines())

def verify(source):
    src=work/'webstyles.lsrk'
    src.write_text(source)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|record|const|enum) (\w+)',source)
    assert len(names)==len(set(names)) and 'Slice[i64]' not in source
    stage['declarations']=len(names)
    stage['runtime_needles']=len(re.findall(r'\.eq_at\([^,]+,\s*(?!b")\w+',source))
    stage['largest_fixed_count']=max(map(int,re.findall(r'FixedArray\[\w+,\s*(\d+)\]',source)))
    assert 0<stage['largest_fixed_count']<=1048576
    for target in (['wasm32'] if mode=='wasm' else ['native64','wasm32']):
        result=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert result['ok'] and result['lean_certify_ok']
        a=result['lean_approved_sites']
        assert 0<=a<=result['lean_total_sites'] and result['lean_total_sites']>0
        stage[target]=dict(approved=a,residual=result['lean_total_sites']-a)
    if mode!='wasm':
        run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebstyles.a')
    run(laser,'build',src,'--lean','--release','--target=wasm32','-o',work/'webstyles.wasm')

def wasm(binary,count):
    result=json.loads(run('node','oracle/wasm.mjs',work/binary))
    vectors=[json.loads(line) for line in P('oracle/vectors.jsonl').read_text().splitlines()]
    assert vectors and result['calls']==2+sum(1+bool(out) for _,_,out in vectors)
    assert result['tests']==count
    print(binary,result,flush=True)
    return result

def test(source):
    path=work/'replay.lsrk'
    tests=replay()
    path.write_text(source+'\n'+tests)
    count=tests.count('pub fn test_web_')
    assert count>0
    if evidence['rung1']['runtime_needles']:
        assert 'pub fn test_web_styles_runtime_needle()' in tests
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',work/'replay.wasm')
    stage['wasm_replay']=wasm('replay.wasm',count)
    if mode!='k': witnesses(stage,work)
    if mode=='wasm': return
    def native(reject=False):
        result=json.loads(run(laser,'test',path,'--json',reject=reject))
        assert result['test_report_version']==2 and result['entry_errors']==0
        entry,=result['entries']
        assert P(entry['path']).resolve()==path and entry['status']=='complete'
        assert result['arms']==['native-o3','native-asan-ubsan','pilot']
        expected=re.findall(r'(?m)^pub fn (test_web_\w+)\(',tests)
        assert sorted(row['name'] for row in entry['tests'])==sorted(expected)
        assert all(row['status'] in ('passed','failed') for row in entry['tests'])
        assert result['passed']+result['failed']==count
        assert result['ok']==(not reject) and bool(result['failed'])==reject
        return result
    result=native()
    assert result['passed']==count
    stage.update(passed=result['passed'], arms=result['arms'])
    print(result,flush=True)
    if mode=='k': return
    stage['refused']=[]
    for a,b in [('&amp;', '&AMP;'),('context>2','context>3'),('b"@keyframes "','b"@keyframe "'),('kind==1 and id==111','kind==1 and id==112'),('op==5 and after==1','op==4 and after==1'),('restored[mid]==id: return -2','restored[mid]==id: return -1'),('s.len>dst.len-at','s.len>=dst.len-at')]:
        assert source.count(a)==1
        path.write_text(source.replace(a,b)+'\n'+tests)
        native(reject=True)
        stage['refused'].append(a)

def save():
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

def run_integration():
    from integration import integrate
    global stage
    stage=evidence['rung3']=dict(commands=[])
    passed=integrate(work,stage,run,scope=mode=='scoped')
    stage['passed']=passed and mode!='scoped'
    save()
    return passed

from audit import audit,sources,witnesses
if mode=='mutations':
    audit(dict(commands=[]),work,sources())
    sys.exit(0)
if mode not in ('k','wasm','harvest','bench','vectors','check','integrate','scoped'):
    sys.exit('usage: ./check.sh [k|wasm|harvest|bench|vectors|mutations|integrate|scoped]')

stage=evidence['rung1']=dict(commands=[])
if mode!='wasm': evidence['rustc']=run('rustc','--version').strip()
source=stage_source()
evidence['source_sha256']=hashlib.sha256(source.encode()).hexdigest()
verify(source)
if mode=='wasm':
    test(source)
    sys.exit(0)
if mode in ('integrate','scoped'):
    prior=json.loads(P('evidence.json').read_text())
    for key in ('compiler_pin','rust_pin','rustc','source_sha256','host'):
        assert prior[key]==evidence[key], 'run ./check.sh vectors before linking'
    evidence['rung2']=prior['rung2']
    sys.exit(0 if run_integration() else 1)
stage=evidence['rung2']=dict(commands=[])
from bench import compare
if mode in ('check','bench','vectors'):
    stage['generated']=compare(work,mode,run)
    if mode=='bench': sys.exit(0)
    from bench import seed_cases
    extra=seed_cases(work,run)
    assert extra==P('oracle/seeds.jsonl').read_bytes()
    stage['seeds.jsonl']=dict(count=len(extra.splitlines()),sha256=hashlib.sha256(extra).hexdigest())
    stage['wasm']=wasm('webstyles.wasm',0)
if mode=='check':
    from concurrent.futures import ThreadPoolExecutor
    sampled=dict(commands=[])
    pool=ThreadPoolExecutor(max_workers=1)
    pending=pool.submit(audit,sampled,work,sources())
if mode!='k': harvest()
if mode=='harvest': sys.exit(0)
test(source)
if mode=='k': sys.exit(0)
save()
if mode=='check':
    ok=run_integration()
    pending.result()
    pool.shutdown()
    evidence['rung2']['commands'].extend(sampled.pop('commands'))
    evidence['rung2'].update(sampled)
    save()
    sys.exit(0 if ok else 1)
