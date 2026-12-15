import json, os, platform, shutil, statistics, subprocess

def measure(run,work,oracle,src,flags=(),workload="lit.wgsl"):
    shutil.copy(src/'text.rs',work)
    shutil.copy(src/'lit.wgsl',work)
    shutil.copy(oracle/'bench.rs',work)
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g3_native',
        'abi/g3.rs','-Lnative=.','-lstatic=g3','-o','libg3_native.rlib')
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *flags,'--extern','k=libg3_native.rlib','bench.rs','-o','bench')
    raw=run('./bench')
    print(raw,end='')
    samples=[list(map(int,row.split(','))) for row in raw.splitlines()[2:]]
    assert len(samples)==11
    diffs=sorted(100*(r[2]/r[1]-1) for r in samples)
    rss={}
    for index,label in enumerate(['rust','k','typed_rust']):
        proc=subprocess.Popen(['./bench',str(index)],cwd=work)
        _,rc,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(rc)
        assert proc.returncode==0
        rss[label]=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024)
    summary=dict(workload=workload,host=platform.platform(),rustc=run('rustc','--version').strip(),
                 compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],exact3=os.environ['EXACT3_PIN'],
                 peak_rss_bytes=rss,median_ns=[statistics.median(r[i] for r in samples) for i in range(1,5)],
                 paired_change_pct=[diffs[i] for i in (2,5,8)],
                 noise_pct=statistics.median(100*(r[4]/r[1]-1) for r in samples),raw=raw.splitlines())
    print(json.dumps(summary,indent=2))
    (work/'bench.json').write_text(json.dumps(summary,indent=2)+'\n')
