import json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path
from test_report import complete
from stage import prepare
import vectors, link, policy, identity, results, refusal

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1]
report = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(),
              rung1=dict(commands=[]), rung2=dict(commands=[]), rung3=dict(tests=0, status='pending'))
stage = report['rung1']


def clean(s):
    for key in ['TMPDIR','RUST_TREE','LASER','CARGO_TARGET_DIR','HOME']:
        if env.get(key):
            s=s.replace(env[key],'$'+key)
    return s


def run(*cmd, reject=False):
    label=clean(shlex.join(list(map(str,cmd))))
    print(label[:160],flush=True)
    stage['commands'].append(label)
    r=subprocess.run(cmd,capture_output=True,text=True)
    if stage is report['rung3']:
        results.collect(stage,r.stdout)
    if bool(r.returncode)!=reject:
        raise RuntimeError(clean((r.stdout+r.stderr)[-2500:]))
    return r.stdout


def harvest():
    root=Path(env['RUST_TREE'])
    source=(root/'web/src/embed_build.rs').read_text()
    private=work/'tag.rs'
    private.write_text(source[source.index('pub fn valid_custom'):source.index('/// Build a self')])
    env['PRIVATE_TAG']=str(private)
    vectors.extract(work)
    assert refusal.harvest(work,run)==Path('oracle/refusal.jsonl').read_text()
    assert policy.extract(work,run)==Path('oracle/policy.tsv').read_text()
    run('rustc','oracle/debug_table.rs','-O','-o',work/'debug_table')
    assert run(work/'debug_table')==Path('vendor/plan/debug.lsrk').read_text()
    run('rustc','oracle/bodies.rs','--edition=2021','-O','-o',work/'bodies')
    bodies=run(work/'bodies')
    if mode=='capture':
        (work/'bodies.tsv').write_text(bodies)
    assert bodies==Path('oracle/bodies.tsv').read_text()
    libs=[]
    if mode not in ['slice','capture','bench']:
        log=run('cargo','build','--offline','--locked','--manifest-path',
                root/'Cargo.toml','-p','exact-static-web','--message-format=json')
        libs=link.libraries(log,work)
        vectors.modules(work,run,libs,False)
        assert identity.harvest(work,run,libs)==Path('oracle/identity.tsv').read_text()
        run('rustc','oracle/entries.rs','--edition=2021',*libs,'-o',work/'entries')
        assert run(work/'entries')==Path('oracle/entries.tsv').read_text()
        stage['linked_web']=True
    run('rustc','oracle/harvest.rs','--edition=2021','-Cpanic=abort','-O',*libs,'-o',work/'harvest')
    rows=run(work/'harvest')
    if mode=='capture':
        (work/'tags.tsv').write_text(rows)
    assert rows==Path('oracle/tags.tsv').read_text()


def lit(s):
    return 'b"'+''.join('\\x%02x'%c for c in s.encode())+'"'


def tests():
    rows=Path('oracle/tags.tsv').read_text().splitlines()
    stage['tags']=len(rows)
    return ''.join(f'\npub fn test_web_publication_tag_{i}() -> bool:\n\treturn web_valid_custom_element_tag({lit(tag)})=={ok}\n'
                   for i,(tag,ok) in enumerate(row.split('\t') for row in rows))


def replay(code, reject=False):
    src=work/'replay.lsrk'
    src.write_text(code)
    r=json.loads(run(laser,'test',src,'--json',reject=reject))
    complete(r,src)
    if reject:
        assert not r['ok'] and r['failed']>0
    else:
        assert r['ok'] and r['passed']==code.count('pub fn test_web_')
        stage.update(passed=r['passed'],arms=r['arms'])
        print(r['passed'],'passed',flush=True)


def replay_cases():
    return ''.join([
        tests(),vectors.tests(stage),vectors.bundle_tests(stage),
        Path('oracle/policy.lsrk').read_text(),vectors.entries(stage),policy.tests(stage),
        identity.tests(stage),Path('oracle/identity_bad.lsrk').read_text(),
        Path('oracle/needle.lsrk').read_text(),Path('oracle/effects.lsrk').read_text(),
        refusal.tests(stage),Path('oracle/no_copy.lsrk').read_text(),
        Path('oracle/files.lsrk').read_text(),Path('oracle/handoff.lsrk').read_text(),
        Path('oracle/diagnostics.lsrk').read_text(),Path('oracle/sheet.lsrk').read_text(),
    ])


