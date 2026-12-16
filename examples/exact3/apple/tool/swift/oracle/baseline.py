from pathlib import Path
import random, statistics

def benchmark(tree, work, run):
    src=(tree/'apple/tool/src/build/swift_hooks.rs').read_text()
    a=src.index("pub fn scene_catalogue(")
    (work/'catalogue.rs').write_text(src[a:src.index('\n}',a)+2])
    (work/'bench.rs').write_bytes(Path('oracle/bench.rs').read_bytes())
    run("rustc","--edition=2021","-O","bench.rs","-L",".","-lstatic=swiftk")
    samples=run('./bench')
    print(samples)
    Path('oracle/pairs.csv').write_text(samples)
    rng=random.Random(10)
    for i in (1,2):
        ratios=[float(row[i])/float(row[0]) for row in [s.split(',') for s in samples.splitlines()[1:]]]
        interval=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(5000))
        print(['','K/Rust','control/Rust'][i], statistics.median(ratios),interval[125],interval[4874])
