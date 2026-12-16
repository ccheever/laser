import json, os, platform, shutil, subprocess, sys, re, hashlib
from pathlib import Path

env = os.environ
root = Path.cwd()
if 'CARGO_TARGET_DIR' not in env:
    import tempfile
    env['CARGO_TARGET_DIR']=tempfile.mkdtemp(prefix='auth-door-')
env.setdefault('LASER_CACHE_DIR',str(Path(env['CARGO_TARGET_DIR'])/'laser-cache'))
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'auth_door'
work.mkdir(exist_ok=True, parents=True)
env.update(TMPDIR=str(work), CARGO_TARGET_DIR=str(work.parent), RUST_TEST_THREADS='2')
laser = env['LASER']
mode = sys.argv[1:]
assert mode in ([],['build'],['bench'],['record'],['integrate'],['generate'],['replay'],['mutate'])
from snapshots import verify_base
snapshots = verify_base(root)
print('Build outputs',work,flush=True)
tree = work / 'tree'
door = tree / 'auth/door'
evidence = dict(base_snapshots=snapshots,compiler=env['K_PIN'], reference=env['EXACT3_PIN'], host=platform.platform(),
                rustc=subprocess.check_output(['rustc','--version'], text=True).strip(), commands=[])

def save():
    if not mode:
        (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

def run(*args, cwd=work, reject=False, sample=False):
    args = list(map(str,args))
    label = ' '.join(args).replace(str(work.parent/'debug/examples'),'$CARGO_TARGET_DIR/debug/examples').replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(root),'.')
    print(label, flush=True)
    ctx = dict(env)
    if sys.platform=='darwin' and args[0]==laser:
        ctx['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p = subprocess.run(args,cwd=cwd,env=ctx,text=True,capture_output=True)
    log = p.stdout+p.stderr
    (work/'latest.log').write_text(log)
    evidence['commands'].append(dict(command=label,exit=p.returncode))
    if p.returncode not in ((0,1) if sample else (int(reject),)):
        evidence['failure']=log[-2000:].replace(str(work),'$WORK')
        save()
        sys.exit(log[-2500:] or 'mutation survived')
    return log if sample else p.stdout

def mutations():
    from audit import audit
    evidence['mutations'],evidence['mutation_sources']=audit(work,run)
    save()

if mode==['mutate']:
    mutations()
    sys.exit()

def overlay():
    location=env.get('RUST_TREE') or env.get('EXACT3_BASE')
    if not location:
        sys.exit('Set RUST_TREE to the pinned Exact3 checkout')
    src=Path(location).resolve()
    assert evidence['rustc'].split()[1] in (src/'rust-toolchain.toml').read_text()
    # Keep the engine parent private before replacing origin-start. Older
    # overlays exposed this directory through a read-only source link.
    if (tree/'engine').is_symlink(): (tree/'engine').unlink()
    for rel, special in [('.', 'auth'), ('auth','door'), ('engine','origin-start')]:
        dst=tree/rel
        dst.mkdir(parents=True,exist_ok=True)
        for p in (src/rel).iterdir():
            if p.name in {special,'.git','target'} or rel=='.' and p.name=='engine': continue
            link=dst/p.name
            if link.is_symlink() or p.name=='Cargo.lock' and link.exists(): link.unlink()
            link.symlink_to(p)
    start=tree/'engine/origin-start'
    assert start.parent.resolve()==tree.resolve()/'engine'
    if start.is_symlink(): start.unlink()
    if start.exists(): shutil.rmtree(start)
    shutil.copytree(src/'engine/origin-start',start)
    if door.exists(): shutil.rmtree(door)
    shutil.copytree(src/'auth/door',door)
    (door/'examples').mkdir(exist_ok=True)
    from decisions import original
    original(door)
    (door/'examples/workflow').mkdir()
    shutil.copy('oracle/workflow.rs',door/'examples/workflow/mod.rs')
    (door/'examples/store').mkdir()
    shutil.copy('oracle/store.rs',door/'examples/store/mod.rs')
    shutil.copy('oracle/vectors.rs',door/'examples/door_vectors.rs')

from replay import replay
from join import join, prepare, body, direct_tests
prepare(work)
source=join()
evidence['types_sha256']=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest()
(work/'door.lsrk').write_text(source)
abi=work/'abi'
if abi.exists(): shutil.rmtree(abi)
b=json.loads(run(laser,'build','door.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libdoor.a','--json'))
assert b['verification_mode']=='lean4' and b['ok']
evidence['source_sha256']=hashlib.sha256(source.encode()).hexdigest()
evidence['rung1']=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])
# The host ABI promises a static loan. Materialize only the literal
# storage, without enum tags or a cached invocation. K emits all bytes
# at runtime. Each currently valid length has exactly one spelling.
def label_loans(dest):
    labels=re.findall(r'ad_copy\(text: b"([a-z-]+)",', Path('account.lsrk').read_text())
    assert len(labels)==len(set(map(len,labels)))==4
    slots=['']*(max(map(len,labels))+1)
    for label in labels:
        slots[len(label)]=label
    (dest/'labels.rs').write_text(json.dumps(slots)+'\n')

