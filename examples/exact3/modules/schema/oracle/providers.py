"""Exercise the standalone provider and the optional complete build join."""
import hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
from replay import join,literal
from provider_reference import reference

root=Path.cwd()
scratch=Path(os.environ['SCHEMA_SCRATCH'])
d=Path.cwd()/'provider-trial' if sys.argv[1:]==['fault'] else scratch/'providers'
d.mkdir(exist_ok=True)
laser=os.environ['LASER']
files=Path('oracle/order').read_text().splitlines()+Path('oracle/provider-order').read_text().splitlines()
body=join(files)
fixtures=Path('oracle/provider-fixtures.jsonl').read_bytes()
records=[json.loads(l) for l in fixtures.splitlines()]
vectors=[json.loads(l) for l in Path('oracle/vectors.jsonl').read_bytes().splitlines()]
ledger=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ.get('EXACT3_PIN'),
            joined_sha256=hashlib.sha256(body.encode()).hexdigest(),
            fixtures_sha256=hashlib.sha256(fixtures).hexdigest(),commands=[])
def row(tag,data):
    return (len(data)+1).to_bytes(4,'little')+bytes([tag])+data

def text(s):
    return row(1,s.encode())

def scan_log(target):
    path='/app/modules/camera-kit/'+['ios','macos'][target]
    def reply(path,kind,entries=b''):
        return row(7,text(path)+row(2,kind.to_bytes(8,'little'))+text('')+row(6,entries))
    return reply(path,8)+reply(path,2)+reply(path,7,row(7,text('Provider.swift')+text('')))+\
           reply(path+'/Provider.swift',1)+reply('/app/modules/Package.resolved',0)

def field(s):
    return f'{len(s):08x}'+s

def pipeline(c):
    request='read:'+field('local/types')+field('/app/modules/types/module.contract')
    src=Path('oracle/provider_pipeline.lsrk').read_text()
    src=src.replace('FIX_PLATFORM',['ios','macos'][c['target']]).replace('FIX_TARGET',str(c['target']))
    src=src.replace('FIX_REQUEST_CODE',str(-3-len(request)))
    for name,v in dict(c,request=request,log=scan_log(c['target'])).items():
        if name in ('target','calls','views'):continue
        data=bytes.fromhex(v) if name in ('schema','frame') else (v.encode() if isinstance(v,str) else v)
        src=src.replace('FIX_'+name.upper()+'_LEN',str(len(data))).replace('FIX_'+name.upper(),literal(data))
    return src.expandtabs(2)

def children(buf):
    p=5
    while p<len(buf):
        end=p+4+int.from_bytes(buf[p:p+4],'little')
        assert p<end<=len(buf)
        yield buf[p:end]
        p=end
    assert p==len(buf)

def filesystem():
    # Replay the same Rust directory completions and framework links through
    # the typed entry points, including all request and refusal prefixes.
    tests=[]
    for i,(job,s,ok,answer) in enumerate(vectors):
        if job not in ('source_files','mac_framework_alias'):continue
        parts=list(children(bytes(s)))
        path=literal(parts[0][5:])
        log=literal(parts[-1][5:])
        if job=='source_files':
            target=int.from_bytes(parts[1][5:],'little')
            call=f'schema_discover(root: {path}, log: {log}, target: schema_target({target}),'
        else:
            call=f'schema_framework_alias(path: {path}, log: {log},'
        want=answer.encode()
        code=len(want) if ok else -3-len(want)
        cap=max(1024,len(s)*3+len(want))
        tests.append(f'''@export_abi
pub fn test_provider_{job}_{i}() -> bool:
  facets no_gc, fuel
  var frame: FixedArray[u8,{cap}]=fixed_new()
  var work: FixedArray[u8,{cap}]=fixed_new()
  var dst: FixedArray[u8,{cap}]=fixed_new()
  let n={call} edit frame: frame.as_mut_slice(), edit work: work.as_mut_slice(), edit dst: dst.as_mut_slice())
  return n == {code} and dst.as_slice().eq_at(0,{literal(want)})
''')
    return '\n'.join(tests)

