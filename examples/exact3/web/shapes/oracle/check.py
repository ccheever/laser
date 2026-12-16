import sys, os, struct, re, subprocess, json, shutil, platform
from pathlib import Path
from collections import Counter
from results import clean,report
from seeds import mutants,bypass,review_faults,substitutions
from overlay import suites,harvest,edges,boundaries
from combined import combined
from live import check_link,control

work=Path(os.environ['TMPDIR'])
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
refresh=mode=='refresh'
if refresh:mode='check'
vectors=Path('oracle/vectors.tsv')
src=work/'shapes.lsrk'
log={'commands':[]}
def run(*cmd, reject=False, **kw):
    log['commands'].append(clean(' '.join(map(str,cmd))))
    r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kw)
    if bool(r.returncode)!=reject:
        print(r.stdout[-3500:])
        raise RuntimeError(str(cmd[0])+' unexpected status '+str(r.returncode))
    return r.stdout

def declare():
    code=(Path(os.environ['RUST_TREE'])/'web/src/shapes.rs').read_text()
    start=code.index('#[derive(Default)]\npub(crate) struct ViewFunctions')
    part=code[start:code.index('    pub fn constant(',start)]
    part+=code[code.index('    pub fn declare('):code.index('    pub fn declare_named(')]+'}\n'
    (work/'view.rs').write_text(part)
    shutil.copy('oracle/declare.rs',work)
    run('rustc','--edition=2021','-O',work/'declare.rs','-o',work/'declare')
    return run(work/'declare')

def assemble():
    from modules import stage
    stage(work)
    files=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name!='writer.lsrk')
    unit='\n'.join(p.read_text() for p in files)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|record|sum|owner|const) (\w+)',unit)
    assert len(names)==len(set(names)),Counter(names).most_common(2)
    assert not re.search(r'Slice\[i64\]|\bf32\b', unit)
    log['declarations_scanned']=len(names)
    src.write_text(unit)

def literal(b):
    return 'b"'+''.join('\\x%02x'%i for i in b)+'"'

def words(s):
    return literal(b''.join(struct.pack('<I',int(i)) for i in s.split(',') if i))

