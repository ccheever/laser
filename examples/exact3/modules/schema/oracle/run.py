"""Generate Rust vectors, replay each exact answer in K and link a scratch overlay."""
from collections import Counter
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from selection import select
from hits import instrument, observed, require_hits, MissingK, answer_gate, alias_control, binding_controls
from replay import join, replay

root = Path.cwd()
laser = os.environ['LASER']
scratch = Path(os.environ['SCHEMA_SCRATCH']).resolve()
d = scratch / 'schema'
d.mkdir(exist_ok=True)
if sys.argv[1:] not in ([], ['bench'], ['k']):
    sys.exit("usage: ./check.sh [k|bench]")
bench = sys.argv[1:] == ['bench']
k_only = sys.argv[1:] == ['k']
evidence = scratch / ('k-build.json' if k_only else 'evidence.json')
report = dict(compiler_pin=os.environ['K_PIN'], host=platform.platform(), machine=platform.machine())
stage = report['rung1' if k_only else 'rung2'] = dict(commands=[])
print('Output directory', scratch, flush=True)
from snapshot import check as check_snapshot
report['base_snapshot']=check_snapshot()


def run(*args, cwd=d, mutation=False):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(scratch),'$SCHEMA_SCRATCH').replace(str(root),'$SCHEMA_ROOT')
    cmd=cmd.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    stage['commands'].append(cmd)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if mutation=='batch' and p.returncode==1 and '"failed"' in p.stdout:
        return json.loads(p.stdout)
    if mutation and p.returncode and '"failed"' in p.stdout:
        r=json.loads(p.stdout)
        if r['failed'] > 0 and r['passed']+r['failed']>0:
            return r['failed']
    if p.returncode or mutation:
        detail=p.stderr if Path(args[0]).name=='grammar' else p.stderr[-3000:]
        raise RuntimeError(cmd+'\n'+detail+p.stdout[:1500])
    return p.stdout


def cargo(verb,*args):
    return run('cargo',verb,'--offline','--locked',*args,cwd=work)


def fixtures():
    code = (orig/'tests.rs').read_text()
    def function(name):
        start = code.index('fn '+name+'(')
        return code[start:code.index('\n}',start)+2]+'\n'
    (examples/'surface_fixtures.inc').write_text(function('all_targets')+function('sample_media_schema'))
    android=(orig/'android.rs').read_text()
    a=android[android.index("    const BASE:"):android.index("    #[test]")]
    cases=[function(n) for n in re.findall(r'(?m)^fn ((?:closure_isolates|seeded_offline_preflight|seeded_closure)\w*)\(',code)]
    assert cases
    a+='\n'.join(cases)+'\nfn harvested_closure_cases(){'+''.join(f.split(' {')[0][3:]+';' for f in cases)+'}\n'
    export=(orig/'export.rs').read_text()
    a+=export[export.index("    fn sample_schema()"):export.index("    #[test]")]+'\n'
    native=code[code.index("fn names_of"):].replace("#[test]","").replace("codegen::generate_", "generate_").replace("println!(", "eprintln!(")
    names=re.findall(r'(?m)^fn (\w+)\(\) \{',native)
    assert names
    a+=native+'\nfn harvested_native(){'+''.join(n+'();' for n in names)+'}\n'
    return a+''.join(function(n) for n in ('all_targets','sample_media_schema','sample_maps_schema','two_slice_schema'))


paths=Path('oracle/order').read_text().splitlines()
body=join(paths)
names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',body)
assert len(names)==len(set(names)), 'duplicate top-level declaration'
assert not re.search(r'\.eq_at\([^,]+,\s*(?!\s*b")\S', body), 'unexpected comparison needle'
assert not re.search(r'\bf32\b|Slice\[i64\]|arena_new\(',body)
assert report['compiler_pin']==os.environ.get('LASER_PIN',report['compiler_pin'])
lib=d/'schema.lsrk'
lib.write_text(body)
report['source_sha256']=hashlib.sha256(body.encode()).hexdigest()


def build():
    run(laser,'build',lib,'--target=native64','--release','--lean','--emit-abi',d,
        '--static-lib',d/'libschema.a')