def main():
    global stage
    src=work/'publication.lsrk'
    body=prepare(work)
    src.write_text(body)
    if mode=='mutation':
        replay(body+replay_cases())
        return
    report['rustc']=run('rustc','--version').strip()
    for target in ['native64','wasm32']:
        r=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert r['ok'] and r['lean_certify_ok'] and r['verification_mode']=='lean4'
        approved=r['lean_approved_sites']
        stage[target]=dict(approved=approved,residual=r['lean_total_sites']-approved)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libpublication.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'publication.wasm')
    stage['wasm_calls']=int(run('node','oracle/wasm.mjs',work/'publication.wasm'))
    stage=report['rung2']
    if mode!='k':
        harvest()
    if mode!='k':
        env['BINDINGS']=str(work/'publication.rs')
        run('rustc','oracle/compare.rs','--edition=2021','-O','-L',work,'-lstatic=publication','-o',work/'compare')
        for name,path in [('strings','strings.rs'),('mcompare','adapter/modules.rs')]:
            run('rustc','oracle/'+path,'--edition=2021','-O','-Awarnings','-L',work,'-lstatic=publication','-o',work/name)
        stage['module_bytes_compared']=int(run(work/'mcompare'))
        assert stage['module_bytes_compared']==3
        run('rustc','oracle/summary.rs','--edition=2021','-O','-Awarnings','-L',work,'-lstatic=publication','-o',work/'summary')
        summary=[list(map(int,line.split())) for line in run(work/'summary',('11' if mode=='bench' else '2')).splitlines()]
        assert {row[0] for row in summary}=={1000,10000,40000}
        stage['summary_pairs']=len(summary)
        if mode=='bench':
            import statistics, resource
            bench={'summary':dict(columns=['distinct','output_bytes','rust_ns','k_ns','rust_repeat_ns'],samples=summary)}
            for program,workload in [('compare','tags_2000_batches'),('strings','memory_script_1000_calls')]:
                samples=[list(map(int,line.split())) for line in run(work/program,'bench').splitlines()]
                changes=[100*(k/r-1) for _,r,k,c in samples]
                noise=[100*(c/r-1) for _,r,k,c in samples]
                bench[workload]=dict(columns=['result','rust_ns','k_ns','rust_repeat_ns'],samples=samples,
                    paired_change_pct_quartiles=statistics.quantiles(changes,n=4,method='inclusive'),
                    rust_repeat_pct_quartiles=statistics.quantiles(noise,n=4,method='inclusive'))
            bench['peak_all_children_platform_units']=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
            bench['compiler_pin']=env['K_PIN']
            bench['rustc']=report['rustc']
            print(bench)
            (work/'baseline.json').write_text(json.dumps(bench,indent=2)+'\n')
            return
        run('rustc','oracle/effect_compare.rs','--edition=2021','-O','-Awarnings','-L',work,'-lstatic=publication','-o',work/'effect_compare')
        run('rustc','--edition=2021','oracle/refusal.rs','--cfg','compare','-O','-Awarnings','-L',work,'-lstatic=publication','-o',work/'order_compare')
        run('rustc','--edition=2021','oracle/identity.rs','--cfg','compare','-O','-Awarnings','@'+str(work/'rust.args'),'-L',work,'-lstatic=publication','-o',work/'identity_compare')
        stage['identity_comparisons']=int(run(work/'identity_compare'))
        assert stage['identity_comparisons']==1000000
        stage['order_comparisons']=int(run(work/'order_compare'))
        assert stage['order_comparisons']==1000000
        stage['duration_comparisons']=int(run(work/'effect_compare'))
        assert stage['duration_comparisons']>=1000000
        stage['generated_script_fragment_pairs']=int(run(work/'strings'))
        assert stage['generated_script_fragment_pairs']==1000000
        stage['generated_tags']=int(run(work/'compare'))
        assert stage['generated_tags']==1000000
        skip=work/'skip'
        (skip/'adapter').mkdir(parents=True,exist_ok=True)
        for item in ('compare.rs','tags.tsv'):
            shutil.copyfile('oracle/'+item,skip/item)
        (skip/'adapter/tag.rs').write_text('pub fn valid_custom_element_tag(_: &str) -> bool {false}\n')
        run('rustc',skip/'compare.rs','--edition=2021','-O','-o',skip/'compare')
        run(skip/'compare',reject=True)
        stage['tag_bypass_refused']=True
    cases=replay_cases()
    replay(body+cases)
    if mode=='k': return
    faults=[
        ('script','b"__activeEl()"','b"__noop()"'),
        ('fragment',' data-exact-mode-sheet',' data-exact-Mode-sheet'),
        ('bundle','let __exactInstSeq=0','let __exactInstSeq=1'),
        ('admission','--embed cannot','--embed can'),
        ('entry','job.wasm=0','job.wasm=1'),
        ('diagnostics','b"; "','b", "'),
        ('preparation','if launch: flags=flags|256','if launch: flags=flags|512'),
        ('files','replace: has_table', 'replace: not has_table'),
        ('sheet','covered and split.len==0','covered or split.len==0'),
        ('refusal','if order!=0: return order<0','if order!=0: return order>0'),
        ('effects','reply.count>=1000000000','reply.count>1000000000'),
        ('identity','exact-static-web-v1','exact-static-web-v2')]
    for unit,good,bad in faults:
        run('python3','-B','oracle/mutate.py',unit,good,bad)
        stage.setdefault('refused',[]).append(good)
    for good,bad in [('tag.len<3','tag.len<2'),('font-face-src','font-face-xyz')]:
        code=Path('tag.lsrk').read_text()
        assert code.count(good)==1
        replay(code.replace(good,bad)+tests(),True)
        stage['refused'].append(good)
    if mode=='check':
        run('node','oracle/wasm.mjs',work/'publication.wasm','policy')
        stage['wasm_policy_calls']=json.loads((work/'wasm-policy.json').read_text())['calls']
        run('python3','-B','oracle/scale.py')
        run('python3','-B','oracle/joined.py')
        stage['peer_probes']=int(run('python3','-B','oracle/peers.py').splitlines()[-1].split()[0])
        assert stage['peer_probes']==8
        stage=report['rung3']
        stage.update(commands=[],status='partial adapter only')
        stage['guard_refusals']=results.guard_tests()
        run('python3','-B','oracle/adapter/run.py')
        assert len(stage['suites'])==5 and stage['routes']['matched']
        assert stage['failed']==stage['routes']['control']['failed']
        assert stage['failures']==stage['routes']['failures']
        print(stage)


try:
    main()
except Exception as exc:
    report['failure']=clean(repr(exc))
    raise
finally:
    if mode=='check':
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