def replay():
    out=work/'replay.lsrk'
    body=[src.read_text(), Path('oracle/private.lsrk').read_text(), Path('oracle/silent.lsrk').read_text(), Path('oracle/replay.lsrk').read_text()]
    counts=Counter()
    for i,line in enumerate(vectors.read_text().splitlines()):
        op,a,e,t,w,length=line.split('\t')
        assert len(bytes.fromhex(w))==int(length)
        counts[op]+=1
        body.append(f'pub fn test_web_shapes_{i}() -> bool:\n\tfacets fuel\n\treturn web_shapes_case(op: {op}, nums: {words(a)}, ends: {words(e)}, text: {literal(bytes.fromhex(t))}, want: {literal(bytes.fromhex(w))})\n')
    for i,line in enumerate(Path('oracle/refusals.tsv').read_text().splitlines()):
        op,a,e,code,*raw=line.split('\t')
        data=literal(bytes.fromhex(raw[0] if raw else ''))
        body.append(f'pub fn test_web_shapes_refusal_{i}() -> bool:\n\tfacets fuel\n\treturn web_shapes_reject(op: {op}, nums: {words(a)}, ends: {words(e)}, text: {data}, code: {code})\n')
    out.write_text('\n'.join(body))
    result=run(laser,'test',out,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000')
    from test_report import checked
    log['tests']=checked(json.loads(result),out)
    assert log['tests']['ok']
    log['vectors']=counts
    print(result[:450],flush=True)
    return out

def build():
    for target in ['native64','wasm32']:
        args=['--static-lib',work/'libshapes.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'shapes.wasm']
        result=run(laser,'build',src,'--release','--lean',*args)
        print(result[:240])
        a,b=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)',result,re.M).groups())
        log[target]=dict(approved=a,residual=b-a)
    log['wasm_vectors']=int(run('node','oracle/wasm.mjs',work/'shapes.wasm'))

def baked_probe():
    run(sys.executable,'-B','row/linked.py',env=dict(os.environ,PYTHONPATH=str(Path('oracle').resolve())))


assemble()
if mode=='replay':
    replay()
    sys.exit()
log.update(host=platform.platform(),rustc=run('rustc','--version').strip(),compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'])
if mode in ('index','index-bench'):
    from index import compare
    build()
    print('Index vectors:',len(compare(work,run,4096).splitlines()),flush=True)
    if mode=='index-bench':
        from bench import benchmark
        benchmark(work/'index',dict(compiler_pin=log['compiler'],rust_pin=log['exact3'],rustc=log['rustc']),'index128')
    sys.exit()
if mode=='focused':
    build()
    joined=combined(work,run)
    print(joined,flush=True)
    Path('joined.json').write_text(json.dumps(joined,indent=2)+'\n')
    linked=suites(work,False,run)
    Path('focused.json').write_text(json.dumps(linked,indent=2)+'\n')
    baked_probe()
    if not check_link(linked):sys.exit('Missing linked K operations. See focused.json.')
    sys.exit(int(any(r['exit'] or not r.get('passed') for r in linked.values())))
if mode=='joined':
    print(combined(work,run))
    sys.exit()
if mode=='pages':
    from pages import rerun
    rerun(work,run)
    sys.exit()
if mode=='bench':
    declare()
    build()
    shutil.copy('oracle/bench.rs',work)
    shutil.copy('oracle/adapter/bridge.rs',work)
    run('rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=shapes','-o',work/'bench',env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
    from bench import benchmark
    pins=dict(compiler_pin=log['compiler'],rust_pin=log['exact3'],rustc=log['rustc'])
    benchmark(work/'bench',pins)
    from portbench import measure
    measure(work,run,pins)
    sys.exit()
if mode in ('generate','check','dependencies'):
    build()
    (work/'generated.tsv').unlink(missing_ok=True)
if mode not in ('quick','record','generate','capture' ,'check','differential','resume','regenerate','dependencies'):
    raise SystemExit('Use check, differential, replay, capture, joined, focused or bench')
if mode in ('quick','resume','regenerate'):
    log['oracle']=json.loads((work/'capture.json').read_text())
else:
    log['oracle']=suites(work,True,run,generated=mode in ("check","generate","dependencies"))
    (work/'capture.json').write_text(json.dumps(log['oracle']))
assert all(not x['exit'] and x['passed'] for x in log['oracle'].values())
if mode in ('check','generate','dependencies'):
    n,errors=map(int,(work/'generated.tsv').read_text().split())
    log['generated']=dict(seed="5eeda171",finite_seed="5eeda17100000001",per_entry=n,invalid_utf8=errors,entries=['Markdown','HTML','keyed HTML','links','rows','data','hooks','UTF-8','row projection','href scheme','activation','finite argument quote','relative href','plan candidates','literal JSON','column record','group data','property key'])
    assert n>=1000000 and 0<errors<n
    print(log['generated'],flush=True)
    if mode=='generate': sys.exit()
rows,log['observed']=harvest(work)
expected=set(Path('oracle/cases.txt').read_text().splitlines())
assert all(log['observed'][case] for case in expected), expected-log['observed'].keys()
log['calls']=sum(log['observed'].values())
data=declare()+rows+edges(work,run)+boundaries(work,run)
from index import compare
if mode not in ('check','dependencies'): build()
index_count=1000000 if mode in ('check','dependencies') else 4096
data+=compare(work,run,index_count)
log['index_comparisons']=index_count
log['state_checks']=dict(groups=['body intern and runtime','router ancestry','document lookup and insertion','piece flags, CSS and link requests'],
                        per_group=index_count,seed='438ac17b',float_inputs=['scale','indent'],
                        float_cases=['+0','-0','subnormal','+inf','-inf','NaN','random bits'])
actual=''.join(line+'\t'+str(len(bytes.fromhex(line.split('\t')[-1])))+'\n' for line in data.splitlines())
if refresh or mode in ('quick','capture','regenerate','record'): vectors.write_text(actual)
if mode=='record': sys.exit()
if mode=='quick':
    replay()
    sys.exit()
assert actual==vectors.read_text()
if mode=='dependencies':
    # Repeat the generated comparisons and all assigned web cases after a
    # sibling change. Keep the full-suite outcome in its own evidence file.
    import hashlib
    log['joined']=combined(work,run)
    log['joined_source_sha256']=hashlib.sha256((work/'together/webjoined.lsrk').read_bytes()).hexdigest()
    log['assigned']=suites(work,False,run)
    Path('dependencies.json').write_text(json.dumps(log,indent=2)+'\n')
    assert check_link(log['assigned']),log['assigned']
    for i,count in enumerate([9,8]):
        row=log['assigned'][str(i)]
        assert row['exit']==0 and row['passed']==count and not row['failed']
    sys.exit()
build()
replay()
log['wasm_refusals']=len(Path('oracle/refusals.tsv').read_text().splitlines())+1
log['bypass_refused_ops']=bypass(work,run)
log['rust_substitutions_refused']=substitutions(work,run,log['vectors'])
log['audit_factory_faults']=review_faults(work,run,src)
log['mutant_refused_ops']=mutants(work,run,src,log['vectors'])
assert log['bypass_refused_ops']==len(log['vectors'])
log['differential']=True
log['joined']=combined(work,run)
def save():
    Path('evidence.json').write_text(json.dumps(log,indent=2)+'\n')
save()
if mode=='check':
    audit_log=(work/'mutations.log').open('w')
    process=subprocess.Popen([sys.executable,'-B','oracle/audit.py'],stdout=audit_log,stderr=subprocess.STDOUT)
    import hashlib
    focused=suites(work,False,run)
    baked_probe()
    deps=dict(log,assigned=focused,joined_source_sha256=hashlib.sha256((work/'together/webjoined.lsrk').read_bytes()).hexdigest())
    Path('dependencies.json').write_text(json.dumps(deps,indent=2)+'\n')
    log['stock_body_fault']=control(work,run,suites)
    save()
    linked=suites(work,False,run,True)
    log['integration']=linked
    save()
    log['integration']=report(work,linked)
    from gates import matches_stock
    log['integration_passed']=all(not r['exit'] for r in log['integration'].values())
    log['stock_parity']=all(matches_stock(r) for r in log['integration'].values())
    # Independently drop each read event without touching its completions.
    from copy import deepcopy
    web=log['integration']['exact-static-web']
    refused=[]
    for op in web['runtime']['completed']:
        masked=deepcopy(web)
        masked['runtime']['consumed'][op]=0
        if not check_link({'0':masked},full=True):
            refused.append(int(op))
    log['missing_reads_refused']=refused
    state_refused=[]
    for name in ['index','list','piece']:
        for key in ['calls','reads']:
            masked=deepcopy(web)
            masked['runtime'][name+'_'+key]=0
            if not check_link({'0':masked},full=True):
                state_refused.append(name+'_'+key)
    log['state_faults_refused']=state_refused
    save()
    from assigned import selected
    assigned=selected(work,log['compiler'],log['joined'])
    code=process.wait()
    audit_log.close()
    if Path('audit.json').exists():
        log['audit']=json.loads(Path('audit.json').read_text())
        save()
    if code:sys.exit('Mutation audit failed. See mutations.log and audit.json.')
    from gates import require
    require(log,focused,assigned)
