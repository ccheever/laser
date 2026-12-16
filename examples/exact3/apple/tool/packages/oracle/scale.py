import json,os,random,shutil,statistics
from pathlib import Path
from ownership import block

def measure(work,run):
    src=Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views'
    code=Path('oracle/scale.rs').read_text()
    for name,body in [
        ('DIRECTORY_DRIVER',Path('oracle/adapter/directory.rs').read_text()),
        ('INTERFACE_DRIVER',Path('oracle/adapter/interfaces.rs').read_text()),
        ('DISCOVERY_BODY',block(src.with_suffix('.rs').read_text(),'pub fn discover_swift_sources','/// Discover and validate')),
        ('SDK_ENTRIES',block((src/'sdk.rs').read_text(),'pub(super) fn entries','fn unique(')),
        ('INTERFACE_BODY',block((src/'reuse.rs').read_text(),'    let api = out.join("HostAPI")','    let mut command = Vec::new()'))]:
        assert name in code
        code=code.replace(name,body)
    (work/'scale.rs').write_text(code)
    root=work/'scale'
    if root.exists():shutil.rmtree(root)
    root.mkdir()
    run(['rustc','--edition=2021','-O','scale.rs','-L','.','-lstatic=packages','-o','scale_probe'])
    out=run(['./scale_probe'])
    sizes={}
    for line in out.splitlines():
        tag,n,k,r=line.split()
        sizes.setdefault(tag,{}).setdefault(n,{'pairs_ns':[]})['pairs_ns'].append([int(k),int(r)])
    assert set(sizes)=={'interfaces','deep','discovery','entries'}
    rng=random.Random(1024)
    m=statistics.median
    for name,group in sizes.items():
        for n,result in group.items():
            pairs=result['pairs_ns']
            rs=[a/b for a,b in pairs]
            dist=sorted(m(rng.choices(rs,k=len(rs))) for _ in range(4000))
            result.update(medians_ns=[m(v) for v in zip(*pairs)],ratio=[dist[99],m(rs),dist[3900]])
            print(name,n,result['medians_ns'],flush=True)
    for tag in ['entries','discovery']:
        assert set(sizes[tag])=={'200','1000','3000'}
    shutil.rmtree(root)
    return dict(columns=['K','Rust'],results=sizes)