def stage():
    for file in ['module_schema.lsrk','provider.lsrk']:
        shutil.copyfile('shared/'+file,d/file)
    consumer=Path('oracle/provider_tests.lsrk').read_text()
    receipt=next(v for j,s,ok,v in vectors if j=='materialize' and s[0]==32)
    for name,raw in [('IOS',records[0]['schema']),('MAC',records[1]['schema']),('RECEIPT',receipt)]:
        consumer=consumer.replace('FIXTURE_'+name,literal(bytes.fromhex(raw)))
    (d/'consumer.lsrk').write_text(consumer)
    (d/'library.lsrk').write_text(body)
    tests='\n'.join(map(pipeline,records))+'\n'+filesystem()
    (d/'build_tests.lsrk').write_text(body+'\n'+tests)
    return {'consumer.lsrk':consumer.count('pub fn test_'),'build_tests.lsrk':tests.count('pub fn test_')}

def run(*args,negative=False):
    p=subprocess.run(args,cwd=d,text=True,capture_output=True)
    ledger['commands'].append(' '.join(map(str,args)).replace(laser,'$LASER').replace(str(root),'$SCHEMA_ROOT'))
    if (p.returncode!=0)!=negative:
        raise RuntimeError((p.stderr+p.stdout)[:1800])
    return p.stdout

def test(names):
    r=json.loads(run(laser,'test',*names,'--native-timeout-ms','3600000','--json'))
    assert r['ok'] and r['test_report_version']==2 and r['passed']==sum(names.values()) and not r['entry_errors']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert [entry['path'] for entry in r['entries']]==list(names)
    for entry in r['entries']:
        assert entry['status']=='complete' and len(entry['tests'])==names[entry['path']]
        assert all(t['status']=='passed' for t in entry['tests'])
    print(names,r['arms'],flush=True)
    return r['arms']

def wasm(names):
    for file,count in names.items():
        run(laser,'build',file,'--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576','-o',file+'.wasm')
        assert run('node',root/'oracle/wasm.js',file+'.wasm').strip()==f'Wasm tests {count}'
        print(file,'Wasm',count,flush=True)

def apple_consumer():
    apple=Path('../../apple/tool/packages')
    # The consumer already supplies the schema wire, row and type readers.
    # Join its production order unchanged. Neither lane redefines the other.
    # Use the package owner's projection of the plan reader and At* records.
    # A flat concatenation of order also pulls in unrelated writer bodies.
    projection='import sys; sys.path.insert(0,"oracle"); import graph; sys.stdout.write(graph.standalone())'
    source=subprocess.check_output([sys.executable,'-B','-c',projection],cwd=apple,
        env=dict(os.environ,AT_PACKAGE_ROOT=str(apple.parent.resolve())),text=True).expandtabs(2)
    ledger['commands'].append('apple/tool/packages/oracle/graph.py standalone()')
    ledger['apple_sha256']=hashlib.sha256(source.encode()).hexdigest()
    cases=[]
    for c in records:
        mode=c['target']
        data=literal(bytes.fromhex(c['frame']))
        calls=c['calls'].encode()
        views=c['views'].encode()
        # k::schema_apple_frame is compared byte for byte with this same
        # fixture in both local build tests. No Rust field projection here.
        cases.append(f'''@export_abi
pub fn test_apple_rows_{mode}() -> bool:
  facets fuel
  let s={data}
  var dst: FixedArray[u8,16384]=fixed_new()
  let a=at_packages_adapter(mode: 0, s:, edit dst: dst.as_mut_slice())
  if a!={len(calls)} or not dst.as_slice().eq_at(0,{literal(calls)}): return false
  let v=at_packages_views(mode: 0, s:, edit dst: dst.as_mut_slice())
  if v!={len(views)} or not dst.as_slice().eq_at(0,{literal(views)}): return false
  let n=at_packages_resolve(mode: {mode}, s:, edit dst: dst.as_mut_slice())
  if n<6 or dst[0]!=1 or dst[1]!=1: return false
  var p: u32=2
  for i in 0..<3:
    p+=4+dst.as_slice().read_u32_le(p)
  let path=b"{['ios','macos'][mode]}/Provider.swift"
  if dst.as_slice().read_u32_le(p)!=4+path.len or dst.as_slice().read_u32_le(p+4)!=path.len: return false
  return dst.as_slice().eq_at(p+8,b"{['ios','macos'][mode]}/Provider.swift")
''')
    (d/'apple.lsrk').write_text(source+'\n'+'\n'.join(cases))
    return {'apple.lsrk':len(cases)}

