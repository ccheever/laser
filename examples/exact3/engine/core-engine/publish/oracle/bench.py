from pathlib import Path as P
import statistics, random

def bench(work, run):
    src=P('oracle/ack.rs').read_text().split('fn main()')[0]
    (work/'bench.rs').write_text(src+P('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-O','-Awarnings',work/'bench.rs','-L',work/'abi','-lstatic=publish','-o',work/'bench')
    raw=run(work/'bench')
    print(raw)
    details=statistics_for(raw.splitlines()[2:])
    print(details)
    (work/'baseline.txt').write_text('ack cycle, state bytes Rust K, then calls Rust_ns K_ns control_ns checksum\n'+raw+details+'\n')

def integrated(work,run,rust):
    import json
    from adapter.install import patch, package
    build=run('cargo','build','--offline','--locked','--release','-p','exact-scene',
              '--message-format=json',cwd=rust)
    files=[P(f) for line in build.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    scene=next(f for f in files if f.name.startswith('libexact_scene'))
    flags=['-Ldependency='+str(p) for p in sorted({f.parent for f in files})]
    original=(rust/package/'src/publisher.rs').read_text()
    (work/'reference.rs').write_text(original)
    (work/'subject.rs').write_text(patch('publisher',original))
    (work/'measured.rs').write_text(P('oracle/measured.rs').read_text())
    cycle=P('oracle/cycle.rs').read_text()
    (work/'cycles.rs').write_text(''.join(cycle.replace('NAME',name).replace('MODULE',module)
        for name,module in [('rust_cycle','reference'),('k_cycle','subject')]))
    common=['rustc','--edition=2021','-O','-Cpanic=abort','-Awarnings']
    run(*common,'--crate-type=rlib','--crate-name=publish_k',work/'abi/publish.rs',
        '-L',work/'abi','-lstatic=publish','-o',work/'libpublish_k.rlib')
    run(*common,work/'measured.rs',*flags,'--extern','exact_scene='+str(scene),
        '--extern','publish_k='+str(work/'libpublish_k.rlib'),'-o',work/'measured')
    raw=run(work/'measured')
    print(raw)
    result=statistics_for(raw.splitlines()[3:])
    print(result)
    (work/'publication.txt').write_text('Rust then K: checksum, Rust allocations and cumulative bytes. Paired cycles, Rust ns, K ns, Rust repeat ns, checksum.\n'+raw+result+'\n')

def statistics_for(lines):
    rows=[list(map(int,row.split())) for row in lines]
    rng=random.Random(73)
    def summary(col):
        ratios=[row[col]/row[1] for row in rows]
        sampling=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for _ in range(5000))
        return [round(v,4) for v in [statistics.median(ratios),sampling[125],sampling[4874]]]
    return f'K/Rust {summary(2)} Rust control/Rust {summary(3)}'
