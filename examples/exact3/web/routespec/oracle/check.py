from stage import stage as assemble
from three import replay, unique, cases
import hashlib, csv, collections
from pathlib import Path
import os, sys, json, subprocess, shutil, re, platform, random, shlex

env = os.environ
work = Path(env["TMPDIR"])
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
report = dict(compiler_pin=env["K_PIN"], rust_pin=env.get("EXACT3_PIN"), host=platform.platform())
report["laser_version"] = subprocess.run([laser, "--version"], text=True, capture_output=True, check=True).stdout.strip()
# The evidence names the compiler that ran, not the one the environment claims.
assert "git="+env["K_PIN"] in report["laser_version"], report["laser_version"]
stage = report["rung1"] = dict(commands=[])


def clean(s):
    s = s.replace(str(Path.cwd()), "$ROUTESPEC_ROOT")
    for key in ["LASER", "TMPDIR", "RUST_TREE", "CARGO_TARGET_DIR", "HOME"]:
        if env.get(key):
            s = s.replace(env[key], "$"+key)
    return s


def run(*args, reject=False, **kw):
    cmd = clean(shlex.join(list(map(str, args))))
    stage["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, text=True, capture_output=True, **kw)
    log = clean(p.stdout+p.stderr)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+"\n"+log[-3500:])
    return log


def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'