def trial():
    names=stage()
    key=os.environ['SCHEMA_FILE']
    file='consumer.lsrk' if key=='shared/provider.lsrk' else 'build_tests.lsrk'
    p=subprocess.run([laser,'test',file,'--native-timeout-ms','3600000','--json'],
                     cwd=d,text=True,capture_output=True)
    r=json.loads(p.stdout)
    entry,=r['entries']
    assert entry['path']==file and entry['status']=='complete' and not r['entry_errors']
    assert r['passed']+r['failed']==names[file]
    if p.returncode==1 and r['failed']>0:
        with (Path(os.environ['SCHEMA_CACHE'])/'outcomes').open('a') as f:
            print(key,names[file],'failed',r['failed'],file=f)
        sys.exit(1)
    assert p.returncode==0 and r['ok'] and r['passed']==names[file]

def samples():
    extension=Path('oracle/provider-order').read_text().splitlines()
    # The main sweep records its own outcomes. Keep these independent.
    env=dict(os.environ,SCHEMA_SCRATCH=str(d))
    cmd=['./oracle/faults.sh',*extension]
    ledger['commands'].append(' '.join(cmd))
    subprocess.run(cmd,env=env,check=True)
    out=d/'schema-mutations'
    outcomes={l.split()[0]:l.split()[1:] for l in (out/'outcomes').read_text().splitlines()}
    results={}
    for name in extension:
        import csv
        with (out/(name+'.tsv')).open() as f:
            row,=csv.DictReader(f,delimiter='\t')
        count,status,failed=outcomes[name]
        assert row['result']=='refused' and status=='failed' and int(failed)>0
        results[name]=dict(seed=1,line=int(row['line']),old=row['was'],new=row['became'],
                           tests=int(count),failed=int(failed))
    return results

def named_faults():
    # Every altered function has a private name. Only the corresponding
    # copy of the test calls it, so faults cannot mask one another.
    consumer=(d/'consumer.lsrk').read_text().expandtabs(2)
    build=pipeline(records[0])
    def function(source,name):
        start=source.index('pub fn '+name+'(')
        return source[start:].split('\n\n',1)[0]+'\n'
    cases={}
    program=[body]
    for line in Path('oracle/provider-mutations').read_text().splitlines():
        case,name,old,new=line.split('\t')
        test_name='test_local_build_ios' if case=='ios' else 'test_provider_'+case
        test=function(build if case=='ios' else consumer,test_name)
        fn=function(body,name)
        assert fn.count(old)==1 and name+'(' in test and old!=new
        altered='fault_'+name
        key='test_'+altered
        assert key not in cases
        program.append(fn.replace(old,new).replace('pub fn '+name,'fn '+altered))
        program.append(test.replace(name+'(',altered+'(').replace(test_name,key))
        cases[key]=dict(test=test_name,old=old,new=new)
    path='provider_faults.lsrk'
    (d/path).write_text('\n'.join(program))
    r=json.loads(run(laser,'test',path,'--native-timeout-ms','3600000','--json',negative=True))
    entry,=r['entries']
    assert r['test_report_version']==2 and not r['entry_errors'] and entry['status']=='complete'
    assert r['failed']==len(cases) and not r['passed'] and not r['fuel_exhausted']
    assert {t['name'] for t in entry['tests'] if t['status']=='failed'}==cases.keys()
    ledger['named_refusals']=cases
    print('Named provider faults refused',len(cases),flush=True)


