from pathlib import Path
import graph, patch, writers, guards, csv, hashlib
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
    if mode!='bench': parts.extend([writers.harvest(src,work),graph.source(src)])
    if mode!='bench':
        import lazy_compare
        region=(src/'region_tx.rs').read_text()
        defer=region[region.index('    let defer_nav = tx_docs.iter()'):region.index('    // 2. Intersect')]
        insert=region[region.index('            let insert_at = patched'):region.index('            import_map.insert(')]
        published=Path("oracle/region_files.rs").read_text().replace('// DEFER',defer).replace('// SPLICE',insert)
        parts.extend(['mod tx_opt {pub const TX_COLD_NAV_MARK:&str=super::TX_COLD_NAV_MARK;}',
                      'mod publication_test {',published,'}'])
        lazy=lazy_compare.source(src)
        assert lazy.rstrip().endswith('}')
        parts.extend([lazy.rstrip()[:-1],Path('oracle/lazy_files.rs').read_text(),'}'])
        parts.append(lazy_compare.timers(src))
        body=re.search(r'(?ms)^fn js_value\(.*?^}',(src/'region_tx.rs').read_text())[0]
        parts+=['mod literals {',Path('oracle/literal_fuzz.rs').read_text(),body,'}']
        route_name=re.search(r'(?ms)^fn only_reads_route_name\(.*?^}',(src/'tx_opt.rs').read_text())[0]
        parts+=['mod route_compare {',Path('oracle/route_compare.rs').read_text(),route_name,'}']
    (work/'ref.rs').write_text('\n'.join(parts))
    cases=['','/*tx.region.boot*/','<script>(()=>{/*tx.region.boot*/','<script>(()=>{/*tx.region.boot*/})();</script>','<script>(()=>{const regionViews=new Map(})();</script>', 'let nav={};if(start.router','let nav=routeShape({});if(start.router','let nav=routeShape({});if(start.routerlet nav=', 'let nav=;if(start.router','let nav={;if(start.router','let nav=routeShape({});if(start.router','const scopeKey=', 'const scopeKey=;', 'xconst scopeKey="abc";y', '<script>(()=>{x})();</script><script>(()=>{y})();</script>','<script>(()=>{})();</script><script>(()=>{zz})();</script>','<script>(()=>{})();</script>','<script>(()=>{<script>(()=>{/*tx.region.boot*/})();</script>','const regionViews=new Map(','<script>(()=>{const regionViews=new Map(']
    for file in ['tx_opt_tests','tx_lazy','region_tx','tx_patch']:
        tests=(src/(file+'.rs')).read_text().split('#[test]',1)[1]
        cases+=re.findall(r'"([^"\n]*?(?:<script>|let nav=|scopeKey|regionViews)[^"\n]*?)"',tests)
    stage['fixture_count']=len(cases)
    (work/'fixtures.rs').write_text('vec!['+','.join('b'+json.dumps(s)+'.to_vec()' for s in cases)+']')
    args=[]
    if mode!='bench':
        logs=run('cargo','build','--release','--locked','--offline','--manifest-path',rust/'Cargo.toml','-p','exact-static-web','--message-format=json')
        dirs=set()
        libraries={}
        for line in logs.splitlines():
            row=json.loads(line)
            for f in row.get('filenames',[]):
                if f.endswith(('.rlib','.so','.dylib')):
                    dirs.add(Path(f).parent)
                    name=row['target']['name']
                    if name in ('exact_static_web','exact_plan','exact_core_eval','sha2','base64','serde_json') and row['profile']['opt_level']=='3':
                        libraries[name]=f
        assert set(libraries)=={'exact_static_web','exact_plan','exact_core_eval','sha2','base64','serde_json'}
        for d in sorted(dirs):args+=['-L',str(d)]
        for name,f in libraries.items():args+=['--extern',name+'='+f]
        args+=['--cfg','linked']
    (work/'link.args').write_text(''.join(s+'\n' for s in args))
    run('rustc','--edition=2021','-Cpanic=abort','-O','oracle/harvest.rs','-L',work,'-lstatic=transaction','@'+str(work/'link.args'),'-o',work/'oracle',env=dict(env,RUNTIME=str(work/'runtime.in'),PATCH=str(work/"patch.in"),REFERENCE=str(work/'ref.rs'),BINDINGS=str(work/'transaction.rs'),FIXTURES=str(work/'fixtures.rs')))
    if mode=='bench':
        samples=run(work/'oracle','bench')
        print(samples)
        Path('baseline.txt').write_text(samples)
        sys.exit()
    cases=run(work/'oracle','graph')
    if mode=='harvest':Path('oracle/graph.jsonl').write_text(cases)
    assert cases==Path('oracle/graph.jsonl').read_text()
    stage['graph_records']=len(cases.splitlines())
    records=run(work/'oracle','writers')
    if mode=='harvest':Path('oracle/writers.jsonl').write_text(records)
    assert records==Path('oracle/writers.jsonl').read_text()
    stage['writer_records']=len(records.splitlines())
    patches=run(work/'oracle','patch')
    if mode=='harvest':Path('oracle/patch.tsv').write_text(patches)
    assert patches==Path('oracle/patch.tsv').read_text()
    vectors=run(work/'oracle','vectors')
    if mode=='harvest': Path('oracle/vectors.tsv').write_text(vectors)
    assert vectors==Path('oracle/vectors.tsv').read_text()

