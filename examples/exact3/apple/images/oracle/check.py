import audit, build, integration, runtime
from adapter.install import install
import json, os, platform, re, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
laser = env['LASER']
scratch = tempfile.TemporaryDirectory(dir=env['TMPDIR'])
work = Path(scratch.name).resolve()
output = work.parent / 'results'
output.mkdir(exist_ok=True)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
stage = '1'
commands = {}
def run(*args, cwd=None):
    args = [str(a) for a in args]
    label = ' '.join(args).replace(laser,'$LASER').replace(str(work),'$BUILD')
    label = label.replace(env.get('RUST_TREE','<absent>'),'$RUST_TREE')
    if cwd: label='(in '+str(cwd).replace(env.get('RUST_TREE','<absent>'),'$RUST_TREE')+') '+label
    if env.get('RUSTFLAGS'): label='RUSTFLAGS="'+env['RUSTFLAGS']+'" '+label
    label=re.sub(r"(-Ldependency=\S+ )+", "<cargo-dependency-dirs> ",label)
    label=re.sub(r"(--extern \w+)=\S+",r"\1=<artifact>",label)
    commands.setdefault(stage,[]).append(label)
    print(label, flush=True)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if p.returncode:
        print(p.stdout[-2000:],p.stderr[-12000:])
        raise RuntimeError(f'{label} exited {p.returncode}')
    return p.stdout.strip()

def literal(x):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in [34,92] else '\\x%02x'%c for c in bytes.fromhex(x))+'"'

def report(program,log,positive):
    data=json.loads(log)
    assert data['test_report_version']==2 and data['entry_errors']==0,data.get('entry_errors')
    entry,=data['entries']
    assert entry['path']==str(program) and entry['status']=='complete',entry.get('error')
    assert data['ok']==positive and not data['fuel_exhausted']
    names=re.findall(r"^(?:pub )?fn (test_\w+)\(",program.read_text(),re.M)
    assert names and sorted(t['name'] for t in entry['tests'])==sorted(names)
    for outcome in ('passed','failed'):
        assert sum(t['status']==outcome for t in entry['tests'])==data[outcome]
    assert data['passed']+data['failed']==len(names) and (data['failed']==0)==positive
    return data['passed']

def seed(before,after):
    assert source.count(before)==1,before
    program=work/'fault.lsrk'
    program.write_text((work/'cases.lsrk').read_text().replace(before,after,1))
    cmd=[laser,'test',str(program),'--pilot-fuel','200000000','--json']
    commands[stage].append('$LASER test $BUILD/fault.lsrk --pilot-fuel 200000000 --json ('+before+' => '+after+')')
    result=subprocess.run(cmd,capture_output=True,text=True)
    assert result.returncode==1,(result.stdout[-500:],result.stderr[-500:])
    report(program,result.stdout,False)
    return before

def replay_wasm(program):
    wasm=work/'generation.wasm'
    run(laser,'build',program,'--lean','--target=wasm32','-o',wasm)
    count=int(run('node','oracle/wasm.js',wasm))
    assert count==len(re.findall(r"^(?:pub )?fn test_",program.read_text(),re.M))

def replay():
    lines=Path('oracle/exports.tsv').read_text().splitlines()
    tests=build.cases()
    if mode not in ('generation','wide'): tests+=runtime.cases()+[Path('oracle/storage_cases.lsrk').read_text(),Path('oracle/private.lsrk').read_text()]
    if mode!='generation': tests.append(Path('oracle/wide_cases.lsrk').read_text())
    for i,line in enumerate(lines):
        src,err,dst=line.split('\t')
        n=len(dst)//2
        if mode!='generation' and len(src)<=400 and n<=256:
            tests.append(f"""pub fn test_aim_windows_{i}() -> bool:
	return aim_check_wide(input: {literal(src)},error: {str(err=='1').lower()},expected: {literal(dst)})
""")
        tests.append(f'''pub fn test_aim_exports_{i}() -> bool:
	var buf: FixedArray[u8,{n}]=fixed_new()
	let value=aim_exports(src: {literal(src)},edit dst: buf.as_mut_slice())
	return value=={(int(err)<<32)+n} and buf.as_slice().eq_at(0,{literal(dst)})
''')
    tests.append('''pub fn test_aim_capacity() -> bool:
	var buf: FixedArray[u8,4]=fixed_new()
	let bad=aim_exports(src: b"\\xff",edit dst: buf.as_mut_slice())
	let short=aim_exports(src: b"",edit dst: buf.as_mut_slice())
	return bad==AIM_LIMIT and short==4294967357 and buf.as_slice().eq_at(0,b"the ")
''')
    program=work/'cases.lsrk'
    if mode=='fast':
        import fast
        program.write_text(fast.focused(source,'\n'.join(tests),env['AIM_TARGET']))
        replay_wasm(program)
        return
    program.write_text(source+'\n'.join(tests))
    if mode in ('generation','wide','sample'):
        replay_wasm(program)
        return
    log=run(laser,'test',program,'--pilot-fuel','200000000','--json')
    passed=report(program,log,True)
    if mode=='replay': return
    wasm=work/'cases.wasm'
    run(laser,'build',program,'--release','--lean','--target=wasm32','-o',wasm)
    count=int(run('node','oracle/wasm.js',wasm))
    assert count==passed
    return dict(three_arm=passed,wasm=count)

