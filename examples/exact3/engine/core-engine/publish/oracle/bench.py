from pathlib import Path as P
import statistics, random

def bench(work, run):
    src=P('oracle/ack.rs').read_text().split('fn main()')[0]
    (work/'bench.rs').write_text(src+P('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-O','-Awarnings',work/'bench.rs','-L',work/'abi','-lstatic=publish','-o',work/'bench')
    raw=run(work/'bench')
    print(raw)
    rows=[list(map(int,row.split())) for row in raw.splitlines()[2:]]
    rng=random.Random(73)
    def summary(col):
        ratios=[row[col]/row[1] for row in rows]
        sampling=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for _ in range(5000))
        return [round(v,4) for v in [statistics.median(ratios),sampling[125],sampling[4874]]]
    details=f'K/Rust {summary(2)} Rust control/Rust {summary(3)}'
    print(details)
    P('baseline.txt').write_text('ack cycle, state bytes Rust K, then calls Rust_ns K_ns control_ns checksum\n'+raw+details+'\n')