def split_oracle():
    web = Path(env["RUST_TREE"])/"web"
    src = (web/"src/route_codec.rs").read_text()
    (work/"split_item.rs").write_text(re.search(r'pub\(crate\) fn split_parts.*?\n}', src, re.S)[0])
    shutil.copy("oracle/split.rs", work)
    run("rustc", "--edition=2021", "-O", work/"split.rs", "-o", work/"split")
    patterns = ["", "/", "//", "///a//", "/:id", "a//:", "é/🙂", "/a/"]
    for name in ["src/route_codec_tests", "tests/route_conformance", "tests/declarative_routing_1209"]:
        patterns += re.findall(r'"(/[^"\n\\?#]{0,70})"', (web/(name+".rs")).read_text())
    rng = random.Random(1212)
    patterns += [''.join(rng.choices('/:ab', k=rng.randrange(15))) for _ in range(20)]
    patterns = sorted(set(patterns))
    lines = run(work/"split", input=''.join(p+'\n' for p in patterns)).splitlines()
    assert len(lines)==2*len(patterns)
    vectors = [[s, i%2, json.loads(answer)] for i,answer in enumerate(lines) for s in [patterns[i//2]]]
    path = Path("oracle/split.json")
    if mode=="harvest":
        path.write_text(json.dumps(vectors, separators=(',',':'))+'\n')
    assert json.loads(path.read_text())==vectors
    stage["split_vectors"]=len(vectors)
    return splits(vectors)

def splits(vectors):
    tests=[]
    for i,(s,f,spans) in enumerate(vectors):
        tests.extend([f'pub fn test_web_routespec_split_{i}() -> bool:',
                      f'\tvar buf: FixedArray[u32, {max(1,2*len(spans))}]=fixed_new()',
                      f'\tif web_routespec_split(pattern: {literal(s.encode())}, fallback: {f}, edit spans: buf.as_mut_slice())!={len(spans)}: return false'])
        for j,(at,n) in enumerate(spans):
            tests.append(f'\tif buf[{2*j}]!={at} or buf[{2*j+1}]!={n}: return false')
        tests.append('\treturn true')
    return '\n'.join(tests)+'\n'


def arity_table():
    # flow.lsrk keeps Stdlib::arity() as a committed table so the K builds
    # without the Rust tree. Compare it with the pinned schema each run.
    schema=json.loads((Path(env['RUST_TREE'])/'plan/tables/format.json').read_text())
    expected=''.join(str(len(f.get('params',[]))+bool(f.get('locale'))) for f in schema['stdlib'])
    table=re.search(r'const WEB_ROUTESPEC_ARITY: Slice\[u8\]=b"(\d+)"',Path('flow.lsrk').read_text())[1]
    assert table==expected,(table,expected)
    stage['stdlib_arity']=f'{len(table)} entries equal plan/tables/format.json'


joined=work/'joined'
tree=work/'tree'
source=joined/'webjoined.lsrk'
plans=Path('oracle/plans.bin')
env['ROUTESPEC_LIB']=str(joined)
env['ROUTESPEC_CAPTURE']=str(work/'capture.bin')
rust_flags=['test','--offline','--locked','--no-fail-fast']
threads=env.get('ROUTESPEC_TEST_THREADS','2')
integration=['--test','route_conformance','--test','declarative_routing_1209']

def build():
    if joined.exists():
        shutil.rmtree(joined)
    joined.mkdir()
    latest=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    for p in Path("vendor/base").glob("*/*.lsrk"):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,"matches base",latest.name)
    for name in ['store','url']:
        assert Path(f'vendor/location/location_{name}.lsrk').read_bytes()==Path(f'../../location/{name}.lsrk').read_bytes()
    assert Path('vendor/plan/plan_code_layout.lsrk').read_bytes()==Path('../../plan/code/layout.lsrk').read_bytes()
    stage['graph']=assemble(joined)
    stage['check']=run(laser,'check',source).strip()
    for target,flags in [('native64',['--static-lib',joined/'libwebjoined.a','--emit-abi',joined/'abi']),
                         ('wasm32',['--target=wasm32','-o',joined/'webjoined.wasm'])]:
        proof=json.loads(run(laser,'verify',source,'--lean','--target='+target,'--json'))
        assert proof['ok'] and proof['lean_certify_ok'] and proof['verification_mode']=='lean4'
        log=run(laser,'build',source,'--release','--lean',*flags)
        approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=approved,residual=total-approved)
        print(target,stage[target],flush=True)

def bench():
    shutil.copy('oracle/bench.rs',joined)
    shutil.copy(work/'split_item.rs',joined)
    run('rustc','--edition=2021','-O',joined/'bench.rs','-L',joined,'-l','static=webjoined','-o',joined/'bench')
    stage['bench']=run(joined/'bench')
    print(stage['bench'],flush=True)
    stage['generated_splits']=int(re.search(r'(\d+) generated splits matched',stage['bench'])[1])
    assert stage['generated_splits']>=1000000
    for arm in ['rust','k']:
        # Avoid inheriting Python's high-water RSS across fork.
        if sys.platform=='darwin':
            text=run('time','-l',joined/'bench',arm)
            rss=int(re.search(r'(\d+)\s+maximum resident set size',text)[1])
        else:
            text=run('time','-f','rss=%M',joined/'bench',arm)
            rss=int(re.search(r'rss=(\d+)',text)[1])*1024
        assert 'checksum='+text.splitlines()[0] in stage['bench']
        stage[arm+'_peak_rss_bytes']=rss
        print(arm,'peak RSS bytes',rss)

def workspace():
    # Keep Cargo artifacts outside the disposable source tree. No reference
    # files are linked, so even fixture writes cannot escape into the oracle.
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'],tree,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir()

def cargo(name,package,flags,filters=(),allow_failure=False):
    args=['cargo',*rust_flags,'-p',package,*flags,'--','--test-threads='+threads,*filters]
    cmd=shlex.join(args)
    stage['commands'].append(cmd)
    print(name,cmd,flush=True)
    p=subprocess.run(args,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    log=clean(p.stdout)
    (work/(name+'.log')).write_text(log)
    results=re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log,re.M)
    failures=sorted(re.findall(r'^test (.+?) \.\.\. FAILED$',log,re.M))
    totals=dict(zip(['passed','failed','ignored'],map(sum,zip(*[list(map(int,r)) for r in results]))))
    stage[name]=dict(exit=p.returncode,counts=totals,failures=failures)
    print(name,totals,failures,flush=True)
    if p.returncode:
        stage[name]['output']=log[log.find('\nfailures:\n'):] if '\nfailures:\n' in log else log[-3500:]
        if not allow_failure or not failures:
            raise RuntimeError(cmd+'\n'+log[-3500:])
    assert results and totals['failed']==len(failures)
    return log

def capture():
    run('python3','-B','oracle/overlay.py','capture')
    raw=Path(env['ROUTESPEC_CAPTURE'])
    raw.write_bytes(b'')
    log=cargo('harvest_units','exact-static-web',['--lib'],['routes::codec::tests','routespec_','--nocapture'])
    stage['generated_bytecode']=int(re.search(r'(\d+) generated URL bytecode inputs matched',log)[1])
    stage['generated_plans']=int(re.search(r'(\d+) generated route plans matched',log)[1])
    stage['generated_links']=int(re.search(r'(\d+) generated shared hrefs matched',log)[1])
    stage['generated_codecs']=int(re.search(r'(\d+) generated codec specifications matched',log)[1])
    stage['typed_url_paths']=int(re.search(r'(\d+) typed URL paths matched',log)[1])
    assert stage['typed_url_paths']>0
    stage['stack_probes']=int(re.search(r'(\d+) stack discipline probes matched',log)[1])
    assert stage['stack_probes']>0
    for key in ['generated_bytecode','generated_plans','generated_links','generated_codecs']:
        print(key,stage[key],flush=True)
        assert stage[key]>=1000000
    cargo('harvest_apps','exact-static-web',integration)
    data=unique(raw.read_bytes())
    if mode=='harvest':
        plans.write_bytes(data)
    assert plans.read_bytes()==data, 'Rust answers differ from committed vectors'
    stage['observations']=sum(1 for _ in cases(raw.read_bytes()))
    stage['by_operation']=dict(sorted(collections.Counter(op for op,_,_ in cases(data)).items()))
    stage['sha256']=hashlib.sha256(data).hexdigest()
    shutil.copy('oracle/replay.rs',joined)
    run('rustc','--edition=2021',joined/'replay.rs','-L',joined,'-l','static=webjoined','-o',joined/'replay')
    stage['native']=run(joined/'replay',raw).strip()

def tests(split):
    body=source.read_text()+replay(plans)+(split+Path('oracle/refusal.lsrk').read_text()).expandtabs(2)
    vectors=joined/'vectors.lsrk'
    vectors.write_text(body)
    n=body.count('pub fn test_web_routespec_')
    check=run(laser,'test',vectors,'--pilot-fuel','200000000')
    print(check[-330:],flush=True)
    assert f'{n}/{n} passed' in check
    stage['three_arm']=check.strip()
    wasm=joined/'vectors.wasm'
    run(laser,'build',vectors,'--release','--lean','--target=wasm32','-o',wasm)
    stage['wasm']=json.loads(run('node','oracle/wasm.mjs',wasm,str(n)))

def mutations():
    import sweep
    known=sweep.survivors()
    rows=[]
    for name in sweep.sources():
        with (work/(name+'.tsv')).open() as f:
            entries=list(csv.DictReader(f,delimiter='\t'))
            assert entries and all(sweep.accepted(m,known) for m in entries),name
            rows.extend(entries)
    stage['mutations']={f'{f} {r}':n for (f,r),n in sorted(collections.Counter((m['file'],m['result']) for m in rows).items())}
    stage['mutation_pins']={name:e['pin'] for name,e in sweep.recorded().items()}
    stage['mutation_survivors_explained']=sum(1 for m in rows if m['result']=='SURVIVED')
    # The sampled flow edit may be ill-formed (a changed range token).
    # Demand a semantic failure from a successfully built second mutant.
    src=(joined/'vectors.lsrk').read_text()
    old='name: b"fragment"): return 2'
    assert src.count(old)==1
    mutant=joined/'fieldfault.lsrk'
    mutant.write_text(src.replace(old,'name: b"fragment"): return 3'))
    wasm=joined/'fieldfault.wasm'
    run(laser,'build',mutant,'--release','--lean','--target=wasm32','-o',wasm)
    failure=run('node','oracle/wasm.mjs',wasm,str(src.count('pub fn test_web_routespec_')),reject=True)
    assert 'laser_test_web_routespec_plans_' in failure
    stage['field_mutation']=failure[:500]

def bypass():
    # In a disposable copy replace every generated routespec call result.
    # This leaves the Rust tests and the K archive untouched.
    path=tree/'web/routespec-ffi/webjoined.rs'
    text=path.read_text()
    pattern=r'(?m)^pub fn web_(?:routespec_|route_codec_|url_inputs_)\w+\(.*?\) -> Result<i64, LaserError> \{'
    changed,n=re.subn(pattern,lambda m:m[0]+'\n    return Ok(0);',text)
    assert n==source.read_text().count('pub fn web_routespec_')+3
    stage['bypassed_exports']=n
    path.write_text('#![allow(unreachable_code,unused_variables)]\n'+changed)
    try:
        diagnostics(negative=True)
        failed=stage['bypass']['failures']
        for group in ('routes::codec::tests::','::routespec_table_trace','::routespec_diagnostics'):
            assert any(group in name for name in failed),group
    finally:
        path.write_text(text)

def compare(prefix):
    cargo(prefix+'_web','exact-static-web',['--lib',*integration],allow_failure=True)
    cargo(prefix+'_dependent','exact-web-routes-check',[],allow_failure=True)

def integrated():
    run('python3','-B','oracle/overlay.py','adapt')
    bypass()
    for path in ['src/route_codec_tests.rs','tests/route_conformance.rs','tests/declarative_routing_1209.rs']:
        assert (tree/'web'/path).read_bytes()==(Path(env['RUST_TREE'])/'web'/path).read_bytes()
    compare('adapter')
    cargo('assigned_units','exact-static-web',['--lib'],['routes::codec::tests'])
    cargo('assigned_apps','exact-static-web',integration)
    stage['assigned_passed']=sum(stage[k]['counts']['passed'] for k in ('assigned_units','assigned_apps'))
    scoped=lambda log: sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    declared=lambda path: re.findall(r'#\[test\]\s*fn (\w+)',(tree/'web'/path).read_text())
    for name in ['stock','adapter']:
        results=scoped((work/(name+'_web.log')).read_text())
        assert all('routes::codec::tests::'+t in results for t in declared('src/route_codec_tests.rs'))
        for test in integration[1::2]:
            assert all(t in results for t in declared('tests/'+test+'.rs'))
    for suite in ['units','apps']:
        actual=scoped((work/('assigned_'+suite+'.log')).read_text())
        baseline=scoped((work/('harvest_'+suite+'.log')).read_text())
        if suite=='units':
            baseline=[t for t in baseline if t.startswith('routes::codec::tests::')]
        assert actual and actual==baseline, (actual,baseline)
    stage['passed']=all(stage['adapter_'+key]['exit']==0 for key in ['web','dependent'])

def diagnostics(negative=False, paths=False):
    # Reference modules are only present during these comparisons, the
    # negative control and the per-path skip test. Keep them out of the
    # integrated suites.
    ffi=tree/'web/routespec-ffi/webjoined.rs'
    saved=[]
    refs=[]
    try:
        for name,mod,probe,extra in [('url_inputs','original_inputs','diagnostics','url_paths'),
                                     ('route_locations','original_locations','table','location_paths')]:
            target=tree/'web/src'/(name+'.rs')
            reference=target.with_name(mod+'.rs')
            adapter=target.read_text()
            saved.append((target,adapter))
            refs.append(reference)
            probes=Path('oracle/'+probe+'.rs').read_text()
            if paths:
                probes+=Path('oracle/'+extra+'.rs').read_text()
            source=(Path(env['RUST_TREE'])/'web/src'/target.name).read_text()
            reference.write_text(source+(probes if name=='url_inputs' else ''))
            target.write_text(adapter+f'\n#[cfg(test)] #[allow(dead_code)] #[path="{reference.name}"] mod {mod};\n'
                              +(probes if name=='route_locations' else ''))
        filters=['routespec_diagnostics','routespec_table_trace']
        if negative:
            cargo('bypass','exact-static-web',['--lib'],['routes::codec::tests',*filters],True)
            return
        if paths:
            install_paths(saved,refs,ffi)
            log=cargo('paths','exact-static-web',['--lib'],['routespec_codec_paths','routespec_location_paths','routespec_url_paths','--nocapture'])
            skips=re.findall(r'^refused skip (\S+) (\S+) ',log,re.M)
            stage['skip_refused']=len(skips)
            stage['skip_pairs']=sorted(set(f'{a} {b}' for a,b in skips))
            exports=set(re.findall(r'(?m)^pub fn (web_(?:routespec_|route_codec_|url_inputs_)\w+)\(',(joined/'abi/webjoined.rs').read_text()))
            called=set(re.findall(r'k::(web_\w+)',''.join(Path('oracle/adapter',f).read_text() for f in os.listdir('oracle/adapter'))))
            stage['skip_exports_unexercised']=sorted(called-{b for _,b in skips})
            assert not stage['skip_exports_unexercised'],stage['skip_exports_unexercised']
            assert called<=exports
            return
        log=cargo('diagnostics','exact-static-web',['--lib'],[*filters,'--nocapture'])
        stage['diagnostic_comparisons']=int(re.search(r'(\d+) URL admission and diagnostic comparisons matched',log)[1])
        stage['location_events']=int(re.search(r'(\d+) location events matched',log)[1])
    finally:
        for target,adapter in saved:
            target.write_text(adapter)
        for reference in refs:
            reference.unlink(missing_ok=True)

def install_paths(saved,refs,ffi):
    """Bindings that can suppress one export per test thread, and the
    reference codec beside the adapter (route_codec.rs)."""
    text=ffi.read_text()
    saved.append((ffi,text))
    pattern=r'(?m)^pub fn (web_(?:routespec_|route_codec_|url_inputs_)\w+)\(.*?\) -> Result<i64, LaserError> \{'
    changed,n=re.subn(pattern,lambda m:m[0]+f'\n    if let Some(code)=crate::intercept("{m[1]}") {{ return Ok(code); }}',text)
    assert n==source.read_text().count('pub fn web_routespec_')+3
    ffi.write_text(changed+'\n'+Path('oracle/intercept.rs').read_text())
    rust=Path(env['RUST_TREE'])/'web/src'
    test=(rust/'route_codec_tests.rs').read_text()
    fixture=test[test.index('fn rich_codec_spec'):test.index('fn eval_js_codec')]
    guard=test.split('fn web_session_boots_without_navigation_api')[1].split('let source = ')[1].split('"#;')[0]+'"#;'
    codec=(rust/'route_codec.rs').read_text()
    tail='#[cfg(test)]\n#[path = "route_codec_tests.rs"]\nmod tests;\n'
    assert codec.endswith(tail)
    codec=codec[:-len(tail)]
    assert codec.count('    fn emit_js(&self)')==1
    reference=tree/'web/src/original_codec.rs'
    reference.write_text(codec.replace('    fn emit_js(&self)','    pub(crate) fn emit_js(&self)')+'#[cfg(test)] pub(crate) '+fixture)
    refs.append(reference)
    target=tree/'web/src/route_codec.rs'
    adapter=target.read_text()
    saved.append((target,adapter))
    target.write_text(adapter+'\n#[cfg(test)] use super::ROUTE_ENCODER;\n'
                      '#[cfg(test)] #[allow(dead_code)] #[path="original_codec.rs"] mod original_codec;\n'
                      '#[cfg(test)] mod paths {use super::*; const GUARD_SOURCE:&str='+guard+'\n'+fixture
                      +Path('oracle/codec_paths.rs').read_text()+'}\n')

def main():
    global stage
    if mode not in ['check','build','k','bench','harvest','differential']:
        sys.exit('usage: ./check.sh [build|k|bench|harvest|differential]')
    build()
    if mode=='build':
        return
    stage=report['rung2']=dict(commands=[])
    if mode=='k':
        tests(splits(json.loads(Path('oracle/split.json').read_text())))
        return
    report['rustc']=run('rustc','--version').strip()
    split=split_oracle()
    arity_table()
    bench()
    if mode=='bench':
        return
    workspace()
    capture()
    tests(split)
    # The mutation replay runs one compiler at a time on its own files.
    # Stock Cargo runs with the two jobs set by the lane.
    differential=stage
    cmd=['python3','-B','oracle/sweep.py']
    stage['commands'].append(shlex.join(cmd))
    with subprocess.Popen(cmd) as job:
        if mode!='differential':
            stage=report['rung3']=dict(commands=[])
            run('python3','-B','oracle/overlay.py','restore')
            compare('stock')
        swept=job.wait()
    stage=differential
    # A failed sweep fails the check, after rung 3 has run and recorded.
    try:
        assert not swept,'kmutate sweep failed (see the sweep output above)'
        mutations()
        stage['passed']=True
    except Exception as err:
        stage['passed']=False
        stage['mutation_failure']=clean(str(err))
    if mode=='differential':
        assert differential['passed'],differential['mutation_failure']
        return
    stage=report['rung3']
    integrated()
    diagnostics()
    diagnostics(paths=True)
    for suite in ['web','dependent']:
        stock=stage['stock_'+suite]
        adapter=stage['adapter_'+suite]
        assert adapter['failures']==stock['failures'] and adapter['counts']==stock['counts'],suite
    assert differential['passed'],differential['mutation_failure']
    if not stage['passed']:
        sys.exit('Rung 3 failed. Stock Rust and the adapter have the same failing tests. See evidence.json.')

if __name__=='__main__':
    try:
        main()
    except Exception as err:
        report['failure']=clean(str(err))
        raise
    finally:
        if mode in ('check','harvest'):
            Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