def proof(target):
    r=json.loads(run(laser,'verify',lib,'--lean','--target='+target,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    a=r['lean_approved_sites']
    return dict(approved=a,residual=r['lean_total_sites']-a)


if not bench:
    # Compile the exact public file in isolation from the joined schema.
    shutil.copyfile('shared/module_schema.lsrk',d/'module_schema.lsrk')
    consumer='from "module_schema.lsrk" import MsSchemaLease, schema_lease, schema_lease_field, schema_lease_replace\n'
    boundary=Path('oracle/boundaries.lsrk').read_text()
    consumer+=boundary[boundary.index('pub fn test_ms_limit_module_schema('):].split('\n@export_abi')[0]
    (d/'consumer.lsrk').write_text(consumer)
    imported=json.loads(run(laser,'test','consumer.lsrk','--native-timeout-ms','3600000','--json'))
    assert imported['ok'] and imported['passed']==1
    assert set(imported['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    run(laser,'build','consumer.lsrk','--target=wasm32','--release','--lean','-o','consumer.wasm')
    assert run('node',root/'oracle/wasm.js','consumer.wasm').strip()=='Wasm tests 1'
    stage['sibling_import']=dict(arms=imported['arms'],passed=1,wasm_passed=1)

if k_only:
    build()
    run(laser,'build',lib,'--target=wasm32','--release','--lean','-o','library.wasm')
    for target in ['native64','wasm32']:
        stage[target]=proof(target)
    evidence.write_text(json.dumps(report,indent=2)+'\n')
    print(stage['native64'],stage['wasm32'],flush=True)
    sys.exit(0)

rust_tree = Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE']).resolve()
report['rust_pin']=os.environ['EXACT3_PIN']
report['rustc']=run('rustc','--version').strip()
assert report['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN']
# Never reuse a previous overlay, including after an interrupted run.
import tempfile
work = Path(tempfile.mkdtemp(prefix='workspace-',dir=scratch))
shutil.copytree(rust_tree, work, symlinks=True, dirs_exist_ok=True,
                ignore=shutil.ignore_patterns('.git','target'))
crate = work / 'modules/schema'
src = crate / 'src'
orig = rust_tree / 'modules/schema/src'
examples = crate / 'examples'
examples.mkdir(exist_ok=True)

if not bench:
    run('rustc','--edition=2021','-O',root/'oracle/unicode.rs','-o',d/'unicode')
    table=run(d/'unicode')
    assert table==Path('unicode.lsrk').read_text(), 'Debug ranges disagree with pinned Rust'
    stage['unicode_table_sha256']=hashlib.sha256(table.encode()).hexdigest()
    stage['unique_declarations']=len(names)
    (examples/'fixtures.inc').write_text(fixtures())
    local=(orig/'local.rs').read_text()
    (examples/'scheme.inc').write_text(local[local.index('fn valid_scheme('):local.index('/// A Kotlin')])
    libsrc=(orig/'lib.rs').read_text()
    (examples/'private.inc').write_text(local[local.index('struct Interface {'):local.index('/// Map a local export')]+libsrc[libsrc.index('fn is_slug('):])
    fs=local[local.index("fn child("):local.index("struct Workspace {")]
    for fn in ["child","source_files","add_sources"]:
        fs=fs.replace("fn "+fn+"(","pub(super) fn "+fn+"(")
    (examples/'filesystem.inc').write_text(fs)
    shutil.copyfile("oracle/adapter/fs.rs",examples/"host.inc")
    harvest=examples/"harvest"
    harvest.mkdir(exist_ok=True)
    shutil.copyfile(orig/'local/parse.rs',harvest/'parse.rs')
    shutil.copyfile(orig/'local/apple.rs',harvest/'apple.rs')
    (harvest/'release.rs').write_text((orig/'local/release.rs').read_text()+'\n'+Path("oracle/capture.rs").read_text())
    local_tests=(orig/'local/tests.rs').read_text()
    cases=re.findall(r'(?m)^fn (\w+)\(\) \{',local_tests)
    assert cases
    (harvest/'tests.rs').write_text(local_tests.replace("#[test]","")+"\npub(super) fn run(){"+''.join(n+'();' for n in cases)+"}\n")
    source=local.replace("#[cfg(test)]\n","").replace("mod release;","pub(crate) mod release;").replace("use release::release_for;","use release::capture as release_for;")
    (harvest/'mod.rs').write_text(source+"\npub(crate) fn run_tests(){tests::run()}\n")
    shutil.copyfile(orig/'local/parse.rs',examples/'reference.inc')
    shutil.copyfile('oracle/adapter/wire.rs',examples/'wire.inc')
    # Only the fixture encoder rebases scratch paths. The runtime adapter
    # and unmodified linked tests always use their full filesystem paths.
    rows=Path("oracle/adapter/rows.rs").read_text()
    text_loan="row(b, 1, |b| b.extend_from_slice(self.as_bytes()))"
    assert rows.count(text_loan)==1
    (examples/"rows.inc").write_text(rows.replace(text_loan,
        "row(b, 1, |b| b.extend_from_slice(crate::fixture_text(self).as_bytes()))"))
    shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
    for inc in ['vectors_toml.inc','regressions.inc','inputs.inc']:
        shutil.copyfile(root/'oracle'/inc,examples/inc)
    shutil.copyfile("oracle/surface.rs",examples/"surface.rs")
    (examples/'surface_private.inc').write_text('include!("scheme.inc");\nfn schema_wire(m:&ModuleSchema)->String{ serde_json::to_string(m).unwrap() }\nfn pinned_declaration(text:&str)->Result<String,String>{export::export_declaration_json(&ModuleSchema::from_toml(text)?)}')
    surface,control=observed(d,cargo,'run','-q','-p','exact-module-schema','--example','surface')
    raw=cargo('run','-q','-p','exact-module-schema','--example','vectors')
    (scratch/'vectors.jsonl').write_text(raw)
    # Replay the committed corpus unchanged. Also exercise every fresh
    # response, including host-specific directory enumeration orders.
    recorded=Path('oracle/vectors.jsonl').read_bytes()
    vectors=[json.loads(line) for line in recorded.splitlines()]
    fresh=[json.loads(line) for line in raw.splitlines()]
    def key(v): return v[0], bytes(v[1]), v[2], v[3]
    def jobs(rows): return Counter(v[0] for v in rows)
    assert jobs(fresh)==jobs(vectors), (jobs(fresh)-jobs(vectors),jobs(vectors)-jobs(fresh))
    missing=Counter(map(key,vectors))-Counter(map(key,fresh))
    extra=Counter(map(key,fresh))-Counter(map(key,vectors))
    for job,src_bytes,ok,value in missing.keys() | extra.keys():
        assert job in ('source_files','child','mac_framework_alias','add_sources','declaration'), (job, value[:120])
    stage['committed_vectors']=len(vectors)
    stage['fresh_vectors']=len(fresh)
    stage['fresh_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    stage['additional_host_rows']=sum(extra.values())
    for row in fresh:
        if extra[key(row)]:
            vectors.append(row)
            extra[key(row)]-=1
    exports=set(re.findall(r'(?m)^pub fn ms_(\w+)\(',body))
    assert exports==set(jobs(vectors)), exports.symmetric_difference(jobs(vectors))
    # Enforce at least one tested entry for each private implementation.
    definition=r'(?m)^(?:pub )?fn ((?:ms_|schema_)\w+)\('
    own=set(re.findall(definition,body))
    parts={job:select(body,job) for job in sorted(exports)}
    reachable=set().union(*(set(re.findall(definition,part)) for part in parts.values()))
    limits=Path("oracle/boundaries.lsrk").read_text()
    for name in re.findall(r'pub fn (test_ms_limit_\w+)\(',limits):
        parts[name]=select(body+'\n'+limits,name)
    mutations=Path('oracle/mutations').read_text().splitlines()
    assert len(set(mutations))==len(mutations)
    for line in mutations:
        job,old,new=line.split('\t')
        assert old in parts[job] and old!=new,line
    assert not own-reachable, sorted(own-reachable)
    stage['reachable_functions']=len(reachable)
    tests=[replay(i,v) for i,v in enumerate(vectors)]
    count=limits.count("pub fn test_ms_limit_")
    assert count>0
    test=d/'replay.lsrk'
    test.write_text(body+'\n'+'\n'.join(tests)+'\n'+limits)
    verdict=json.loads(run(laser,'test',test,'--native-timeout-ms','3600000','--json'))
    assert verdict['ok'] and verdict['passed']==len(tests)+count>count
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    stage.update(arms=verdict['arms'],passed=len(tests),boundary_passed=count,sha256=hashlib.sha256(recorded).hexdigest(),refused={})
    print('Three arms',len(tests),'boundary tests',count,flush=True)
    from sweep import plan
    changed,cached,no_candidates,old_pin=plan(paths,vectors,replay,limits)
    samples=None
    if changed:
        sample_cmd=['./oracle/faults.sh',*changed]
        stage['commands'].append(shlex.join(sample_cmd))
        with (scratch/'schema-mutations.log').open('w') as sample_log:
            samples=subprocess.Popen(sample_cmd,stdout=sample_log,stderr=subprocess.STDOUT)
    from mutants import batches
    stage['refused']=batches(body,parts,mutations,vectors,d,run,laser)
    assert len(stage['refused'])==len(mutations)
    print('Mutations refused',len(stage['refused']),flush=True)
    if samples and samples.wait()!=0:
        raise RuntimeError((scratch/'schema-mutations.log').read_text()[-1200:])
    from equivalence import reason
    sampled={}
    equivalents=[]
    invalid=[]
    out=scratch/'schema-mutations'
    outcomes=[]
    if changed:
        outcomes=[line.split() for line in (out/'outcomes').read_text().splitlines()]
    for file in changed:
        with (out/(file+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        # The TSV is sorted by line, while the runner uses seed order.
        results=[r for r in outcomes if r[0]==file]
        by_line={r[1]:r for r in results}
        assert len(by_line)==len(results) and len({r['line'] for r in rows})==len(rows)
        sampled[file]=[]
        valid=0
        for row in rows:
            assert row['file']==file
            site=dict(file=file,line=int(row['line']),old=row['was'],new=row['became'])
            if row['result']=='SURVIVED':
                assert reason(row),row
                equivalents.append(dict(**site,reason=reason(row)))
            else:
                assert row['result']=='refused',row
                record=by_line.pop(row['line'])
                if record[2]=='invalid-range':
                    assert (file,site['line']) in {('projection.lsrk',39),('shared/module_schema.lsrk',86)}
                    assert (site['old'],site['new'])==('<','<=')
                    invalid.append(dict(**site,reason="expected exclusive upper bound '..<'"))
                    continue
                assert record[2]=='failed' and 0<int(record[3])<=int(record[4]),(file,record)
                sampled[file].append(dict(line=site['line'],old=site['old'],new=site['new'],failed=int(record[3])))
            valid+=1
        assert not by_line and valid==3 and sampled[file],(file,rows,results)
    stage['kmutate']=dict(seed=1,limit_per_edited_file=3,files=len(changed)+len(cached)+len(no_candidates),
                          no_candidates=no_candidates,rejected_syntax=invalid,refused=sampled,equivalent=equivalents,rerun=changed,
                          reused=dict(compiler_by_file=old_pin,refused=cached))
    print('kmutate refused',sum(map(len,sampled.values())),'fresh and',len(cached),'retained',flush=True)
    stage=report['rung1']=dict(commands=[])
    for target in ['native64','wasm32']:
        stage[target]=proof(target)
    build()
    run(laser,'build',test,'--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o','schema.wasm')
    wasm=run('node',root/'oracle/wasm.js','schema.wasm')
    assert int(wasm.split()[-1])==len(tests)+count
    stage['wasm_boundary_passed']=count
    stage['wasm_passed']=len(tests)
    print(stage['native64'],wasm,flush=True)

if bench:
    import statistics
    build()
    (examples/'baseline.rs').write_text('#[path="'+str(d/'schema.rs')+'"] mod k;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','-p','exact-module-schema','--example','baseline','--','-Lnative='+str(d),'-lstatic=schema')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    def sample(arm):
        with subprocess.Popen([exe,arm],stdout=subprocess.PIPE,text=True) as child:
            pid,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
            assert pid==child.pid and child.returncode==0
            rss_bytes=usage.ru_maxrss*(1024 if sys.platform.startswith('linux') else 1)
            return [int(child.stdout.read()),rss_bytes]
    arms=['rust','k']
    for a in arms: sample(a)
    pairs=[{a:sample(a) for a in arms[::1 if i%2 else -1]} for i in range(7)]
    result=dict(workload='pascal_slug 5 names x 100000',units=['elapsed_ns','peak_process_rss_bytes'],
                pairs=pairs,medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in arms})
    print(json.dumps(result,indent=2))
    (scratch/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')

if not bench:
    from adapter.overlay import install
    stage=report['rung3']=dict(commands=[],scope='original tests through K over typed loans and host request dispatch')
    stage['executed_functions']=int(run('python3','-B',root/'oracle/trace.py',root/'oracle/vectors.jsonl'))
    assert stage['executed_functions']==len(own)
    try:
        require_hits("original surface",control)
    except MissingK:
        stage["rust_fallback_refused"]=True
    else:
        raise AssertionError("Rust-only control escaped the runtime gate")
    instrument(d,exports)
    run('rustc','--edition=2021','--crate-name','schema_k','--crate-type=rlib',d/'witness.rs',
        '-Lnative='+str(d),'-lstatic=schema','-o',d/'libschema_k.rlib',cwd=work)
    from grammar import prepare
    prepare(examples,orig)
    cargo('rustc','--release','-p','exact-module-schema','--example','grammar','--',
          '--extern','schema_k='+str(d/'libschema_k.rlib'),'-Lnative='+str(d))
    cargo('rustc','--release','-p','exact-module-schema','--example','review','--',
          '--extern','schema_k='+str(d/'libschema_k.rlib'),'-Lnative='+str(d))
    review=json.loads(run(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/review'))
    assert review['historical_sha256']==['2402797f9c64211217be6e66de9040d3e0591c3de9a6aa51513ae15c50d3a069', '08ecb897f7fdbbe62d425eaf665ddc29ce92b180a24056ba5e9c3cba17151f3f', '3c7bc6a021c0ba754ba1cdead9a7a6a8b8557f6ef941a1a5837d0987a7fb9ec6']
    for job,historical in [('parse_read',67342),('module_schema_from_toml',112390),
                           ('protocol_schema_from_toml',104209)]:
        ok,err,retained=review['entries'][job]
        assert ok and err and ok+err==1_000_000 and retained==historical
    assert review['diagnostic_seed']==8888
    for job in ('module_schema_from_toml','protocol_schema_from_toml'):
        ok,err,_=review['diagnostics'][job]
        assert ok and err and ok+err==500_000
    stage['review']=review
    print('Review comparisons',review,flush=True)
    total=1_000_000
    grammar=json.loads(run(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/grammar',str(total)))
    required={'schema_lease','schema_lease_field','schema_lease_replace','materialize','module_schema_from_toml','protocol_schema_from_toml','parse_read','assemble_android_manifest',
              'swift_pins','protocol_routes','apple_access','android_permissions','slug','valid_scheme','package_short_name'}
    assert set(grammar['entries'])==required
    for job,counts in grammar['entries'].items():
        assert sum(counts)==total and counts[0]>0 and (counts[1]>0 or job=='valid_scheme' or (job=='materialize' and counts[2]>0)),(job,counts)
    stage['grammar']=grammar
    print('Grammar comparisons',sum(map(sum,grammar['entries'].values())),flush=True)
    run('rustc','--edition=2021','-O',root/'oracle/scalars.rs','--extern','schema_k='+str(d/'libschema_k.rlib'),
        '-Lnative='+str(d),'-o',d/'scalars',cwd=work)
    stage['unicode_scalars']=int(run(d/'scalars'))
    assert stage['unicode_scalars']==0x110000-0x800
    try:
        install(src,orig,root/'oracle/adapter')
        (examples/'surface_private.inc').write_text('use exact_module_schema::{schema_wire, pinned_declaration, local::valid_scheme};')
        for name in ("tests.rs","local/tests.rs"):
            assert (src/name).read_bytes()==(orig/name).read_bytes()
        for name in ("lib.rs","predicates.rs","local.rs","local/parse.rs","local/release.rs","closure.rs","k.rs","k/rows.rs"):
            rewritten=(src/name).read_text()
            for term in ("serde_json::from_", "k::published", "toml::from_str","contract_syntax::","Sha256::","plan.package_extensions()"):
                assert term not in rewritten,(name,term)
        for p in orig.rglob('*.rs'):
            if '#[cfg(test)]' in p.read_text() or p.name=='tests.rs':
                a=p.read_text().split('#[cfg(test)]')[-1]
                b=(src/p.relative_to(orig)).read_text().split('#[cfg(test)]')[-1]
                if p.name in ['lib.rs','local.rs']:
                    assert 'mod tests;' in a and 'mod tests;' in b
                    continue
                assert a==b,p
        (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");}\n')
        os.environ['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(['-Ldependency='+str(d),'--extern','schema_k='+str(d/'libschema_k.rlib')])
        bindings=(d/'schema.rs').read_text()
        dispatch=[]
        controls={}
        for job, signature in re.findall(r'(?m)^pub fn ms_(\w+)\(([^)]*)\) -> Result<i64, LaserError>',bindings):
            args=[arg.split(':')[0] for arg in signature.split(', ')]
            assert args[0]=='s' and args[-1]=='dst' and job in exports
            call=', '.join(['s']+['&mut '+arg for arg in args[1:]])
            controls[job]=f'schema_k::ms_{job}({call})'
            dispatch.append(f'                "{job}" => schema_k::ms_{job}({call}),')
        assert len(dispatch)==len(exports)
        (examples/'linked.rs').write_text(Path('oracle/linked.rs').read_text().replace('                // DISPATCH','\n'.join(dispatch)))
        calls=json.loads(cargo('run','-q','-p','exact-module-schema','--example','linked','--',root/'oracle/vectors.jsonl'))
        assert calls==jobs([json.loads(line) for line in recorded.splitlines()])
        stage['linked_calls']=calls
        print('Linked K entries',len(calls),'calls',sum(calls.values()),flush=True)
        answer,hits=observed(d,cargo,'run','-q','-p','exact-module-schema','--example','surface')
        assert surface==answer and surface
        stage["adapter_calls"]={"surface":require_hits("surface",hits)}
        stage["surface_outputs"]=len(surface.splitlines())
        stage["surface_sha256"]=hashlib.sha256(answer.encode()).hexdigest()
        for pkg in ['exact-module-schema','exact-module-receipts']:
            output,hits=observed(d,cargo,'test','--lib','-p',pkg)
            stage["adapter_calls"][pkg]=require_hits(pkg,hits)
            names=re.findall(r'test (\S+) \.\.\. ok',output)
            assert len(names)==int(re.search(r'test result: ok. (\d+) passed',output)[1])>0
            stage[pkg]=names
            print(pkg,len(names),flush=True)
        observed_exports=set().union(*stage['adapter_calls'].values())
        assert observed_exports==exports, sorted(exports ^ observed_exports)
        stage['observable_answers']=answer_gate(d,crate,cargo,surface,stage['adapter_calls'])
        assert set(stage['observable_answers'])==exports
        stage['rust_answer_refusals']=binding_controls(d,controls,fresh,run)
        assert set(stage['rust_answer_refusals'])==exports
        stage['alias_fallback_refused']=alias_control(d,crate,cargo,stage['exact-module-schema'])
        stage['missing_marker_refusals']={}
        for label,entries in stage["adapter_calls"].items():
            refused=0
            for entry in entries:
                try:
                    require_hits(label,[k for k in entries if k!=entry])
                except MissingK as e:
                    assert entry in str(e)
                    refused+=1
                else:
                    raise AssertionError(f"{label} skipped {entry} undetected")
            stage['missing_marker_refusals'][label]=refused
        # Repeat the auditor's partial fallback. The original export
        # implementation must pass the assertions but fail the witness.
        (src/'export.rs').write_bytes((orig/'export.rs').read_bytes())
        pkg='exact-module-schema'
        output,hits=observed(d,cargo,'test','--lib','-p',pkg)
        assert set(re.findall(r'test (\S+) \.\.\. ok',output))==set(stage[pkg])
        assert 'export_declaration_json' not in hits and hits
        try:
            require_hits(pkg,hits)
        except MissingK as e:
            assert 'export_declaration_json' in str(e)
            stage['partial_fallback_refused']=str(e)
        else:
            raise AssertionError("Rust export escaped the runtime gate")
        evidence.write_text(json.dumps(report,indent=2)+'\n')
    finally:
        shutil.copyfile(rust_tree/'modules/schema/Cargo.toml',crate/'Cargo.toml')
        shutil.copytree(orig,src,dirs_exist_ok=True)
        (crate/'build.rs').unlink(missing_ok=True)
        (src/'k.rs').unlink(missing_ok=True)
        (src/'k/wire.rs').unlink(missing_ok=True)
        (src/'k/rows.rs').unlink(missing_ok=True)
        (src/'local/host.rs').unlink(missing_ok=True)