source='\n'.join(Path(n).read_text() for n in Path('order').read_text().splitlines())+'\n'
if mode=='fast' and env['AIM_TARGET']=='owner.lsrk':
    import fast
    program=work/'projection.lsrk'
    program.write_text(fast.owner())
    replay_wasm(program)
    sys.exit()
if mode=='storage' or (mode=='fast' and env['AIM_TARGET']=='storage.lsrk'):
    # Check every storage vector first, including the committed Rust queue
    # trace. The mutation driver retries survivors on the complete replay.
    program=work/'storage.lsrk'
    parts=[Path(n).read_text() for n in ['types.lsrk','storage.lsrk','oracle/storage_cases.lsrk']]
    parts.append(runtime.queue_cases())
    program.write_text('\n'.join(parts))
    replay_wasm(program)
    sys.exit()
if mode in ('generation','wide'):
    source='\n'.join(Path(n).read_text() for n in ['vendor/base/text.lsrk','types.lsrk','export.lsrk','build.lsrk'])+'\n'
if mode=='wide': source+=Path('wide.lsrk').read_text()+'\n'
if mode in ('replay','generation','wide','sample','fast'):
    replay()
    sys.exit()
store=work/'store.lsrk'
# Reuse exactly the portable transition bodies. Their public bindings
# belong to libimages, so give the owner build private copies.
constants='\n'.join(line for line in Path('vendor/engine/api/model.lsrk').read_text().splitlines() if line.startswith('const EA_'))
flight=Path('scene_bridge.lsrk').read_text().split('pub fn aim_dispatch(')[0]
flight=flight.replace('@export_abi\n','').replace('pub fn ','fn ')
(work/'apple.lsrk').write_bytes(Path('vendor/apple/types.lsrk').read_bytes())
(work/'packet.lsrk').write_bytes(Path('native/packet.lsrk').read_bytes())
imports='from "apple.lsrk" import AppleTarget, AppleSpan\nfrom "packet.lsrk" import AimEnvelope\n'
store.write_text('\n'.join([imports,Path('vendor/engine/api/types.lsrk').read_text(),
                            Path('types.lsrk').read_text(),Path('storage.lsrk').read_text(),
                            constants,flight,Path('owner.lsrk').read_text()]))
env['AIM_ORACLE']=str(Path('oracle').resolve())
run(laser,'build',store,'--owner','AimStore','--release','--lean','--emit-abi',work/'storeabi','--static-lib',work/'libstore.a')
env['AIM_STORE']=str(work/'storeabi/store.rs')
run('rustc','--edition=2021','-O','oracle/owner.rs','-L',work,'-lstatic=store','-o',work/'owner_test')
assert run(work/'owner_test')=='owner checks passed'
if mode in ('owner','check','audit','k'):
    budget=work/'budget.lsrk'
    src=store.read_text()
    for field in ['text: Arena[u8]','layers: Arena[u64]']:
        old=field+'=arena_new(0)'
        assert src.count(old)==1
        src=src.replace(old,field+'=arena_new(4096)')
    budget.write_text(src)
    run(laser,'build',budget,'--owner','AimStore','--release','--lean','--emit-abi',work/'budgetabi','--static-lib',work/'libbudget.a')
    env['AIM_BUDGET']=str(work/'budgetabi/budget.rs')
    run('rustc','--edition=2021','-O','oracle/budget.rs','-L',work,'-lstatic=budget','-o',work/'budget_test')
    assert run(work/'budget_test')=='budget checks passed'
if mode=='owner': sys.exit()
if mode in ('check','audit'):
    # Reject a stale compiler or source before the long comparison.
    audit.verify()
base=Path('../../base/snapshot')
latest=sorted(base.iterdir())[-1]
for f in Path('vendor/base').glob('*.lsrk'):
    assert f.read_bytes()==(latest/f.name).read_bytes()
    print(f,latest.name)
for f in Path('vendor').rglob('*.lsrk'):
    if 'base' not in f.parts:
        assert f.read_bytes()==(Path('../..')/f.relative_to('vendor')).read_bytes(),f
