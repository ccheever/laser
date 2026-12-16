import csv,os,sys,platform,subprocess,json,shutil,re,collections,tempfile
from pathlib import Path
from join import join,audit
from replay import tests
from prepare import prepare,generated
from owner import owner
from mutations import sweep,vendor_digest
import motion,delivery_host,plan,persistent
from adapter.install import install
from adapter import behavior
env=os.environ
env.pop(behavior.KEY,None)
work=Path(env['TMPDIR'])
laser=env['LASER']
tree=work/'workspace'
crate=tree/'android/session'
vectors=Path('oracle/vectors.tsv')
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
commands=[]
results=work/'results'
results.mkdir(exist_ok=True)
if mode not in ('all','bench','k','harvest','integrate','replay'):
    raise ValueError('unknown check mode '+mode)

def run(*args,cwd=None,suite_run=False):
    cmd=list(map(str,args))
    name=' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$BUILD').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    if Path.cwd().name=='motion':name='(cd vendor/motion && '+name+')'
    if cwd==work/'plan':
        name='(cd $BUILD/plan && '+name.replace(str(Path.cwd()),'$CRATE')+')'
    if cwd==tree:name='(cd $BUILD/workspace && '+name+')'
    commands.append(name)
    print(name[:190],flush=True)
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    if p.returncode and not (suite_run and p.returncode==101 and 'test result: FAILED.' in p.stdout
                             and 'could not compile' not in p.stderr and 'process didn' not in p.stderr):
        (work/'failed.log').write_text(p.stdout+p.stderr)
        print((p.stdout+p.stderr)[-3000:])
        p.check_returncode()
    return p.stdout

def setup():
    rust=Path(env['RUST_TREE']).resolve()
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    motion.restore(tree,rust)
    delivery_host.restore(tree,rust)
    plan.restore(tree,rust)
    prepare(crate,rust)
    data=run('cargo','run','--offline','--locked','-p','exact-android-session','--all-features','--example','harvest',cwd=tree)
    if not data:raise ValueError('empty Rust harvest')
    (results/'vectors.tsv').write_text(data)
    if mode!='harvest' and data!=vectors.read_text():raise ValueError('Rust vectors changed')

def outcome(package,stock):
    flags=['--all-features'] if package=='exact-android-session' else []
    output=run('cargo','test','--offline','--locked','--no-fail-fast','-p',package,*flags,cwd=tree,suite_run=True)
    (work/(('stock-' if stock else '')+package+'.log')).write_text(output)
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
    names={name:state for name,state in re.findall(r'^test (.*?)(?: - should panic)? \.\.\. (ok|FAILED|ignored)(?:, .*)?$',output,re.M)}
    for i,state in enumerate(['ok','FAILED','ignored']):
        assert sum(x==state for x in names.values())==sum(int(row[i]) for row in counts),(package,state)
    assert names and 'ok' in names.values()
    return names

def suite(package,stock):
    flags=['--all-features'] if package=='exact-android-session' else []
    log=work/(package+'.tsv')
    log.unlink(missing_ok=True)
    env['ANDROID_TRACE']=str(log)
    names=outcome(package,False)
    if stock is not None:
        assert names==stock,(package,names.items()^stock.items())
    hits=collections.defaultdict(set)
    for row in log.read_text().splitlines():
        case,entry=row.split('\t')
        hits[case].add(entry)
    entries=set.union(*hits.values())
    cases={case for case,state in names.items() if state=='ok'}
    if mode=='all':
        (results/(package+'.tsv')).write_text('case\treturned entries\n'+''.join(
            case+'\t'+','.join(sorted(hits[case]))+'\n' for case in sorted(cases) if hits[case]))
    if flags:
        required={'retain','copy','and_input','and_range','and_step','and_targets','and_draw','and_gate','and_start','and_slop','and_digest','and_control_head','and_handle','and_sample','ew_step','and_seed','queue_enqueue','queue_read','queue_remove','queue_strings','packet_append','packet_receive','and_wake','and_shutdown','and_run','and_worker','del_session','del_slot','del_release_json'}
        assert 'plan_adapter_decode' in hits['malformed_plan_creation_is_refused']
        assert required<=entries,required-entries
        claims=json.loads(Path('oracle/runtime.json').read_text())
        with Path('coverage.csv').open() as ledger:
            rows={row['rust_path'] for row in csv.DictReader(ledger)
                  if row['kind']=='src' and row['rung']=='3'}
        assert rows=={'android/session/'+path for path in claims}
        for path,names_used in claims.items():
            assert names_used and set(names_used)<=entries,(path,set(names_used)-entries)
        chart='seeded_android_chart_scrub_is_logarithmic_with_zero_engine_wakes'
        assert set(claims['src/runtime_vector.rs'])<=hits[chart]
        assert 'vector_decode_runtime' in hits['seeded_runtime_vector_refuses_overflow_and_dash_bomb_on_android']
        assert 'and_range' in hits['session::tests::every_generated_side_table_exposes_its_native_byte_length']
        assert 'and_input' in hits['input_door_checks_kind_and_exact_length_before_posting']
        control='jni::tests::packed_control_record_carries_optional_ticket_and_ordered_notices'
        assert {'and_control_head','and_notice_head','and_part','and_text_part','and_sequences'}<=hits[control]
        assert set(claims['src/gestures.rs'])<=hits['gestures::tests::seeded_android_hybrid_slop_scroll_and_haptics']
        assert all(hits[c] for c in cases),[c for c in cases if not hits[c]]
    else:
        chart=set.union(*(v for k,v in hits.items() if 'notes_assistant_ffi_streams_x3wd_chart_and_x3rs_islands_end_to_end' in k))
        assert {'and_target_slots','and_targets','and_draw','and_step','vector_decode_runtime'}<=chart,chart
    return dict(named_cases_calling_k=len([c for c in cases if hits[c]]),entries=sorted(entries),passed=len(cases),ignored=list(names.values()).count('ignored'),
                failures=sorted(k for k,v in names.items() if v=='FAILED'),matches_stock=stock is not None)

