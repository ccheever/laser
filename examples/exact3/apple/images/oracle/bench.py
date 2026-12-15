"""End-to-end timing with the same Contract plans, test harness and engine."""
import json, os, sys, tempfile, time
from pathlib import Path
import build, integration
from adapter.install import install

WORKLOAD='scroll_tests::companion_press_precedes_later_engine_inputs_even_at_capacity'

def trial(binary,cwd):
    import subprocess
    with tempfile.TemporaryFile() as stream:
        start=time.perf_counter_ns()
        process=subprocess.Popen([binary,'--exact',WORKLOAD,'--test-threads=1'],cwd=cwd,
                                 stdout=stream,stderr=stream)
        _,status,r=os.wait4(process.pid,0)
        elapsed=time.perf_counter_ns()-start
        process.returncode=os.waitstatus_to_exitcode(status)
        stream.seek(0)
        result=stream.read().decode()
        assert process.returncode==0 and WORKLOAD+' ... ok' in result,result
        return elapsed,r.ru_maxrss*(1 if sys.platform=='darwin' else 1024)

def paired(run,work,tree):
    build.compare(run,work,tree)
    site=integration.stage(tree,work)
    install(site)
    manifest=tree/'apple/images'
    _,flags,libs=integration.artifacts(run,tree,False)
    os.environ['CARGO_MANIFEST_DIR']=str(manifest)
    for arm,src,out in [('rust',manifest,'stock_out'),('k',site,'adapter_out')]:
        os.environ['OUT_DIR']=str(work/out)
        link=['-L',work,'-lstatic=images','-lstatic=store'] if arm=='k' else []
        run(*flags,'--test','-O','--crate-name','exact_apple_images',*link,
            *integration.extern(libs,integration.deps+' '+integration.devdeps),
            src/'src/lib.rs','-o',work/arm)
        trial(work/arm,manifest)
    arms=['rust','k','control']
    ns={a:[] for a in arms}
    rss={a:[] for a in arms}
    for i in range(11):
        for a in arms:
            t,r=trial(work/('rust' if a=='control' else a),manifest)
            ns[a].append(t)
            rss[a].append(r)
            print(i,a,t,r,flush=True)
        arms=arms[1:]+arms[:1]
    print(json.dumps(dict(workload=WORKLOAD,ns=ns,peak_rss_bytes=rss)))
