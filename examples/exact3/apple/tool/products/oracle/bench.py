import json, random, statistics, subprocess, sys, os
from pathlib import Path

def bench(src, build, run, work):
    build(src+"""
@export_abi
pub fn at_products_bench(names, name: Slice[u8]) -> bool:
	facets no_gc, fuel
	return at_products_declared(names:, name:)
""")
    rust=Path(os.environ['RUST_TREE'])/'apple/tool/src/build/products.rs'
    text=rust.read_text()
    (work/'shipping.rs').write_text(text[text.index('pub fn product_directory'):text.index('/// Compile')])
    adapter=Path('oracle/adapter/products.rs').read_text()
    port=adapter[adapter.index('pub(super) fn bytes'):adapter.index('fn source(')]
    (work/'port.rs').write_text(port.replace('pub(super) fn bytes','fn bytes').replace('pub fn product_directory','fn port'))
    (work/'bench.rs').write_bytes(Path('oracle/bench.rs').read_bytes())
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=products','-o','measure'])
    rng=random.Random(193)
    results={}
    for name in ['selection','directory']:
        def measure(arm):
            cmd=['/usr/bin/time','-l' if sys.platform=='darwin' else '-v','./measure',name,arm]
            p=subprocess.run(cmd,cwd=work,capture_output=True,text=True,check=True)
            ns,check=map(int,p.stdout.split())
            row=next(l for l in p.stderr.splitlines() if 'maximum resident set size' in l.lower())
            rss=int(row.split()[0]) if sys.platform=='darwin' else int(row.split()[-1])*1024
            return [ns,rss,check]
        samples=[]
        for i in range(11):
            order=['Rust','K','control']
            if i%2: order.reverse()
            row={key:measure(key) for key in order}
            assert len(set(value[2] for value in row.values()))==1
            samples.append(row)
        ratios=[row['K'][0]/row['Rust'][0] for row in samples]
        med=statistics.median
        boot=sorted(med(rng.choices(ratios,k=len(ratios))) for _ in range(5000))
        results[name]=dict(samples_ns_rss_bytes_check=samples,median_ratio=med(ratios),
            interval=[boot[125],boot[4874]],noise=med(row['control'][0]/row['Rust'][0] for row in samples))
    print(json.dumps(results,indent=2))
