"""After the paired suites, exercise the driver's two staged calls in the scratch crate.

This is a dependency probe. It does not replace a parser, lowerer or runner.
The parent check holds the checkout lock until the files are restored.
"""
from pathlib import Path
import collections, hashlib, json, os, re, subprocess, sys

root=Path.cwd()
driver=root.parent/'driver'
rust=Path(os.environ['RUST_TREE']).resolve()
w=Path(os.environ['EMIT_WORK'])
tree=w/'tree'
assert (tree/'.cli-scratch-copy').is_file(), 'run ./check.sh first'
shared=driver/'oracle/adapter'
sys.path[:0]=[str(root/'oracle'),str(shared)]
from adapter.install import config
from overlay import entries, replace

cross=w/'cross'
d=cross/'driver'
d.mkdir(parents=True,exist_ok=True)
os.environ.update(CARGO_TARGET_DIR=str(cross),CARGO_PROFILE_TEST_DEBUG='0',
                  TMPDIR=str(w/'fixtures'),PYTHONDONTWRITEBYTECODE='1')
subprocess.run([sys.executable,'-B',driver/'oracle/stage.py'],check=True)
args=['build','driver.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdriver.a']
log=subprocess.check_output([os.environ['LASER'],*args],cwd=d,stderr=subprocess.STDOUT,text=True)
print(log[:240])
approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())

# Trace the real call, inside the generated binding. Select a single invalid
# stage before and after it for the two independent negative controls.
bindings=(d/'abi/driver.rs').read_text()
begin=bindings.index('pub fn cli_driver_compile(')
end=bindings.index('\n}',begin)
body=bindings[begin:end]
start=body.index('    let st = unsafe')
stop=body.index('    Ok(out_ret)')
body=body[:start]+'''    let fault=std::env::var("DRIVER_CONTROL").unwrap_or_default();
    if fault=="skip" { dst[0]=2; return Ok(2); }
'''+body[start:stop]+'''    use std::io::Write;
    let mut log=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("DRIVER_TRACE").unwrap()).unwrap();
    writeln!(log,"{} {} {}",std::thread::current().name().unwrap(),mode,out_ret).unwrap();
    if fault=="change" { dst[0]=2; return Ok(2); }
'''+body[stop:]
(d/'traced.rs').write_text(bindings[:begin]+body+bindings[end:])
subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                'traced.rs','-L','native=.','-lstatic=driver','-o','libcli_k.rlib'],cwd=d,check=True)
os.environ.update(CARGO_TARGET_DIR=str(tree/'target'),CLI_WORK=str(d),
                  RUSTC_WRAPPER=str(root.parent/'oracle/adapter/compiler.py'))
cmd=['cargo','test','--offline','--locked',*config,'-p','contract','--test','it','--',
     'typescript_refusals::','typescript::unknown_handlers_continue','--test-threads=1']
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
report=dict(compiler=os.environ['K_PIN'],rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            exact3=(Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
            driver_sha256=sha(d/'driver.lsrk'), adapter_sha256=sha(shared/'compile.rs'),
            build=['$LASER',*args],approved=approved,residual=total-approved,command=cmd,runs={})
expected=set()
for module in ['typescript','typescript_refusals']:
    file=Path('contract/cli/tests/it')/(module+'.rs')
    assert sha(tree/file)==sha(rust/file)
    for name in re.findall(r'#\[test\]\s*fn (\w+)\(',(rust/file).read_text()):
        if module=='typescript_refusals' or name.startswith('unknown_handlers_continue'):
            expected.add(module+'::'+name)
src=tree/'contract/cli/src'
stock=rust/'contract/cli/src'
# Leave emitter behavior entirely stock for this independent driver probe.
originals=['lib.rs','rust.rs','typescript.rs','module_rust.rs','symbols/types.rs']
saved={file:(src/file).read_bytes() for file in originals}
assert not (src/'driver.rs').exists()
try:
    for file in originals[1:]:
        (src/file).write_bytes((stock/file).read_bytes())
    code=(stock/'lib.rs').read_text()
    for name in ['compile','compile_path_source_all']:
        code=replace(code,name,entries[name])
    (src/'lib.rs').write_text(code+'\nmod driver;\n// '+sha(d/'libcli_k.rlib')+'\n')
    (src/'driver.rs').write_bytes((shared/'compile.rs').read_bytes())
    for phase in ('actual','skip','change'):
        trace=d/(phase+'.trace')
        trace.write_text('')
        path=d/(phase+'.log')
        with path.open('w') as out:
            rc=subprocess.call(cmd,cwd=tree,stdout=out,stderr=subprocess.STDOUT,
                     env={**os.environ,'DRIVER_CONTROL':phase,'DRIVER_TRACE':str(trace)})
        tests=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',path.read_text(),re.M))
        counts=collections.defaultdict(collections.Counter)
        for line in trace.read_text().splitlines():
            case,mode,stage=line.split()
            assert mode==('4' if case.startswith('typescript::') else '0')
            counts[case][stage]+=1
        report['runs'][phase]=dict(exit=rc,tests=tests,stages=counts)
        print(phase,rc,tests,flush=True)
        assert expected and set(tests)==expected, path.read_text()[-1400:]
        assert set(tests.values())==({'ok'} if phase=='actual' else {'FAILED'})
        assert rc==(0 if phase=='actual' else 101)
        assert set(counts)==(set() if phase=='skip' else expected)
        if phase=='actual':
            for case,stages in counts.items():
                assert stages['11' if case.startswith('typescript::') else '12']>0
                assert stages['0']+stages['1']>0
finally:
    for file,data in saved.items(): (src/file).write_bytes(data)
    (src/'driver.rs').unlink(missing_ok=True)
    (w/'driver-cases.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
