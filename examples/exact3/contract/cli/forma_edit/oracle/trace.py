"""Run each assigned test in isolation and identify successful K calls."""
from stage import *
import collections, hashlib, json, re, shlex, sys
import artifacts, design, install, runtime, suites, vendor

work.mkdir(exist_ok=True,parents=True)
for path in Path('vendor/base').glob('*.lsrk'):shutil.copy(path,work)
vendor.stage_syntax(work)
source='\n'.join(Path(x).read_text() for x in Path('sources.txt').read_text().splitlines())
(work/'forma_edit.lsrk').write_text(source)
build=[os.environ['LASER'],'build','forma_edit.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libforma_edit.a']
subprocess.run(build,check=True,cwd=work)
stage()
stock=runtime.probe(False)
provider=design.build()
build_log=subprocess.check_output(provider,cwd=work,text=True)
print(build_log[:450],flush=True)
generated=design.sweep(artifacts.build())
install.install()
design.attach()
controls=runtime.compare(stock)
if '--suites' in sys.argv:
    integrated={key:suites.execute(key,args) for key,args in [('combined_forms',suites.forms),('combined',suites.cmd)]}
else:integrated={}

bindings={p:p.read_text() for p in (src/'fe.rs',src/'fe_design.rs')}
def instrument(m):
    return m[1]+'''
    if let Some(path)=std::env::var_os("FE_TRACE") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        f.write_all(b"'''+m[2]+'''\\n").unwrap();
    }'''
cmd=['cargo','test','--offline','--locked','-p','contract','--test','it','--no-run','--message-format=json']
env=suites.environment()
try:
    for binding,original in bindings.items():binding.write_text(re.sub(r'(    let st = unsafe \{ laser_((?:cli|forma)_\w+)\(.*\n    LaserError::from_status\(st\)\?;)',instrument,original))
    r=subprocess.run(cmd,cwd=tree,env=env,text=True,stdout=subprocess.PIPE)
    messages=r.stdout
    if r.returncode:
        for line in messages.splitlines():
            msg=json.loads(line).get('message')
            if isinstance(msg,dict):print(msg.get('rendered',''))
        r.check_returncode()
    records=[json.loads(s) for s in messages.splitlines()]
    exe,=[r['executable'] for r in records if r['reason']=='compiler-artifact' and r['target']['name']=='it' and r.get('executable')]
    listing=subprocess.check_output([exe,'--list','forma_rows_','forma_set_param::'],cwd=tree,env=env,text=True)
    names=re.findall(r'^(forma_\w+::\w+): test$',listing,re.M)
    assert names
    report=dict(compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),command=shlex.join(cmd),
        run='it --exact CASE --test-threads=1',cases={},summary={})
    report.update(artifacts_command=shlex.join(artifacts.command),rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
                  provider_sha256=hashlib.sha256((work/'fe_design.lsrk').read_bytes()).hexdigest(),controls=controls,design_sweep=generated,provider_build=shlex.join(provider).replace(os.environ['LASER'],'$LASER'),
                  provider_log=build_log[:450].replace(str(os.environ['LASER_CACHE_DIR']),'$CACHE'),suites=integrated)
    report.update(failed_steps=[],baseline_failures=[])
    if integrated:
        for label,before in [('combined_forms','stock_forms'),('combined','stock')]:
            data=(work/(before+'.log')).read_text(errors='replace')
            base=suites.summary(data)
            base['exit']=101 if base['failed_targets'] else 0
            suites.check_suite(report,label,integrated[label],suites.compare_logs(before,label),base)
        report['same_named_statuses_as_stock']=integrated['combined']['comparison']['named_status_multisets_equal']
    failures=[]
    for name in names:
        dest=work/'trace.log'
        dest.unlink(missing_ok=True)
        run=subprocess.run([exe,'--exact',name,'--test-threads=1'],env=dict(env,FE_TRACE=str(dest)),cwd=tree,
                           text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        log=dest.read_text().splitlines() if dest.exists() else []
        entry=dict(exit=run.returncode,calls=dict(sorted(collections.Counter(log).items())))
        if run.returncode or '1 passed' not in run.stdout:
            failures.append(name)
            entry['output']=run.stdout.replace(str(tree),'$TREE')[-1200:]
        report['cases'][name]=entry
        summary=report['summary'].setdefault(name.split('::')[0],dict(tests=0,observed=0,passed=0))
        summary['tests']+=1
        summary['observed']+=int(bool(log))
        summary['passed']+=int(name not in failures)
    for suite,counts in report['summary'].items():
        cases=[v['calls'] for k,v in report['cases'].items() if k.startswith(suite+'::')]
        counts['shared_calls']={symbol:sum(symbol in case for case in cases)
            for symbol in sorted({sym for case in cases for sym in case if sym.startswith('cli_fe_')})}
        if not counts['shared_calls']:report['failed_steps'].append(suite+' used no shared adapter')
    print(report['summary'])
    if integrated:
        expected=collections.Counter({k:v for k,v in suites.statuses('stock_forms').items() if k[0] in names})
        observed=collections.Counter((name,'FAILED' if name in failures else 'ok') for name in names)
        report['isolated_comparison']=suites.comparison(expected,observed)
        if not report['isolated_comparison']['named_status_multisets_equal']:report['failed_steps'].append('isolated cases differ')
        elif failures:report['baseline_failures'].append('isolated cases')
    elif failures:report['failed_steps'].extend(failures)
    if not any(x['observed'] for x in report['summary'].values()):report['failed_steps'].append('no K calls')
    (here/'trace.json').write_text(json.dumps(report,indent=2)+'\n')
    print('baseline failures',report['baseline_failures'],'discrepancies',report['failed_steps'])
    raise SystemExit(suites.exit_code(report))
finally:
    for binding,original in bindings.items():binding.write_text(original)
