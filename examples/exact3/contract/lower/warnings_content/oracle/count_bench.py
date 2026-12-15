"""Run after the full check. Use the uninstrumented ABI for measurements."""
from check import *

d=work/'count_jobs'
assert (work/'content.lsrk').read_text()==library.join(work)
assert (d/'original.rs').read_bytes()==(Path(env['RUST_TREE'])/'contract/lower/src/warnings/counts.rs').read_bytes()
assert (d/'cases.inc').read_bytes()==(oracle/'count_cases.inc').read_bytes()
assert (d/'wc/counts.rs').read_bytes()==b''.join((oracle/'adapter'/f).read_bytes() for f in ['counts.inc','count_driver.inc'])
shutil.copyfile(oracle/'count_bounds.rs',d/'count_bounds.rs')
shutil.copyfile(oracle/'count_bench.rs',d/'measure.rs')
libs={r['target']['name']:Path(f) for r in map(json.loads,(work/'artifacts.jsonl').read_text().splitlines())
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
    output=run(['/usr/bin/time','-l','./measure',arm],d)
    assert hits=={int(output.splitlines()[0])}
    print(arm,'peak RSS',re.search(r'(\d+)\s+maximum resident set size',output)[1],file=sys.stderr)
