"""Measure installed package map conversion and the original owned-map updates."""
from pathlib import Path
import os,hashlib,json,statistics,random,subprocess
from ownership import block
w=Path(os.environ['CARGO_TARGET_DIR'])/'packages'
local=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/local.rs').read_text()
installed=(w/'tree/apple/tool/src/build/native_views/local.rs').read_text()
bridge=Path('oracle/adapter/bridge.rs').read_text()
text=Path('oracle/map_bench.rs').read_text()
for key,value in [
    ('METER',block(Path('oracle/sdk_bench.rs').read_text(),'#[cfg(meter)]','#[cfg(not(meter))]')),
    ('BRIDGE',Path('oracle/adapter/frames.rs').read_text()+bridge[bridge.index('pub(super) fn write'):]),
    ('FRAMING',block(installed,'fn provider_bytes','fn next_path')+block(installed,'fn next_text','\n}').rstrip()+'\n}'),
    ('ADAPTER_ACCESS',block(installed,'        for (k,v) in access.purposes','        let folder=app.join')),
    ('ADAPTER',block(installed,'fn package_job','fn initial_flags')+block(installed,'fn emit_maps',"impl Build<'_>")),
    ('ACCESS_BODY',block(local,'        result.purposes.extend(', '        let grants = access')),
    ('RETAIN_BODY',block(local,'    result\n        .routes','    result.receipt = '))]:
    assert key in text
    text=text.replace(key,value)
(w/'map_bench.rs').write_text(text)
def run(flags):
    subprocess.run(['rustc','-Awarnings','--edition=2021','-O',*flags,'map_bench.rs','-L','.','-lstatic=packages'],cwd=w,check=True)
    return [json.loads(line) for line in subprocess.check_output(['./map_bench'],cwd=w,text=True).splitlines()]
samples=run([])
meter=run(['--cfg','meter'])
rng=random.Random(1024)
results={}
for n,k,r in meter:
    pairs=[[a,b] for size,count,a,b in samples if size==n]
    assert len(pairs)==17
    ratios=[a/b for a,b in pairs]
    m=statistics.median
    dist=sorted(m(rng.choices(ratios,k=len(pairs))) for _ in range(4000))
    results[n]=dict(snapshots_per_batch=12000//n,pairs_ns=pairs,ratio=[dist[99],m(ratios),dist[3900]],inline_retained_peak=[k,r])
    print(n,results[n]['ratio'],k,r)
data=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],columns=['K with adapter','shipping Rust body'],
          source_sha256=hashlib.sha256(text.encode()).hexdigest(),linked_sha256=hashlib.sha256((w/'linked/packages.lsrk').read_bytes()).hexdigest(),sizes=results)
Path('map-baseline.json').write_text(json.dumps(data,indent=2)+'\n')
