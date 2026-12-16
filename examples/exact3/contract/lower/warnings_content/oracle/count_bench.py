"""Run after the full check. Use the uninstrumented ABI for measurements."""
from check import *

d=work/'count_jobs'
assert (work/'content.lsrk').read_text()==library.join(work)
assert (d/'original.rs').read_bytes()==(Path(env['RUST_TREE'])/'contract/lower/src/warnings/counts.rs').read_bytes()
assert (d/'cases.inc').read_bytes()==(oracle/'count_cases.inc').read_bytes()
assert (d/'wc/counts.rs').read_bytes()==b''.join((oracle/'adapter'/f).read_bytes() for f in ['counts.inc','count_driver.inc'])
shutil.copyfile(oracle/'count_bounds.rs',d/'count_bounds.rs')
shutil.copyfile(oracle/'count_bench.rs',d/'measure.rs')
# A later stock Cargo build may overwrite the release rlib at the same
# path. Reacquire the checked bridge's artifacts before linking the timer.
env['CARGO_PROFILE_RELEASE_LTO']='false'
loan=work/'types-loan'/'overlay'
assert (loan/'contract/types/src/lib.rs').read_bytes()==(
    (Path(env['RUST_TREE'])/'contract/types/src/lib.rs').read_bytes()+
    (oracle/'adapter/checked_bridge.inc').read_bytes())
raw=run(['cargo','build','--offline','--locked','-p','contract-lower','--release','--message-format=json'],loan)
libs={r['target']['name']:Path(f) for r in map(json.loads,raw.splitlines())
      if r['reason']=='compiler-artifact' for f in r['filenames'] if f.endswith(('.rlib','.so','.dylib'))}
args=['rustc','--edition=2021','-Cpanic=abort','-O','-Awarnings','measure.rs','-L..','-lstatic=content']
for directory in sorted({p.parent for p in libs.values()}):
    args+=['-L','dependency='+str(directory)]
for name in ['contract_lower','contract_syntax','contract_types']:
    args+=['--extern',name+'='+str(libs[name])]
run(args,d)
print(run(['./measure','bounds'],d),end='',file=sys.stderr)
samples=run(['./measure'],d)
print(samples,end='')
hits={int(row.split()[-1]) for row in samples.splitlines()}
for arm in ['Rust','K']:
    # wait4 reports this child only. Darwin counts bytes, Linux KiB.
    with (d/'hits.txt').open('w') as stream:
        child=subprocess.Popen(['./measure',arm],cwd=d,stdout=stream)
        _,code,usage=os.wait4(child.pid,0)
        child.returncode=os.waitstatus_to_exitcode(code)
    assert child.returncode==0 and hits=={int((d/'hits.txt').read_text())}
    print(arm,'peak RSS',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),file=sys.stderr)
