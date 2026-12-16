import entries, jni, source, fixtures, native, integrate, wasm, mutations, vendor
from concurrent.futures import ThreadPoolExecutor
import json, os, platform, subprocess, sys, re, hashlib
from pathlib import Path

out = Path(os.environ['TMPDIR'])
tree = Path(os.environ.get('RUST_TREE', '.'))
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
e = dict(ok=False, host=platform.platform())
def run(*args, cwd=out, **kw):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True,**kw)
    if p.returncode:
        print(p.stdout[:1600],p.stdout[-600:])
        p.check_returncode()
    return p.stdout

def rust(unwind=False):
    log = run('cargo','build',*([] if unwind else ['--release']),'--offline','--locked','-p','exact-text-android','-p','exact-text','--message-format=json',cwd=tree)
    libs = {d['target']['name']:Path(f) for d in map(json.loads,log.splitlines())
            if d['reason']=='compiler-artifact' for f in d['filenames'] if f.endswith('.rlib')}
    return ['rustc','--edition=2024','-O','-Cpanic=unwind' if unwind else '-Cpanic=abort',*[f'-Ldependency={p.parent}' for p in libs.values()],
            *[f'--extern={n}={libs[n]}' for n in ('exact_text_android','exact_layout','exact_text')]]

def harvest():
    run(*rust(),Path('oracle/make.rs').resolve(),'-o','make')
    data=run(out/'make')
    path=Path('oracle/clusters.jsonl')
    if mode=='harvest': (out/path.name).write_text(data)
    assert path.read_text()==data

def suite():
    code=''
    for n,row in enumerate(Path('oracle/clusters.jsonl').read_text().splitlines()):
        rtl,v,w=json.loads(row)
        code+=f'\npub fn test_ta_cluster_{n}() -> bool:\n\tvar g: FixedArray[u32, {max(1,len(v))}]=fixed_new()\n'
        for i,x in enumerate(v): code+=f'\tg[{i}]={x}\n'
        code+=f'\tlet n=ta_monotone(edit glyphs: g.as_mut_slice().take_mut({len(v)}), rtl: {str(rtl).lower()})\n'
        code+=f'\treturn n=={len(v)}'+''.join(f' and g[{i}]=={x}' for i,x in enumerate(w))+'\n'
    return code

def test(code):
    src=out/'replay.lsrk'
    src.write_text(code)
    r=json.loads(run(laser,'test',src,'--pilot-fuel','200000000','--native-timeout-ms','3600000','--json'))
    assert r['ok'] and r['passed'] and r['entry_errors']==0 and len(r['entries'])==1
    assert r['entries'][0]['path']==str(src) and not r['failed'] and not r['fuel_exhausted']
    assert all(t['status']=='passed' for t in r['entries'][0]['tests'])
    assert r['entries'][0]['status']=='complete' and len(r['entries'][0]['tests'])==r['passed']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return {k:r[k] for k in ('arms','passed','failed')}

