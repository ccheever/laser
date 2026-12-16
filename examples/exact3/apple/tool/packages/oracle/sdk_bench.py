"""Run after the full check in the same target directory."""
import hashlib, json, os, random, statistics, subprocess
from pathlib import Path
from ownership import block

work=Path(os.environ["CARGO_TARGET_DIR"])/'packages'
sdk=(Path(os.environ["RUST_TREE"])/'apple/tool/src/build/native_views/sdk.rs').read_text()
bridge=Path('oracle/adapter/bridge.rs').read_text()
original=block(sdk,'#[derive(Clone, Default)]','pub(super) fn entries')+block(sdk,'fn unique(', 'impl Graph')
bridge=bridge[bridge.index('pub(super) fn write'):]
code=Path('oracle/sdk_bench.rs').read_text().replace('BRIDGE',bridge).replace(
    'ADAPTER',Path('oracle/adapter/sdk.rs').read_text()).replace('ORIGINAL',original.replace('pub(super) struct','struct'))
(work/'sdk_bench.rs').write_text(code)

def execute(flags):
    subprocess.run(['rustc','--edition=2021','-O','sdk_bench.rs','-L','.','-lstatic=packages',*flags],cwd=work,check=True)
    return [json.loads(s) for s in subprocess.check_output(['./sdk_bench'],cwd=work,text=True).splitlines()]

samples=execute([])
memory=execute(['--cfg','meter'])
rng=random.Random(1024)
def interval(xs):
    m=statistics.median
    dist=sorted(m(rng.choices(xs,k=len(xs))) for _ in range(4000))
    return [dist[99],m(xs),dist[3900]]
out=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
    linked_sha256=hashlib.sha256((work/'linked/packages.lsrk').read_bytes()).hexdigest(),
    columns=['K','shipping Rust','repeat Rust'],units='ns for batch, bytes for graph and allocator requests',sizes={})
for n,k,r in memory:
    rows=[s for size,reps,s in samples if n==size]
    assert len(rows)==17
    out['sizes'][n]=dict(graphs_per_batch=12000//n,samples=rows,
        ratio=interval([a/b for a,b,c in rows]),repeat=interval([c/b for a,b,c in rows]),
        inline_retained_peak=dict(K=k,Rust=r))
    print(n,out['sizes'][n]['ratio'],k,r)
Path("sdk-baseline.json").write_text(json.dumps(out,indent=2)+'\n')