label_loans(abi)
if mode==['build']: sys.exit()
overlay()
if mode==['bench']:
    env['AD_ABI']=str(abi)
    shutil.copy('oracle/bench.rs',door/'examples/door_bench.rs')
    run('cargo','rustc','--offline','--locked','--config','profile.dev.package.exact-auth-door.opt-level=3','-p','exact-auth-door','--example','door_bench','--','-O','-L',abi,'-lstatic=door',cwd=tree)
    exe=work.parent/'debug/examples/door_bench'
    run('time','-l' if sys.platform=='darwin' else '-v',exe)
    print((work/'latest.log').read_text())
    sys.exit()
def integrate():
    import re
    from adapter.install import install
    def test_sources():
        return {p.relative_to(door):p.read_bytes() for p in (door/'tests').rglob('*.rs')}
    from skip import controls, fence_contract, capture
    capture(door)
    shutil.copy('oracle/answers.rs',door/'examples/door_answers.rs')
    fence_contract(run,tree)
    originals=test_sources()
    install(door,abi)
    evidence['origin_start']='vendored K and upstream Unix adapter in the same archive'
    assert originals==test_sources()
    results={}
    for pkg in ('exact-auth-door','exact-apple-account-origin'):
        trace=work/(pkg+'-calls')
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        env['AD_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked','--no-fail-fast','-p',pkg,cwd=tree)
        (work/(pkg+'.log')).write_text(log)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        assert counts and all(int(c[1])==0 for c in counts)
        calls=sorted(p.name.split('--') for p in trace.iterdir())
        assert calls
        names=set(re.findall(r'^test (.+) \.\.\. ok$',log,re.M))
        reached=names.intersection(t for t,_ in calls)
        if pkg=='exact-auth-door':
            links=(door/'tests/links.rs').read_text()
            manifest=set(re.findall(r'#\[test\]\s+fn (\w+)',links))
            assert names-reached==manifest,(names-reached,manifest)
        else:
            tracked=Path('oracle/'+pkg+'.tsv').read_text().splitlines()[1:]
            required_names={row.split('\t')[0] for row in tracked if not row.endswith('\t-')}
            assert reached and required_names.intersection(names)<=reached, (required_names & names)-reached
        invoked={f for _,f in calls}
        required={'ad_opener','ad_pump','ad_expand','ad_project','ad_next_header','ad_awaiting','ad_attempt','ad_receive','ad_refresh_ticket','ad_issue','ad_startup','ad_live','ad_hold','ad_begin_hold','ad_visit_hold','ad_finish_hold','ad_gate','ad_grant','ad_classify','ad_kept_io','ad_dispatch'}
        assert required<=invoked, required-invoked
        if not mode:
            rows=['test\tcompleted_K_calls']
            for test in sorted(names):
                rows.append(test+'\t'+(' '.join(f for t,f in calls if t==test) or '-'))
            (work/'cases').mkdir(exist_ok=True)
            (work/'cases'/(pkg+'.tsv')).write_text('\n'.join(rows)+'\n')
        (work/(pkg+'.tsv')).write_text(''.join(t+'\t'+f+'\n' for t,f in calls))
        results[pkg]=dict(named_tests_with_k_calls=len(reached),passed=sum(int(c[0]) for c in counts),ignored=sum(int(c[2]) for c in counts),functions=sorted({f for _,f in calls}),threads=len({t for t,_ in calls}))
        print(results[pkg])
        evidence['integration']=results
        save()
    trace=work/'vector-calls'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    env['AD_TRACE']=str(trace)
    linked=run('cargo','run','--offline','--locked','-p','exact-auth-door','--example','door_vectors',cwd=tree)
    assert linked==Path('oracle/vectors.tsv').read_text(), 'mixed results differ from stock'
    del env['AD_TRACE']
    reached={p.name.split('--')[-1] for p in trace.iterdir()}
    covered=reached.union(*(r['functions'] for r in results.values()))
    exports=set(re.findall(r'@export_abi\s+pub fn (ad_\w+)',source))
    assert exports==covered, (exports-covered,covered-exports)
    evidence['linked_exports']=len(covered)
    evidence['linked_vector_functions']=sorted(reached)
    evidence['linked_vectors']=len(linked.splitlines())
    capture(door,linked=True)
    contract=fence_contract(run,tree,linked=True)
    skips,answers=controls(run,tree,work,exports,reached,contract,linked)
    evidence['skips_refused']=skips
    evidence['answers_refused']=answers
    save()
def counter_profiles():
    env['AD_ABI']=str(abi)
    src=door/'src'
    assert 'self.attempts += 1;' in (src/'sign_in.rs').read_text()
    refresh=(src/'refresh.rs').read_text()
    assert 'self.refresh.attempts += 1;' in refresh
    assert '#[cfg(debug_assertions)]\n        {\n            self.visits += 1;' in refresh
    counts={}
    for debug,checks in [('yes','yes'),('no','no'),('no','yes'),('yes','no')]:
        exe=work/'counter_profiles'
        run('rustc','--edition=2021',root/'oracle/counters.rs','-C','debug-assertions='+debug,
            '-C','overflow-checks='+checks,'-C','opt-level='+('0' if debug=='yes' else '3'),
            '-L',abi,'-lstatic=door','-o',exe)
        counts['debug='+debug+',overflow='+checks]=int(run(exe))
    assert min(counts.values())>0
    evidence['counter_comparisons']=counts
    save()