def main():
    if mode=='pages': print(wasm.build(out,laser,False)); return
    if mode=='page-replay': print(test(source.page_checks(source.native_owner())+fixtures.sessions()+source.join('oracle/recovery'))); return
    if mode=='recover': print(test(source.checks(source.owner())+fixtures.sessions()+source.join('oracle/recovery'))); return
    if mode=='jni-replay': print(test(jni.replay())); return
    if mode=='jni' and all((out/file).exists() for file in ['libandroid.a','libowned.a','owned.rs','android.rs']):
        print(jni.build(out,laser,run))
        print(test(jni.replay()))
        print(jni.comparison(tree,out,run,rust(),10000))
        return
    if mode not in ('check','build','bench','harvest','codec','replay','jni','entries'):
        raise SystemExit('usage: check.sh [build|bench|replay|codec|wasm|harvest|jni|jni-replay|entries|recover|pages|page-replay]')
    src=source.portable()
    if mode=='codec': print(test(source.private(src)+source.join('session').split('\n\tfn step(')[0]+suite()+fixtures.replay())); return
    if mode=='replay': print(test(source.page_checks(source.native_owner())+suite()+fixtures.replay()+fixtures.sessions()+source.join('oracle/recovery oracle/seams'))); return
    path=out/'android.lsrk'
    path.write_text(src)
    e['rung1']={'commands':['laser verify android.lsrk --lean --json','laser build android.lsrk --release --lean --emit-abi . --static-lib libandroid.a']}
    v=json.loads(run(laser,'verify',path,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    a,t=v['lean_approved_sites'],v['lean_total_sites']
    e['rung1'].update(approved=a,residual=t-a)
    run(laser,'build',path,'--release','--lean','--emit-abi',out,'--static-lib',out/'libandroid.a')
    owned=out/'owned.lsrk'
    owned.write_text(source.native_owner())
    run(laser,'build',owned,'--owner','TaSession','--release','--lean','--emit-abi',out,'--static-lib',out/'libowned.a')
    v=json.loads(run(laser,'verify',owned,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    a,t=v['lean_approved_sites'],v['lean_total_sites']
    e['rung1']['owner']=dict(approved=a,residual=t-a)
    e['rung1']['commands']+=['laser verify owned.lsrk --lean --json',
        'laser build owned.lsrk --owner TaSession --release --lean --emit-abi . --static-lib libowned.a',
        'laser build android.lsrk --release --lean --target=wasm32 -o android.wasm']
    run(laser,'build',path,'--release','--lean','--target=wasm32','-o',out/'android.wasm')
    e['rung1']['jni']=jni.build(out,laser,run)
    e['rung1']['commands']+=['laser build jni_owner.lsrk --owner TaJni --release --lean --emit-abi . --static-lib libjni_owner.a',
                              'laser verify jni_owner.lsrk --lean --json']
    if mode=='build': return
    if mode=='entries': print(entries.compare(tree,out,run,rust(True))); return
    if mode=='jni':
        print(test(jni.replay()))
        print(jni.comparison(tree,out,run,rust(),10000))
        return
    assert mode in ('bench','harvest','check') and 'RUST_TREE' in os.environ
    version=run(laser,'--version').strip()
    e.update(compiler=version,compiler_pin=re.search(r'git=(\w+)',version)[1],
             exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version',cwd=tree).strip())
    assert e['compiler_pin']==os.environ['K_PIN']
    pinned=(tree/'rust-toolchain.toml').read_text()
    toolchain=re.search(r'channel\s*=\s*"(.*?)"',pinned)[1]
    assert e['rustc'].split()[1]==toolchain
    assert run('cargo','--version',cwd=tree).split()[1]==toolchain
    e['coverage']=entries.coverage(tree)
    if mode=='bench':
        flags=native.compile_adapter(tree,out,run,rust())
        print(run(native.binary('bench',flags,out,run)),end='')
        print(jni.bench(tree,out,run,flags),end='')
        return
    e['vendor']=vendor.verify()
    e['sha256']={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
                 for p in sorted(Path('.').glob('*.lsrk'))+[Path('jni/bridge.lsrk')]}
    harvest()
    e['harvested']=fixtures.fixtures(tree,out,run,rust(),mode)
    if mode=='harvest': jni.harvest(tree,out,run,rust(),True); return
    tests=suite()
    e['rung2']=dict(commands=['cargo build --release --offline --locked -p exact-text-android -p exact-text',
                                'rustc -O oracle/make.rs && ./make','laser test replay.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000 --json'],**test(source.page_checks(source.native_owner())+tests+fixtures.replay()+fixtures.sessions()+source.join('oracle/recovery oracle/seams')))
    mutant=out/'mut.lsrk'
    mutant.write_text(src.replace('if not rtl:', 'if rtl:')+tests)
    m=subprocess.run([laser,'test',mutant,'--json'],cwd=out,capture_output=True,text=True)
    assert m.returncode==1 and json.loads(m.stdout)['failed']>0
    e['rung2']['rejected']=['reverse direction']
    for name,old,new in [('surrogate','as_u32(scalar)>65535','as_u32(scalar)>65536'),
                         ('face count','if count>65536','if count>=65536')]:
        assert src.count(old)==1
        mutant.write_text(source.private(src.replace(old,new))+source.join('session').split('\n\tfn step(')[0]+'\n'+fixtures.replay())
        m=subprocess.run([laser,'test',mutant,'--pilot-fuel','200000000','--json'],cwd=out,capture_output=True,text=True)
        assert m.returncode==1 and json.loads(m.stdout)['failed']>0,name
        e['rung2']['rejected'].append(name)
    e['rung2']['events']=sum(line.startswith('[[') for line in Path('oracle/sessions.txt').read_text().splitlines())
    e['rung2']['vectors']={name:hashlib.sha256(Path('oracle',name).read_bytes()).hexdigest()
                          for name in ('fixtures.jsonl','clusters.jsonl','sessions.txt','jni.jsonl')}
    e['rung2']['wasm_portable']=json.loads(run('node','oracle/portable.mjs',out/'android.wasm',cwd=Path.cwd()))
    e['rung2']['commands'].append('node oracle/portable.mjs android.wasm')
    e['rung2']['commands']+=['rustc -O oracle/fixtures.rs && ./fixtures','laser test mut.lsrk --json']
    print('Checking native generated inputs and bypasses')
    e['rung2']['native']=native.generated(tree,out,run,rust())
    e['rung2']['commands']+=['rustc -O oracle/scale.rs && ./scale','rustc -O --cfg ta_small_pages oracle/pages.rs && ./pages','rustc -O oracle/generated.rs && ./generated','rustc -O oracle/fixtures.rs against adapter and bypass builds']
    print(e['rung2']['native'])
    print('Checking JNI table requests, completions and bypasses')
    e['rung2']['jni']=dict(**test(jni.replay()),**jni.comparison(tree,out,run,rust(),1000000))
    e['rung2']['commands']+=['laser test replay.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000 --json (JNI traces)',
        'rustc -O oracle/jni.rs with stock jni.rs and --cfg compare, jni_compare 1000000',
        'oracle/jni.py mutations (laser test on JNI controls)']
    print(e['rung2']['jni'])
    e['rung2']['combined_passed_per_arm']=e['rung2']['passed']+e['rung2']['jni']['passed']
    e['rung2']['rejected']+=jni.mutations(out,laser)
    n,log=wasm.build(out,laser)
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    e['rung1']['wasm']={'approved':approved,'residual':total-approved}
    e['rung1']['commands'].append('laser build trace.lsrk --target=wasm32 --lean --release -o trace.wasm')
    e['rung2']['wasm_sessions']=n
    e['rung2']['commands'].append('node oracle/wasm.mjs . stream*')
    e['rung3']=integrate.integration(tree,out)
    e['rung3']['public_api']=entries.compare(tree,out,run,rust(True))
    e['rung3']['public_api']['command']='cargo build --offline --locked -p exact-text-android -p exact-text, rustc -Cpanic=unwind oracle/entries.rs with instrumented bindings'
    e['adapter_hashes']=entries.hashes()
    print('Public API',e['rung3']['public_api'])
    fault=out/'faults'
    fault.mkdir(exist_ok=True)
    e['rung2']['commands']+=['oracle/mutations.py semantic (Lean Wasm builds and Node)',
        'oracle/mutations.py sweep (rerun the non-equivalent survivors of the recorded kmutate samples)']
    def witnesses(names):
        dest=fault/names[0]
        dest.mkdir(exist_ok=True)
        if names==['semantic']: return mutations.semantic(dest,laser)
        return mutations.sweep(dest,laser,names)
    groups=[['semantic'],['cache','clusters','codec','fonts','parts'],['grapheme','session','shape']]
    assert sorted(groups[1]+groups[2])==sorted(p.stem for p in Path('.').glob('*.lsrk'))
    with ThreadPoolExecutor(max_workers=2) as workers:
        targeted,first,second=workers.map(witnesses,groups)
    e['rung2']['rejected']+=targeted
    e['rung2']['kmutate']={'recorded_and_retested':{**first,**second,'jni/bridge':jni.sweep()},
        'receipts':json.loads(Path('oracle/mutations/pins.json').read_text()),
        'jni_sampling':"kmutate jni/bridge.lsrk --root . --timeout 90 --run 'TA_SUFFIX=auditj ./check.sh jni-replay' --out jni.tsv",
        'session_sampling':"kmutate FILE.lsrk --root . --max 40 --jobs 2 --timeout 150 --fast 'TA_SUFFIX=ws$$ ./check.sh wasm' --run 'TA_SUFFIX=rs$$ ./check.sh recover' for cache, session, grapheme and shape",
        'paged_sampling':"kmutate FILE.lsrk --root . --max 40 --jobs 2 --timeout 100 --fast 'TA_SUFFIX=wp$$ ./check.sh pages' --run 'TA_SUFFIX=rp$$ ./check.sh page-replay' for parts and fonts",
        'sampling':'kmutate FILE.lsrk --root . --timeout 45 --run ./check.sh codec for clusters and codec',
        'details':'Raw sweep results in oracle/mutations. Rebuild every non-equivalent survivor with added witnesses.'}
    e['rung2']['kmutate']['supplemental_sha256']={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
        for p in map(Path,['oracle/seams.lsrk','oracle/mutations.py','mutation-survivors.tsv'])}
    receipts=e['rung2']['kmutate']['receipts']
    assert receipts.keys()==e['sha256'].keys()
    for file,receipt in receipts.items():
        assert receipt['source']==e['sha256'][file]
        assert receipt['compiler_pin']==e['compiler_pin']
        assert receipt['inputs']==mutations.inputs(file,e['compiler_pin']),file
        assert hashlib.sha256(Path(receipt['sample']).read_bytes()).hexdigest()==receipt['sha256']
    e['ok']=True
    print('Portable, native, mutation and integration checks passed')

if __name__=='__main__':
    receipt=out/'evidence.json'
    if mode=='check': receipt.write_text('{"ok":false}\n')
    try: main()
    finally:
        if mode=='check':
            receipt.write_text(json.dumps(e,indent=2)+'\n')
            print('Evidence written to',receipt)