def check():
    if mode=="bench":
        from bench import bench
        return bench(run,work,laser)
    if mode=='replay':
        # kmutate supplies an isolated tree. Never read an unmutated join.
        with tempfile.TemporaryDirectory(dir=work) as folder:
            return replay(Path(folder)/'replay.lsrk')
    snapshot=audit()
    k=work/'android_session.lsrk'
    k.write_text(join())
    proofs={}
    for target in ['native64','wasm32']:
        proof=json.loads(run(laser,'verify',k,'--target='+target,'--lean','--json'))
        assert proof['ok'] and proof['certify_ok'] and proof['lean_certify_ok']
        a=proof['lean_approved_sites']
        proofs[target]=dict(approved=a,residual=proof['lean_total_sites']-a)
    run(laser,'build',k,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libandroid_session.a')
    assert owner(run,work)=='owner lifecycle passed'
    proof=json.loads(run(laser,'verify','native/app.lsrk','--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    a=proof['lean_approved_sites']
    proofs['owner']=dict(approved=a,residual=proof['lean_total_sites']-a,
                         tests=['native lifecycle','quota refusal and retry'])
    from quota import quota
    quota(run,work)
    for name in ['registry','queue','packet']:
        stats=persistent.build(run,work,name,1000000 if mode=='all' else 2048)
        proof=json.loads(run(laser,'verify','native/'+name+'.lsrk','--lean','--json'))
        assert proof['ok'] and proof['lean_certify_ok']
        a=proof['lean_approved_sites']
        proofs[name]=dict(approved=a,residual=proof['lean_total_sites']-a,generated=stats)
    if mode not in ('k','integrate'): setup()
    if mode=='harvest':
        print('Harvested stock vectors in',results/'vectors.tsv')
        return
    program=work/'replay.lsrk'
    report=replay(program)
    wasm=work/'replay.wasm'
    run(laser,'build',program,'--target=wasm32','--release','--lean','--wasm-ld-arg=-zstack-size=1048576','-o',wasm)
    n=int(run('node','oracle/wasm.js',wasm))
    assert n==report['passed']
    if mode=='k':
        plan.build(run,work,None)
        return motion.build(run,work,None)
    pin=run(laser,'--version').strip()
    commit=re.search(r'\bgit=([0-9a-f]+)',pin)[1]
    assert commit==env['K_PIN'],(commit,env['K_PIN'])
    rustc=run('rustc','--version').strip()
    assert rustc.split()[1]==env['RUSTUP_TOOLCHAIN'],rustc
    result=dict(exact3=env['EXACT3_PIN'],compiler=pin,compiler_commit=commit,rustc=rustc,
        host=platform.platform(),commands=commands,snapshot=snapshot,vendor_sha256=vendor_digest(),rung1=proofs,
        differential=dict(tests=report['passed'],arms=report['arms'],wasm=n,
            vectors=collections.Counter(r.split('\t')[0] for r in vectors.read_text().splitlines())))
    packages=['exact-android-session','exact-sdui-server']
    stock={}
    if mode=='all':
        from commit import compare
        result['commit_traces']=compare(run,work,1000000)
        from edges import edges
        result['float_edges']=edges(run,work,1000000)
        result['generated_native']=generated(run,work,crate)
        stock={p:outcome(p,True) for p in packages}
    if mode!='harvest':
        rust=Path(env['RUST_TREE']).resolve()
        shutil.copytree(rust/'android/session',crate,dirs_exist_ok=True)
        motion.restore(tree,rust)
        result['motion']=motion.build(run,work,tree)
        install(crate,work)
        from adapter import dependence
        result['adapter_controls']=dependence.check(run,work,crate,rust)
        delivery_host.install(run,work,tree,rust)
        result['plan_codec_files']=plan.build(run,work,tree)
        for root in ['android/session/tests','sdui/server/tests','android/session/src/session/tests.rs','android/session/src/jni/tests.rs']:
            files=[rust/root] if root.endswith('.rs') else (rust/root).rglob('*.rs')
            for f in files: assert f.read_bytes()==(tree/f.relative_to(rust)).read_bytes()
        result['integration']={p:suite(p,stock.get(p)) for p in packages}
        result['runtime_faults_refused']=behavior.check(run,tree)
    if mode!='all':return
    import cross
    result['supplemental']=cross.check(run,work)
    result['mutations_refused'],result['targeted_refused'],result['equivalent_mutations']=sweep(run,pin)
    (results/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    for p,r in result['integration'].items():print(p,r['passed'],'passed',r['ignored'],'ignored')

def replay(k):
    k.write_text(join()+'\n'+('\n'.join(tests())+'\n'+Path('oracle/probes.lsrk').read_text()).expandtabs(2))
    data=json.loads(run(laser,'test',k,'--json'))
    assert len(data['entries'])==1 and data['entries'][0]['status']=='complete'
    assert Path(data['entries'][0]['path']).resolve()==k.resolve()
    assert len(data['entries'][0]['tests'])==data['passed']
    assert not data['entry_errors'] and not data['failed']
    assert data['ok'] and data['passed']>=len(vectors.read_text().splitlines()) and not data['fuel_exhausted']
    print(data['passed'],'passed',flush=True)
    return data

check()