def provider_inputs():
    from selection import select
    from sweep import hashes
    # A TOML reader change need not invalidate the provider trials.
    # Follow the complete dependency graph of all public schema entries.
    names=re.findall(r'(?m)^pub fn (schema_\w+)\(',body)
    provider=select(re.sub(r'\bschema_', 'ms_apple_schema_',body),
                    ['apple_'+k for k in names])
    rows=[v for v in vectors if v[0] in ('source_files','mac_framework_alias')
          or v[0]=='materialize' and v[1][0]==32]
    return dict(compiler_pin=os.environ['K_PIN'],
                reachable_sha256=hashlib.sha256(provider.encode()).hexdigest(),
                vectors_sha256=hashlib.sha256(json.dumps(rows).encode()).hexdigest(),
                sources=hashes([f for f in files if f.startswith(('vendor/','shared/'))]),
                harness=hashes(['oracle/'+f for f in ['order','provider-order','provider-mutations',
                    'provider-fixtures.jsonl','provider_tests.lsrk','provider_pipeline.lsrk',
                    'providers.py','replay.py','selection.py','faults.sh']]))


def provider_trials():
    from sweep import stamp
    inputs=provider_inputs()
    path=Path('oracle/provider-trials.json')
    saved=json.loads(path.read_text()) if path.exists() else {}
    reuse=saved.get('inputs')==inputs
    if reuse:
        ledger['named_refusals']=saved['named_refusals']
        ledger['kmutate']=saved['kmutate']
        assert set(ledger['kmutate'])==set(Path('oracle/provider-order').read_text().splitlines())
        assert all(r['failed']>0 for r in ledger['kmutate'].values())
        assert len(ledger['named_refusals'])==len(Path('oracle/provider-mutations').read_text().splitlines())
    else:
        named_faults()
        ledger['kmutate']=samples()
        saved=dict(inputs=inputs,named_refusals=ledger['named_refusals'],kmutate=ledger['kmutate'])
    ledger.update(trials_reused=reuse,trial_inputs_sha256=stamp(inputs))
    (scratch/'provider-trials.json').write_text(json.dumps(saved,indent=2)+'\n')


def verify():
    run(laser,'build','library.lsrk','--target=native64','--release','--lean',
        '--emit-abi','.','--static-lib','libprovider.a')
    run(laser,'build','library.lsrk','--target=wasm32','--release','--lean','-o','library.wasm')
    names=set(re.findall(r'(?m)^pub fn (schema_\w+)\(',body))
    bindings=set(re.findall(r'(?m)^pub fn (schema_\w+)\(',(d/'library.rs').read_text()))
    assert names==bindings and names, names^bindings
    ledger['bindings']=sorted(names)
    for target in ('native64','wasm32'):
        r=json.loads(run(laser,'verify','library.lsrk','--lean','--target='+target,'--json'))
        assert r['ok'] and r['lean_certify_ok']
        n=r['lean_approved_sites']
        ledger[target]=dict(approved=n,residual=r['lean_total_sites']-n)
        print(target,ledger[target],flush=True)

if __name__=='__main__':
    if sys.argv[1:]==['fault']:
        trial()
        sys.exit(0)
    names=stage()
    if sys.argv[1:]==['k']:
        verify()
        (scratch/'provider-k.json').write_text(json.dumps(ledger,indent=2)+'\n')
        sys.exit(0)
    assert not sys.argv[1:]
    ledger['rust_pin']=os.environ['EXACT3_PIN']
    ledger['rustc']=run('rustc','--version').strip()
    assert ledger['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN']
    assert reference(scratch)==fixtures, 'Apple provider fixtures disagree with pinned Rust'
    ledger['commands'].append('cargo run -q --offline --locked -p exact-module-schema --example provider_fixture')
    names.update(apple_consumer())
    ledger['arms']=test(names)
    ledger['passed_per_arm']=names
    wasm(names)
    provider_trials()
    ledger['wasm_passed']=names
    verify()
    (scratch/'provider-evidence.json').write_text(json.dumps(ledger,indent=2)+'\n')