def generated():
    counter_profiles()
    # Keep the former packet API in the differential only. The production
    # library and its R9 controls use direct window loans exclusively.
    compare=work/'comparison'
    compare.mkdir(exist_ok=True)
    prepare(compare)
    (compare/'door.lsrk').write_text(source+'\n'+Path('oracle/packed.lsrk').read_text()+Path('oracle/source_packet.lsrk').read_text())
    result=json.loads(run(laser,'build','door.lsrk','--release','--lean','--emit-abi','abi',
                          '--static-lib','abi/libdoor.a','--json',cwd=compare))
    assert result['ok'] and result['verification_mode']=='lean4'
    label_loans(compare/'abi')
    env.update(AD_ABI=str(compare/'abi'),AD_SOURCE=str(root/'oracle/adapter'))
    shutil.copy('oracle/wide-header.tsv',door/'examples/wide-header.tsv')
    shutil.copy('oracle/generate.rs',door/'examples/door_generate.rs')
    run('cargo','rustc','--offline','--locked','-p','exact-auth-door','--example','door_generate','--','-O','-L',compare/'abi','-lstatic=door',cwd=tree)
    length,subject=json.loads(run(work.parent/'debug/examples/door_generate','wide-header'))
    assert subject==length
    evidence['wide_account_bytes']=subject
    assert length==int(Path('oracle/wide-header.tsv').read_text().splitlines()[1].split('\t')[2])
    evidence['wide_header_bytes']=length
    size=1<<31
    expanded=int(run(work.parent/'debug/examples/door_generate','handle-expansion',str(size)))
    assert expanded==size+1
    evidence['expanded_header_bytes']=expanded
    wide=int(run(work.parent/'debug/examples/door_generate','handle-expansion',str(length)))
    assert wide==length+1
    evidence['expanded_wide_header_bytes']=wide
    evidence['packet_and_window_cases']=int(run(work.parent/'debug/examples/door_generate','wide-packets'))
    assert evidence['packet_and_window_cases']>0
    counts=json.loads(run(work.parent/'debug/examples/door_generate'))
    assert len(counts)==13 and min(counts)>=1000000
    evidence['generated']=dict(zip(['fill','account_value','outcome_value','header_scan','grant_reader','kept_path','source_lookup','source_tag','moving','refused','stable_filter','fence_holding','viewport_bits'],counts))
    # Cargo test builds every example in the overlay. Retire only the
    # temporary differential after all its checks have run. It links the
    # test-only packet decoder that the production ABI deliberately omits.
    (door/'examples/door_generate.rs').unlink()
    save()
if mode==['generate']:
    generated()
    sys.exit()
if mode==['integrate']:
    integrate()
    sys.exit()
vectors=run('cargo','run','--offline','--locked','-p','exact-auth-door','--example','door_vectors',cwd=tree)
gold=Path('oracle/vectors.tsv')
if mode==['record']:
    (work/'candidate.tsv').write_text(vectors)
    sys.exit()
assert vectors==gold.read_text()
suite=source+direct_tests()+replay(vectors)
(work/'replay.lsrk').write_text(suite)
def report(path, fault=False):
    result=json.loads(run(laser,'test',path,'--json',reject=fault))
    assert result['test_report_version']==2 and result['entry_errors']==0
    entry,=result['entries']
    assert entry['path']==path and entry['status']=='complete' and not entry['error'], entry
    assert not result['fuel_exhausted'] and not entry['imported_tests']
    statuses={row['name']:row['status'] for row in entry['tests']}
    assert len(statuses)==len(entry['tests'])==result['passed']+result['failed']
    assert set(statuses.values())<={'passed','failed'}
    assert sum(v=='failed' for v in statuses.values())==result['failed']
    assert set(statuses)==set(re.findall(r'(?m)^pub fn (test_\w+)\(',suite))
    assert result['ok']==(not fault)
    return result

t=report('replay.lsrk')
assert t['ok'] and len(t['arms'])==3 and t['passed']>0
assert t['passed']==suite.count('pub fn test_')
evidence['rung2']=dict(report_version=t['test_report_version'],entry=t['entries'][0]['status'],tests=t['passed'],arms=t['arms'],vectors=len(vectors.splitlines()))
save()
run(laser,'build','replay.lsrk','--target=wasm32','--lean','--release','-o','replay.wasm')
evidence['wasm']=int(run('node',root/'oracle/wasm.cjs','replay.wasm'))
assert evidence['wasm']==t['passed']
from fixed import refuse
evidence['fixed_faults']=refuse(work,run,laser,suite,report,t['arms'])
evidence['rung2']['refused']=len(evidence['fixed_faults'])
evidence['suite_sha256']=hashlib.sha256(suite.encode()).hexdigest()
save()
if not mode:
    generated()
    integrate()
    mutations()