def replay(arm=mode):
    rows=Path('oracle/vectors.tsv').read_text().splitlines()
    tests=list(patch.tests())+list(graph.tests())
    tests.extend(guards.gates())
    stage["patch_vectors"]=len(list(patch.tests()))
    if Path('oracle/writers.jsonl').is_file():
        extra=list(writers.tests())
        stage['writer_vectors']=len(extra)
        tests.extend(extra)
    tests.append(Path('oracle/ownership.lsrk').read_text())
    tests.extend(f.read_text() for f in sorted(Path("oracle").glob("*_tests.lsrk")))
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
    if arm in ('probe','wasm'):
        program=p.read_text()
        if arm=='wasm':
            # Borrowed arenas preclude a custom Wasm stack. Move only large
            # replay fixtures to zeroed arenas, preserving byte capacities.
            def fixture(m):
                name,count=m.groups()
                return (f'\tvar {name}: Arena[u8]=arena_new(0)\n'
                        f'\tfor fill_{name} in 0..<{count}:\n'
                        f'\t\tif not {name}.push(0): return false')
            before,tests=program[:len(source)],program[len(source):]
            tests,changed=re.subn(r'(?m)^\tvar (docs|tmp|dst): FixedArray\[u8,(48228|52000)\]=fixed_new\(\)$',fixture,tests)
            stage['wasm_arena_buffers']=changed
            program=before+tests
        names=re.findall(r'^pub fn (test_web_transaction_\w+)\(',program,re.M)
        assert len(names)==len(rows)+checks
        if arm=='wasm':
            # Separate ABI invocations give each case its own arena lifetime.
            p.write_text(program.replace('pub fn test_web_transaction_','@export_abi\npub fn test_web_transaction_'))
            run(laser,'build',p,'--lean','--release','--target=wasm32','-o',work/'probe.wasm')
            (work/'wasm-tests.json').write_text(json.dumps(names))
            print(run('node','oracle/run.mjs',work/'probe.wasm',work/'wasm-tests.json'))
        else:
            program=program.replace('pub fn test_web_transaction_', 'fn web_transaction_case_')
            entry='\n@export_abi\npub fn web_transaction_run() -> u32:\n\tfacets fuel\n'
            for start in range(0,len(names),10):
                program+=f'\nfn web_transaction_batch_{start}() -> u32:\n\tfacets fuel\n'
                entry+=f'\tlet r{start}=web_transaction_batch_{start}()\n\tif r{start}!=0: return r{start}\n'
                for i,name in enumerate(names[start:start+10],start):
                    program+='\tif not '+name.replace('test_web_transaction_', 'web_transaction_case_')+'(): return '+str(i+1)+'\n'
                program+='\treturn 0\n'
            p.write_text(program+entry+'\treturn 0\n')
            run(laser,'build',p,'--lean','--release','--static-lib',work/'libprobe.a')
            run('cc','-ffp-contract=off','oracle/runner.c',work/'libprobe.a','-lm','-o',work/'probe')
            print(run(work/'probe'))
        stage[arm+'_tests']=len(names)
        return
    result=json.loads(run(laser,'test',p,'--pilot-fuel','200000000','--native-timeout-ms','3600000','--json'))
    assert result['test_report_version']==2 and not result['entry_errors']
    entries=result['entries']
    assert len(entries)==1 and Path(entries[0]['path']).resolve()==p.resolve()
    assert entries[0]['status']=='complete' and len(entries[0]['tests'])==len(rows)+checks
    assert all(t['status']=='passed' for t in entries[0]['tests'])
    stage['test_report_version']=2
    stage['test_entry']=entries[0]['status']
    print({k:result[k] for k in ('passed','failed','arms')},flush=True)
    assert result['ok'] and result['passed']==len(rows)+checks
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(tests=result['passed'],arms=result['arms'],span_vectors=sum(r.count('\t') for r in rows))

