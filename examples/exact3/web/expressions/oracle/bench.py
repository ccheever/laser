from pathlib import Path
import json,os,shutil,resource

def benchmark(run,stage,work):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    for name in ['resource.js','number-retain.js','number_rows.rs']:
        shutil.copyfile(src/name,work/name)
    shutil.copyfile('oracle/bench.rs',work/'bench.rs')
    (work/'adapter').mkdir(exist_ok=True)
    shutil.copyfile('oracle/adapter/lib.rs',work/'adapter/lib.rs')
    events=(src/'events.rs').read_text()
    a=events.index('pub(crate) fn replace_once(')
    end=events.index('\n}',a)+2
    (work/'event.rs').write_text(events[a:end])
    run(stage,'rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=expressions',
        '-o',work/'bench',env=dict(os.environ,BINDINGS=str(work/'expressions.rs'),EVENT=str(work/'event.rs')))
    samples=run(stage,work/'bench')
    print('500 resource rewrites per arm, ns, Rust K Rust-control\n'+samples)
    # Measure only the executable in a fresh process, excluding compiler children.
    memory=run(stage,'python3','-c',
        'import resource, subprocess, sys; subprocess.run([sys.argv[1]], stdout=subprocess.DEVNULL, check=True); print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)',work/'bench')
    Path('baseline.json').write_text(json.dumps(dict(workload='500 resource.js rewrites, alternating order',
        ns_rust_k_rust_control=[list(map(int,r.split())) for r in samples.splitlines()],
        combined_peak_rss=int(memory),system=os.uname().sysname,input_bytes=(src/'resource.js').stat().st_size),indent=2)+'\n')
