from pathlib import Path
import patch, writers, guards
import os, platform, re, subprocess, json, sys, shutil, shlex

env=os.environ
work=Path(env['TMPDIR']).resolve()
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
data=dict(host=platform.platform(),compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'])
stage=data['rung1']=dict(commands=[])

def run(*args, **kw):
    label=shlex.join(list(map(str,args)))
    for k in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(k): label=label.replace(env[k],'$'+k)
    stage['commands'].append(label)
    print(label[:120],flush=True)
    p=subprocess.run(args,capture_output=True,text=True,**kw)
    if p.returncode:
        raise SystemExit((p.stdout+p.stderr)[:4000])
    return p.stdout

def oracle():
    rust=Path(env['RUST_TREE']).resolve()
    src=rust/'web/src'
    parts=[re.search(r'(?m)^pub.*const TX_BOOT_MARK:.*$',(src/'region_tx.rs').read_text())[0]]
    for name,items in [('region_tx',['fn extract_tx_script']),('tx_lazy',['struct NavSpan','fn find_nav_init_span','fn find_main_iife_span']),('tx_wake',['fn find_tx_script_span']),('tx_opt',['fn extract_scope_key'])]:
        text=(src/(name+'.rs')).read_text()
        for item in items: parts.append(re.search('(?ms)^'+item+r'\b.*?^}',text)[0])
    patch.harvest(src,work,parts)
    if mode not in ('dev','bench'):parts.append(writers.harvest(src,work))
    (work/'ref.rs').write_text('\n'.join(parts))
    cases=['','/*tx.region.boot*/','<script>(()=>{/*tx.region.boot*/','<script>(()=>{/*tx.region.boot*/})();</script>','<script>(()=>{const regionViews=new Map(})();</script>', 'let nav={};if(start.router','let nav=routeShape({});if(start.router','let nav=routeShape({});if(start.routerlet nav=', 'let nav=;if(start.router','let nav={;if(start.router','let nav=routeShape({});if(start.router','const scopeKey=', 'const scopeKey=;', 'xconst scopeKey="abc";y', '<script>(()=>{x})();</script><script>(()=>{y})();</script>','<script>(()=>{})();</script><script>(()=>{zz})();</script>','<script>(()=>{})();</script>','<script>(()=>{<script>(()=>{/*tx.region.boot*/})();</script>','const regionViews=new Map(','<script>(()=>{const regionViews=new Map(']
    for file in ['tx_opt_tests','tx_lazy','region_tx','tx_patch']:
        tests=(src/(file+'.rs')).read_text().split('#[test]',1)[1]
        cases+=re.findall(r'"([^"\n]*?(?:<script>|let nav=|scopeKey|regionViews)[^"\n]*?)"',tests)
    stage['fixture_count']=len(cases)
    (work/'fixtures.rs').write_text('vec!['+','.join('b'+json.dumps(s)+'.to_vec()' for s in cases)+']')
    args=[]
    if mode not in ('dev','bench'):
        logs=Path(env['TX_LOG']).read_text() if mode=='trial' else run('cargo','build','--release','--locked','--offline','--manifest-path',rust/'Cargo.toml','-p','exact-static-web','--message-format=json')
        dirs=set()
        libraries={}
        for line in logs.splitlines():
            row=json.loads(line)
            for f in row.get('filenames',[]):
                if f.endswith(('.rlib','.so','.dylib')):
                    dirs.add(Path(f).parent)
                    name=row['target']['name']
                    if name in ('exact_static_web','sha2','base64','serde_json') and row['profile']['opt_level']=='3':
                        libraries[name]=f
        for d in sorted(dirs):args+=['-L',d]
        for name,f in libraries.items():args+=['--extern',name+'='+f]
        args+=['--cfg','linked']
    run('rustc','--edition=2021','-Cpanic=abort','-O','oracle/harvest.rs','-L',work,'-lstatic=transaction',*args,'-o',work/'oracle',env=dict(env,RUNTIME=str(work/'runtime.in'),PATCH=str(work/"patch.in"),REFERENCE=str(work/'ref.rs'),BINDINGS=str(work/'transaction.rs'),FIXTURES=str(work/'fixtures.rs')))
    if mode=='bench':
        samples=run(work/'oracle','bench')
        print(samples)
        Path('baseline.txt').write_text(samples)
        sys.exit()
    if mode!='dev':
        records=run(work/'oracle','writers')
        if mode in ('trial','harvest'):Path('oracle/writers.jsonl').write_text(records)
        assert records==Path('oracle/writers.jsonl').read_text()
    patches=run(work/'oracle','patch')
    if mode in ('dev','harvest'):Path('oracle/patch.tsv').write_text(patches)
    assert patches==Path('oracle/patch.tsv').read_text()
    vectors=run(work/'oracle','vectors')
    if mode in ('dev','harvest'): Path('oracle/vectors.tsv').write_text(vectors)
    assert vectors==Path('oracle/vectors.tsv').read_text()

def replay():
    rows=Path('oracle/vectors.tsv').read_text().splitlines()
    tests=list(patch.tests())
    tests.extend(guards.gates())
    stage["patch_vectors"]=len(list(patch.tests()))
    if Path('oracle/writers.jsonl').is_file():
        extra=list(writers.tests())
        stage['writer_vectors']=len(extra)
        tests.extend(extra)
    tests.append(Path('oracle/ownership.lsrk').read_text())
    checks='\n'.join(tests).count('pub fn test_web_')
    for i,row in enumerate(rows):
        raw,*answers=row.split('\t')
        lit=''.join('\\x%02x'%x for x in bytes.fromhex(raw))
        tests.append(f'pub fn test_web_transaction_span_{i}() -> bool:\n\tfacets fuel')
        for op,a in enumerate(answers):
            tests.append(f'\tif web_transaction_span(kind: {op}, s: b"{lit}")!={a}: return false')
        tests.append('\treturn true')
    p=work/'replay.lsrk'
    p.write_text(source+'\n'+'\n'.join(tests)+'\n')
    if mode in ('probe','wasm'):
        program=p.read_text()
        names=re.findall(r'^pub fn (test_web_transaction_\w+)\(',program,re.M)
        assert len(names)==len(rows)+checks
        program=program.replace('pub fn test_web_transaction_', 'fn web_transaction_case_')
        entry='\n@export_abi\npub fn web_transaction_run() -> u32:\n\tfacets fuel\n'
        for start in range(0,len(names),10):
            program+=f'\nfn web_transaction_batch_{start}() -> u32:\n\tfacets fuel\n'
            entry+=f'\tlet r{start}=web_transaction_batch_{start}()\n\tif r{start}!=0: return r{start}\n'
            for i,name in enumerate(names[start:start+10],start):
                program+='\tif not '+name.replace('test_web_transaction_', 'web_transaction_case_')+'(): return '+str(i+1)+'\n'
            program+='\treturn 0\n'
        p.write_text(program+entry+'\treturn 0\n')
        if mode=='probe':
            run(laser,'build',p,'--lean','--release','--static-lib',work/'libprobe.a')
            run('cc','-ffp-contract=off','oracle/runner.c',work/'libprobe.a','-lm','-o',work/'probe')
            print(run(work/'probe'))
        else:
            run(laser,'build',p,'--lean','--release','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o',work/'probe.wasm')
            print(run('node','oracle/run.mjs',work/'probe.wasm'))
        return
    result=json.loads(run(laser,'test',p,'--pilot-fuel','200000000','--json'))
    print(result)
    assert result['ok'] and result['passed']==len(rows)+checks
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(tests=result['passed'],arms=result['arms'],span_vectors=sum(r.count('\t') for r in rows))

shutil.copyfile(env.get("WEB_TYPES","../types.lsrk"),work/"types.lsrk")
for path in Path('vendor').glob('*/*.lsrk'):
    if path.parent.name in ('regions','events'): continue
    shutil.copyfile(path,work/('routing_bytes.lsrk' if path.parent.name=='routing' else path.name))
# Select the unchanged hook formatter and helpers from the events snapshot.
events=Path('vendor/events')
edits=(events/'edits.lsrk').read_text()
hook=edits.split('pub fn web_events_hook_error',1)[1].split('@export_abi',1)[0]
diagnostic=(events/'diagnostic.lsrk').read_text()
(work/'event_hooks.lsrk').write_text('from "text.lsrk" import base_scalar\n'+
    (events/'bytes.lsrk').read_text()+diagnostic.replace('from "text.lsrk" import base_scalar','')+
    'pub fn web_events_hook_error'+hook)
policy=work/'chunk_policy.lsrk'
policy.write_text('''from "types.lsrk" import WebChunkCapabilities
from "text.lsrk" import base_validate, base_compare
from "digest.lsrk" import base_sha256
from "codec.lsrk" import base_decode64, base_encode64
'''+policy.read_text())
(work/'cold.lsrk').write_text('\n'.join(p.read_text() for p in sorted(Path('vendor/regions').glob('*.lsrk'))))
source='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
src=work/'transaction.lsrk'
src.write_text(source)
if mode in ('probe','wasm','replay'):
    replay()
    sys.exit()
print(run('python3','../../base/refresh.py','vendor/base'))
data['rustc']=run('rustc','--version').strip()
for target,flags in [('native64',['--emit-abi',work,'--static-lib',work/'libtransaction.a']),('wasm32',['--target=wasm32','-o',work/'tx.wasm'])]:
    log=run(laser,'build',src,'--release','--lean',*flags)
    print(log,flush=True)
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    stage[target]=dict(approved=a,residual=t-a)
if mode=='build':sys.exit()
stage=data['rung2']=dict(commands=[])
oracle()
replay()
stage['generated_comparisons']=int(run(work/'oracle','fuzz'))
data['rung3']=dict(commands=[],tests=0)
if mode=='trial':sys.exit()
data['mode']=mode
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