program=work/'images.lsrk'
program.write_text(source)
proof=json.loads(run(laser,'verify',program,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
lean={k:proof[k] for k in ['verified_fns','total_fns','lean_approved_sites','lean_total_sites']}
lean['budget_smoke']=sum(c=='$BUILD/budget_test' for c in commands[stage])
lean['owner_smoke']=sum(c=='$BUILD/owner_test' for c in commands[stage])
lean['residual']=lean['lean_total_sites']-lean['lean_approved_sites']
run(laser,'build',program,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libimages.a')
env['AIM_ABI']=str(work/'abi/images.rs')
if mode=='k':
    print(lean,replay())
    sys.exit()
tree=Path(env['RUST_TREE']).resolve()
env['RUST_TREE']=str(tree)
if mode=='controls':
    import r9
    build.compare(run,work,tree)
    print(r9.verify(run,work,tree,output,commands[stage]))
    sys.exit()
def integrate():
    import call_trace, r9
    dependency=r9.verify(run,work,tree,output,commands.setdefault(stage,[]))
    assert (output/'entry-controls.tsv').read_bytes()==Path('oracle/entry-controls.tsv').read_bytes()
    call_trace.instrument(work)
    site=integration.stage(tree,work)
    install(site)
    counts={'coverage':audit.inventory(tree,site),'entry_controls':dependency}
    for native in [False,True]:
        counts['native_reports' if native else 'default']=integration.integrated(run,work,tree,site,native)
    trace={key:counts[key].pop('calls') for key in ('default','native_reports')}
    lines=['configuration\tsuite\ttest\tcompleted_calls']
    for cfg,suites in trace.items():
        for suite,tests in suites.items():
            for test,calls in tests.items():
                lines.append('\t'.join((cfg,suite,test,' '.join(calls) or '-')))
    table='\n'.join(lines)+'\n'
    (output/'calls.tsv').write_text(table)
    call_trace.verify(table)
    counts['runtime_calls']={config:{suite:sum(bool(calls) for calls in tests.values())
        for suite,tests in suites.items()} for config,suites in trace.items()}
    counts['entry_probe']=integration.entry_probe(run,tree,work,site,output,commands[stage])
    counts['bypass_refused'],counts['changed_replies']=integration.bypass(run,work,site,tree,commands[stage])
    counts['ignored_diagnostic']=integration.ignored(tree,work,commands[stage])
    counts['native_without_reports']=integration.native_reference(tree,commands[stage])
    import native_probe
    log=native_probe.probe(run,tree,work,site,commands[stage])
    assert log==Path('oracle/compatibility.txt').read_text().strip()
    counts['supplemental_native']={'output':'oracle/compatibility.txt','status':'failed',
                                    'stock_failures':integration.failed_names(log)}
    for name,prefix in [('split','supplemental_'),('fixtures','(?!supplemental_)')]:
        statuses=re.findall(r'^test input_order_tests::'+prefix+r'.* \.\.\. (ok|FAILED)$',log,re.M)
        counts['supplemental_native'][name]=dict(passed=statuses.count('ok'),failed=statuses.count('FAILED'))
    env.pop('RUSTFLAGS',None)
    return counts
if mode in ('entry','entry-vectors'):
    import call_trace
    build.compare(run,work,tree)
    call_trace.instrument(work)
    site=integration.stage(tree,work)
    install(site)
    print(integration.entry_probe(run,tree,work,site,output,commands[stage],harvest=mode=='entry-vectors'))
    sys.exit()
if mode=='probe':
    import native_probe
    build.compare(run,work,tree)
    site=integration.stage(tree,work)
    install(site)
    report=native_probe.probe(run,tree,work,site,commands[stage])
    (output/'compatibility.txt').write_text(report+'\n')
    sys.exit()
if mode=='bypass':
    import call_trace
    build.compare(run,work,tree)
    call_trace.instrument(work)
    site=integration.stage(tree,work)
    install(site)
    print(integration.bypass(run,work,site,tree,commands[stage]))
    sys.exit()
if mode=='paired':
    import call_trace
    build.compare(run,work,tree)
    call_trace.instrument(work)
    site=integration.stage(tree,work)
    install(site)
    print(integration.integrated(run,work,tree,site,True)['altered_pair_nodes_refused'])
    sys.exit()
if mode=='integrate':
    build.compare(run,work,tree)
    print(integrate())
    sys.exit()
stage='2'
exe=work/'compare'
run('rustc','--edition=2021','-O','--cfg','aim_text_only','oracle/export.rs','-L',work,'-lstatic=images','-o',exe)
if mode=='scale':
    print(run(work/'owner_test','scale'))
    print(run(exe,'scale'))
    sys.exit()
if mode=='differential':
    print(run(exe,'fuzz'))
    sys.exit()
if mode=='bench':
    log=run(exe,'bench')
    print(log)
    samples={a:[] for a in ('rust','k','control')}
    for row in log.splitlines():
        i,a,t=row.split()
        samples[a].append(int(t))
    rss={}
    for a in ['rust','k']:
        with tempfile.TemporaryFile() as out:
            p=subprocess.Popen([exe,a],stdout=out)
            _,status,r=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert not p.returncode
            rss[a]=r.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    print(json.dumps(dict(workload='snapshot exports x100',ns=samples,peak_rss_bytes=rss)))
    import bench
    bench.paired(run,work,tree)
    sys.exit()
vectors=run(exe,'vectors')+'\n'
saved=Path('oracle/exports.tsv')
if mode=='harvest':
    (output/saved.name).write_text(vectors)
    sys.exit()
assert vectors==saved.read_text()
results={}
# Neither branch of the export adapter depends on debug_assertions.
# Exercise the same stock function, direct path and windowed path under
# opposite overflow/debug settings, with identical vectors.
results['overflow_vectors']={}
for overflow,debug in [('yes','no'),('no','yes')]:
    probe=work/('overflow-'+overflow)
    run('rustc','--edition=2021','-O','-C','overflow-checks='+overflow,'-C','debug-assertions='+debug,
        '--cfg','aim_text_only','oracle/export.rs','-L',work,'-lstatic=images','-o',probe)
    assert run(probe,'vectors')+'\n'==vectors
    results['overflow_vectors'][overflow]=len(vectors.splitlines())
results['build_files']=build.compare(run,work,Path(env['RUST_TREE']).resolve())
results['floats']=runtime.floats(run,work,tree,256 if mode=='floats' else 65536)
if mode=='floats':
    print(results['floats'])
    sys.exit()
results['build_refusals']=build.refusals(work,commands[stage])
data=runtime.harvest(run,work,tree)
samples=Path('oracle/runtime.tsv')
if mode=='runtime':
    (output/samples.name).write_text(data)
    sys.exit()
assert samples.read_text()==data
results['native_scene']=runtime.native_scene(run,work,tree,data)
if mode=='compare':
    print(results,run(exe,'fuzz'))
    sys.exit()
results.update(replay())
results['runtime']=len(data.splitlines())
results['refused']=[seed('if code==as_u64(data.len): return 0','if code!=as_u64(data.len): return 0'),seed('phase+1','phase+2'),seed('if code>=6','if code>6'),seed('if count==cap','if count!=cap'),seed('not aim_finite(offset)','aim_finite(offset)'),seed('if role!=1: return as_u64(first)','if role==1: return as_u64(first)')]
results['refused'].extend([
    seed('pos=aim_emit(edit dst:,pos:,bytes: b"#[export_name = \\"exact_images_")','pos=aim_emit(edit dst:,pos:,bytes: b"#[export_name = \\"wrong_images_")'),
    seed('let code=aim_parts(edit s:,edit dst:,head: b"#[export_name = \\"exact_images_",tail: b"\\"]\\n",start: start+6,end:)','let code=aim_parts(edit s:,edit dst:,head: b"#[export_name = \\"wrong_images_",tail: b"\\"]\\n",start: start+6,end:)'),
    seed('rows[index]=tail','rows[index]=rows.at(index)'),
    seed('return found and actual==expected','return found and actual>=expected'),
    seed('if s.len!=10: return EA_OUT_OF_ORDER','if false: return EA_OUT_OF_ORDER'),
    seed('as_u64(lazy[i]),clear: false): return false','as_u64(lazy[i]),clear: false): return true'),
    seed('as_u64(lazy[i]),clear: false','as_u64(lazy[i]),clear: true'),
    seed('var found=false\n\t\tvar deferred','var found=true\n\t\tvar deferred'),
])
results['exports']=len(vectors.splitlines())
results['generated'],results['source_spans'],results['entry_text']=map(int,run(exe,'fuzz').split())
assert min(results['generated'],results['source_spans'],results['entry_text'])>=1000000
results['archived_mutations']=audit.verify()
import archive_controls
results['archive_refusals']=archive_controls.run()
if mode=='audit':
    commands['1'].insert(0,'./oracle/mutate.sh')
    assert audit.verify(Path(env['TMPDIR'])/'mutations')==results['archived_mutations']
stage='3'
mixed=integrate()
evidence=dict(compiler=env['K_PIN'],rust=env['EXACT3_PIN'],rustc=run('rustc','--version'),
              host=platform.platform(),commands=commands,counts={'1':lean,'2':results,'3':mixed})
print(evidence['counts'])
print('Results in',output)
(output/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