types=Path(env.get("WEB_TYPES","../types.lsrk")).resolve()
shutil.copyfile(types,work/"types.lsrk")
shared=types.parent/"shared/file_map.lsrk"
link=work/"file_map.lsrk"
if link.is_symlink() or link.exists():link.unlink()
try:os.link(shared,link)
except OSError:
    # The compiler expects a real sibling even on a different build volume.
    shutil.copyfile(shared,link)
data['file_map_sha256']=hashlib.sha256(shared.read_bytes()).hexdigest()
for path in Path('vendor').glob('*/*.lsrk'):
    if path.parent.name in ('regions','events','history','mutation','num','plan_code'): continue
    shutil.copyfile(path,work/('routing_bytes.lsrk' if path.parent.name=='routing' else path.name))
history=Path('vendor/history')
pieces=(history/'bytes.lsrk').read_text()+'\n'+(history/'web_keep.lsrk').read_text()
decls=[]
for line in pieces.splitlines():
    if line.startswith('from '):
        src,names=line.split(' import ')
        used=[n for n in names.split(', ') if pieces.count(n+'(')]
        if used: decls.append(src+' import '+', '.join(used))
    else:decls.append(line)
(work/'history_keep.lsrk').write_text('\n'.join(decls)+'\n')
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
# Only bytecode is used here. Omit the two plan string readers whose
# base_validate allocation proof requires the lead's whole-source join.
parts=[]
for name in Path('order').read_text().splitlines():
    piece=Path(name).read_text()
    if name=='vendor/plan_code/reader.lsrk':
        piece=piece[piece.index('fn plan_reader_new'):piece.index('fn plan_reader_str')]
    parts.append(piece)
source='\n'.join(parts)
# These siblings already export the request and gate ABI used by the adapter.
mutation=Path('vendor/mutation')
source+='\n'+(mutation/'gates.lsrk').read_text().split('@export_abi\npub fn web_mutation_guard_gates')[0]
source+='\n'+(mutation/'request.lsrk').read_text()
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
if mode not in ('bench','harvest','check','differential'):sys.exit('unknown mode')
data['production_sha256']=hashlib.sha256(source.encode()).hexdigest()
stage=data['rung2']=dict(commands=[])
oracle()
replay()
stage['generated_comparisons']=int(run(work/'oracle','fuzz'))
if mode=='harvest':sys.exit()
stage['region_publication']=json.loads(run(work/'oracle','region-files'))
stage['writer_comparisons']=json.loads(run(work/'oracle','writer-fuzz'))
stage['literal_comparisons']=json.loads(run(work/'oracle','literal-fuzz'))
stage['lazy_comparisons']=json.loads(run(work/'oracle','lazy-fuzz'))
stage['lazy_publication']=json.loads(run(work/'oracle','lazy-files'))
stage["timer_comparisons"]=json.loads(run(work/"oracle","timer-fuzz"))
stage['route_comparisons']=json.loads(run(work/'oracle','route-fuzz'))
stage['graph_comparisons']=json.loads(run(work/'oracle','graph-fuzz'))
replay('probe')
replay('wasm')

def save():
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')

save()
if mode=='differential':sys.exit()
differential=stage
import audit,seeds
differential['commands'].append('python3 -B oracle/audit.py')
differential['audit_refused_cases']=audit.probe()
assert all(differential['audit_refused_cases'].values())
changed=seeds.required()
differential['mutation_inputs']=seeds.inputs()
differential['mutation_rerun']=changed
differential['commands'].append(shlex.join(['bash','oracle/mutations.sh',*changed]))
log=work/'seeds.log'
with log.open('w') as out:
    result=subprocess.Popen(['bash','oracle/mutations.sh',*changed],stdout=out,stderr=subprocess.STDOUT)
# The seeded copies have their own K output directory. Start the
# integrated run independently and preserve either failure.
from adapter import stage as bridge
stage=data['rung3']=dict(commands=['python3 -B oracle/adapter/stage.py'],suites={})
failed=False
try:
    for name,report in bridge.checks():
        if 'stock' in report: stage['commands'].append('stock '+report['stock']['command'])
        stage['commands'].append(report['command'])
        stage['suites'][name]=report
        failed=failed or not report['accepted']
        save()
finally:
    result.wait()
print(log.read_text(),flush=True)
faults=seeds.collect(work,changed,data['compiler_pin'],differential['mutation_inputs'])
differential.update(mutation_seed=1,mutation_max_per_file={k:12 if k in ("tx_patch","tx_wake") else 4 for k in changed},mutations=faults,mutation_exit=result.returncode)
required=set(seeds.required())
failed=failed or result.returncode!=0 or set(faults)!=required
failed=failed or any(r['seeded']!=differential['mutation_max_per_file'][k] or r['seeded']!=r['refused']
                     for k,r in faults.items())
data['accepted']=not failed
save()
sys.exit(int(failed))
