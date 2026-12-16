import gzip, re, json, os, platform, subprocess, sys, tempfile
from pathlib import Path
from collections import Counter

env=os.environ
for key in ('CARGO_TARGET_DIR','LASER_CACHE_DIR','RUST_TREE'):
    if env.get(key): env[key]=str(Path(env[key]).resolve())
for control in ['AST_CASE','AST_FOCUS','AST_WATCH','AST_SKIP','AST_REPLACE']:
    env.pop(control,None)
root=Path(__file__).resolve().parents[1]
work=Path(env['CARGO_TARGET_DIR']).resolve()/'ast_work'
work.mkdir(parents=True,exist_ok=True)
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
if mode not in ('check','harvest','replay','portable','differential','build','bench'):
    raise SystemExit('unknown check mode')
if mode!='replay':
    env.pop('AST_ONLY',None)
evidence=dict(compiler=env['K_PIN'],reference=env['EXACT3_PIN'],host=platform.platform(),
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),checks=[])
if mode=='check':
    from mutation_inputs import verify, verify_loans
    evidence['mutation_history']=verify(root,env['K_PIN'])
    evidence['loan_mutation_history']=verify_loans(root,env['K_PIN'])
snapshots=sorted((root.parent.parent/'base/snapshot').glob('[0-9][0-9][0-9]'))
assert snapshots  # check.sh verifies file contents against the newest published snapshot.
evidence['base']=dict(snapshot=snapshots[-1].name,files=sorted(p.name for p in (root/'vendor/base').glob('*.lsrk')))
evidence['base']['libm']=sorted(p.name for p in (root/'vendor/vector/libm').glob('*.lsrk'))
def run(*args, cwd=root, capture=False, fail=False, log=None):
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE if capture or log else None,stderr=subprocess.STDOUT if log else None)
    if log:
        (work/log).write_text(p.stdout)
    if (p.returncode==0)==fail:
        print((p.stdout or '')[-2500:])
        raise SystemExit(f'unexpected exit {p.returncode} running {args[0:3]}')
    return p.stdout or ''

def join(dest, vectors=None):
    run(sys.executable,'oracle/replay.py',dest,*([vectors] if vectors else []))

def replay_tests(path):
    report=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000',log='replay.log'))
    assert report['ok'] and report['test_report_version']==2
    assert not report['failed'] and not report['entry_errors'] and not report['fuel_exhausted']
    entry,=report['entries']
    assert Path(entry['path']).resolve()==path.resolve()
    assert entry['status']=='complete' and not entry['error']
    names=re.findall(r'pub fn (test_ast_\w+)\(',path.read_text())
    assert report['passed']==len(names)>0
    assert sorted(t['name'] for t in entry['tests'])==sorted(names)
    assert all(t['status']=='passed' for t in entry['tests'])
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    print(report['passed'],'passed',report['arms'],flush=True)
    return report

def raw_names(output):
    status,=[row.split('\t')[1] for row in output.splitlines() if row.startswith('RAW_NAMES\t')]
    assert status in ('passed','skipped EILSEQ')
    return status

vectors=root/'oracle/vectors.tsv'
if mode=='replay':
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        replay=Path(tmp)/'probe.lsrk'
        join(replay,vectors)
        replay_tests(replay)
    sys.exit()

library=work/'ast.lsrk'
join(library)
run(laser,'check',library,log='check.log')
run(laser,'build',library,'--release','--lean','--emit-abi',work,'--static-lib',work/'libast.a',log='build.log')
from bypass import instrument,withhold,entries,witnesses,require
(work/'watched.rs').write_text(instrument((work/'ast.rs').read_text()))
run('rustc','--edition=2021','--crate-name','ast','--crate-type=rlib',work/'watched.rs','-L',work,'-lstatic=ast','-o',work/'libast.rlib')
evidence['checks'].append(dict(rung=1,command='laser build ast.lsrk --release --lean --emit-abi . --static-lib libast.a',libraries=1))
if mode=='build':
    sys.exit()
if mode=='check':
    from loan_check import check_loans, compare_loans
    evidence['shared']=check_loans(root,work)
