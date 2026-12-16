"""Paired process timings for the seven original image publisher cases.

Run after sourcing lane-env.sh. Build both publishers with the same Cargo
dependency graph and use uninstrumented generated bindings for measurement.
"""
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys
import tempfile
import time

os.environ.setdefault('RUST_TREE',str(Path(os.environ['LANE_ROOT'])/'rust'))
base=Path(os.environ['CARGO_TARGET_DIR'])/'at_sources'
base.mkdir(exist_ok=True)
os.environ.update(TMPDIR=str(base),CARGO_NET_OFFLINE='true',
                  CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
import providers as p

def pair(folder,flags,libs):
    p.publisher(folder,flags,libs)
    import integration
    # Rebuild without the trace hooks or altered-reply branches. The compare
    # step above built both stock and K-generated include files and checked equality.
    os.environ['AIM_ABI']=str(folder/'abi/images.rs')
    os.environ['AIM_STORE']=str(folder/'storeabi/store.rs')
    flags=[*flags,'-O']
    deps='exact_apple_tool exact_apple_images exact_apple_session contract exact_scene exact_scene_images exact_engine_api exact_image_api serde_json'
    cases=sorted(p.report['publisher']['refused'])
    assert len(cases)==7
    arms=[]
    for name in ['stock','adapter']:
        site=(p.tree if name=='stock' else folder)/'apple/images'
        lib=folder/('lib'+name+'.rlib')
        os.environ.update(CARGO_MANIFEST_DIR=str(p.tree/'apple/images'),OUT_DIR=str(folder/(name+'_out')))
        link=[] if name=='stock' else ['-L',folder,'-lstatic=images','-lstatic=store']
        p.run(*flags,'--crate-name','exact_apple_images','--crate-type=rlib',*link,
              *p.extern(libs,integration.deps),site/'src/lib.rs','-o',lib)
        os.environ['CARGO_MANIFEST_DIR']=str(p.tree/'apple/tool')
        out=folder/('run_'+name)
        p.run(*flags,'--test',folder/'publisher.rs',*p.extern({**libs,'exact_apple_images':lib},deps),
              '-L',folder,'-o',out)
        args=[str(out),'--test-threads=1','--exact',*cases]
        assert p.names(p.run(*args,cwd=p.tree/'apple/tool'))==cases
        arms.append(args)
    return cases,arms

def sample(args):
    # wait4 reports this process's peak, excluding the build and sibling arms.
    start=time.perf_counter_ns()
    with subprocess.Popen(args,cwd=p.tree/'apple/tool',stdout=subprocess.DEVNULL) as child:
        pid,status,usage=os.wait4(child.pid,0)
        elapsed=time.perf_counter_ns()-start
        child.returncode=os.waitstatus_to_exitcode(status)
        assert pid==child.pid and child.returncode==0
    peak=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    return elapsed,peak

def measure(arms):
    rows=[]
    for i in range(23):
        row=[None]*3
        for index in ([0,1,2] if i%2==0 else [1,0,2]):
            row[index]=sample(arms[index%2])
        if i>=2: rows.append(row)
    rng=random.Random(402)
    delta=[100*(k[0]/r[0]-1) for r,k,_ in rows]
    draws=sorted(statistics.median(rng.choices(delta,k=len(rows))) for _ in range(5000))
    def medians(column):
        return [statistics.median(r[i][column] for r in rows) for i in range(3)]
    return dict(order=['rust','k','rust_control'],units=['elapsed_ns','peak_rss_bytes'],
                rows=rows,median_ns=medians(0),median_peak_bytes=medians(1),
                median_pct=statistics.median(delta),bootstrap95_pct=[draws[125],draws[4874]],
                rust_control_pct=statistics.median(100*(c[0]/r[0]-1) for r,k,c in rows))

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=base) as tmp:
        flags,libs=p.resolve()
        cases,arms=pair(Path(tmp),flags,libs)
        data=measure(arms)
        data.update(cases=cases,k_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                    compiler=p.run('rustc','--version'),dependencies='Cargo test dev, debug=0',
                    build='rustc -O both libraries and both test drivers, laser --release --lean')
        print({k:v for k,v in data.items() if k!='rows'},flush=True)
        (p.group/'provider-benchmark.json').write_text(json.dumps(data,indent=2)+'\n')