if mode!='portable':
    rust=Path(env['RUST_TREE']).resolve()
    env['AST_CASES']=str(rust/'apple/stamp/tests/stamp_tests.rs')
    cargo=['cargo','rustc','--offline','--locked','-p','exact-apple-stamp','--lib','--message-format=json','--','-Copt-level=3']
    run('rustc','--edition=2021','-O','oracle/unicode.rs','-o',work/'unicode')
    assert run(work/'unicode',capture=True)==(root/'unicode.lsrk').read_text()
    evidence['unicode']='rustc -O oracle/unicode.rs && unicode (compare all ranges)'
    from fixtures import fixtures
    fixture_counts=fixtures(rust,work)
    # Keep the two graphs independent even when package IDs are identical.
    target=env['CARGO_TARGET_DIR']
    env['CARGO_TARGET_DIR']=str((Path(target)/'ast-reference').resolve())
    artifacts=run(*cargo,cwd=rust,capture=True)
    env['CARGO_TARGET_DIR']=target
    generated=[Path(m['out_dir'])/'manifest_impact.rs' for m in map(json.loads,artifacts.splitlines())
               if m.get('out_dir') and 'exact-apple-stamp' in m['package_id']]
    reference,=generated
    source=work/'manifest_impact.rs'
    run('rustc','--edition=2021','oracle/adapter/constants.rs','--extern',f'ast={work}/libast.rlib','-o',work/'constants')
    watch=work/'build-observed.txt'
    watch.unlink(missing_ok=True)
    env['AST_WATCH']=str(watch)
    run(work/'constants',source,capture=True)
    del env['AST_WATCH']
    calls=witnesses(watch)
    require(calls,{'ast_generate','ast_label','ast_io_label','ast_impact_encode'})
    assert source.read_bytes()==reference.read_bytes()
    evidence['generation']=dict(command="constants manifest_impact.rs (byte comparison with Cargo build script)",bytes=source.stat().st_size,withheld=withhold(work,work/'constants',calls))
    def link(artifacts,exe,integrated=False):
        libs={}
        dirs=set()
        for line in artifacts.splitlines():
            msg=json.loads(line)
            if msg['reason']=='compiler-message':
                print(msg['message']['rendered'])
            for filename in msg.get('filenames', []):
                path=Path(filename)
                dirs.add(path.parent)
                if path.suffix=='.rlib':
                    libs[msg['target']['name']]=path
        deps=[f'-Ldependency={d}' for d in sorted(dirs)]
        for name in 'exact_apple_stamp libc serde exact_vector exact_plan exact_core_plan exact_schema exact_module_schema exact_toolchain_api contract tempfile serde_json sha2 exact_plan_kernel_helpers'.split():
            deps+=['--extern',f'{name}={libs[name]}']
        if integrated:
            deps+=['--extern','ast='+str(libs['ast']),'-Lnative='+str(work)]
        run('rustc','--edition=2021','-Cstrip=debuginfo','-Aunused_imports',*(['-O'] if mode=='bench' else []),*deps,*([] if integrated else ['--extern',f'ast={work}/libast.rlib']),'oracle/harvest.rs','-o',exe)
        return libs,deps
    exe=work/'harvest'
    rust_libs,rust_deps=link(artifacts,exe)
    if mode=='check':
        evidence['shared']['rust_comparisons']=compare_loans(root,work,rust_deps,run)
    if mode=='bench':
        import resource
        pairs=[]
        print('manifest impacts, ns and peak process RSS (KiB on Linux, bytes on Darwin)')
        for i in range(7):
            pair={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                with tempfile.TemporaryFile() as f:
                    p=subprocess.Popen([exe,arm],stdout=f)
                    _,status,usage=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                    assert p.returncode==0
                    f.seek(0)
                    ns,n,total=map(int,f.read().split())
                pair[arm]=dict(ns=ns,rss=usage.ru_maxrss,calls=n,checksum=total)
            assert pair['k']['checksum']==pair['rust']['checksum']
            print(pair)
            pairs.append(pair)
        (work/'baseline.json').write_text(json.dumps(dict(host=platform.platform(),pairs=pairs),indent=2)+'\n')
        sys.exit()
    
    trace=Path(env['AST_TRACE'])
    trace.unlink(missing_ok=True)
    stdout=run(exe,capture=True)
    evidence["raw_names"]=raw_names(stdout)
    indices=[line for line in stdout.splitlines() if line.startswith("INDEX\t")]
    assert indices and any("Ok(" in line for line in indices) and any("Err(" in line for line in indices)
    (work/'indices.txt').write_text('\n'.join(indices)+'\n')
    evidence['impact_indices']=indices
    actual=''.join(line[2:] for line in stdout.splitlines(keepends=True) if line.startswith('V\t'))
    trace_rows=Counter(json.loads(row)[0] for row in trace.read_text().splitlines())
    assert trace_rows['case']==sum(fixture_counts.values())
    evidence['harvest']=trace_rows
    (work/'vectors.tsv').write_text(actual)
    if mode=='harvest':
        sys.exit()
    assert trace.read_bytes()==gzip.decompress((root/'oracle/trace.jsonl.gz').read_bytes()), 'trace differs'
    assert actual==vectors.read_text(), 'Rust vectors differ, compare with ast_work/vectors.tsv'
    counts=Counter(line.split('\t')[0] for line in actual.splitlines())
    evidence['checks'].append(dict(rung=2,commands=[' '.join(cargo),'rustc oracle/harvest.rs','harvest (compare vectors and trace)'],vectors=counts))
else:
    counts=Counter(line.split('\t')[0] for line in vectors.read_text().splitlines())
    evidence['reference_run']='committed vectors only'
replay=work/'suite.lsrk'
join(replay,vectors)
report=replay_tests(replay)
tests=report['passed']
evidence['checks'].append(dict(rung=2,command='laser test suite.lsrk --json --native-timeout-ms 3600000',test_report_version=report['test_report_version'],tests=tests,vectors=counts,arms=report['arms']))
for target in ['native64','wasm32']:
    info=json.loads(run(laser,'verify',library,'--target='+target,'--lean','--json',capture=True))
    approved=info['lean_approved_sites']
    residual=info['lean_total_sites']-approved
    evidence['checks'].append(dict(rung=1,command=f'laser verify ast.lsrk --target={target} --lean --json',approved=approved,residual=residual))
run(laser,'build',replay,'--release','--lean','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',work/'suite.wasm',log='wasm.log')
run('node','oracle/run.js',work/'suite.wasm',str(tests))
evidence['checks'].append(dict(rung=2,command='laser build suite.lsrk --release --lean --target=wasm32 && node oracle/run.js suite.wasm',tests=tests))
from seeds import seeded
evidence['checks'].append(dict(rung=2,command='./check.sh seeds',refusals=seeded(root,work,laser)))
if mode=='check':
    # Serialize replacement of the disposable workspace with longer dependent runs.
    import fcntl
    lock=(work/"integration.lock").open("a")
    fcntl.flock(lock,fcntl.LOCK_EX)
    from integration import integration
    checks=integration()
    assert all(row['exit']==0 for row in checks) and checks[0]['passed']==sum(fixture_counts.values()) and checks[1]['passed']>0,checks
    import csv
    with (root/'coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    assert len(rows)==len(set(row['rust_path'] for row in rows))
    scope=rust/'apple/stamp'
    expected={str(p.relative_to(rust)) for p in [scope/'build.rs',*scope.glob('src/**/*.rs'),*scope.glob('tests/**/*.rs')]}
    assert expected=={r['rust_path'] for r in rows}
    for row in rows:
        assert (rust/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines']),row
        assert (row['kind']=='test')==(row['status']=='replayed'),row
        assert all((root/p).is_file() for p in row['k_paths'].split()),row
        assert int(row['rung'])==(3 if row['status']=='complete' else 2),row
    complete=[r['rust_path'] for r in rows if r['status']=='complete']
    evidence['integration']=dict(rung=3,files=complete,whole_crate=False,scope='Complete rows through mixed adapter. Separate Apple Tool library failures in oracle/dependent-failures.txt.',checks=checks)
    env['AST_LINK']=str(work)
    overlay=work/'overlay'
    cmd=['cargo','build','--offline','--locked','-p','exact-apple-stamp','--message-format=json']
    adapted=work/'adapted'
    link(run(*cmd,cwd=overlay,capture=True),adapted,True)
    env['AST_TRACE']=str(work/'adapted.jsonl')
    compared=Path(env['AST_TRACE'])
    compared.unlink(missing_ok=True)
    watch=work/'observed.txt'
    watch.unlink(missing_ok=True)
    env['AST_WATCH']=str(watch)
    output=run(adapted,capture=True)
    assert raw_names(output)==evidence["raw_names"]
    assert [line for line in output.splitlines() if line.startswith("INDEX\t")]==indices
    del env['AST_WATCH']
    calls=witnesses(watch)
    require(calls,entries())
    from bypass import audit_callers
    evidence['integration']['inventory']=audit_callers(overlay/'apple/stamp/src')
    evidence['integration']['witnesses']=calls
    from generated import compare
    evidence['generated']=compare(work,rust_libs,rust_deps)
    evidence['integration']['withheld']=withhold(work,adapted,calls)
    assert ''.join(row[2:] for row in output.splitlines(keepends=True) if row.startswith('V\t'))==actual,'adapter vectors differ'
    assert compared.read_bytes()==trace.read_bytes(),'adapter trace differs'
    evidence['integration'].update(differential_commands=[' '.join(cmd),'rustc oracle/harvest.rs','adapted (compare vectors and trace)'],trace=trace_rows,vectors=sum(counts.values()))
dest=work/('evidence.json' if mode=='check' else mode+'.json')
dest.write_text(json.dumps(evidence,indent=2)+'\n')
print(counts)
print('Evidence written to',dest)
