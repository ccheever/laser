from pathlib import Path
import json, os, random, statistics, subprocess, sys, shutil
from stage import root, work
from adapter.install import add_verdicts

def measure():
    folder=work/'bench_adapter'
    src=folder/'web/src'
    src.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(root/'oracle/adapter/bridge.rs',src/'bridge.rs')
    add_verdicts(folder)
    shutil.copyfile(src/'verdict.rs',work/'verdict.rs')
    rust=(Path(os.environ['RUST_TREE'])/'web/src/tokens.rs').read_text()
    linked=(src/'bridge.rs').read_text()
    (work/'stock_routes.rs').write_text(rust[rust.index('type StoredScripts'):rust.index('#[derive(Clone)]\nstruct Shape')])
    (work/'linked_routes.rs').write_text(linked[linked.index('#[derive(Clone, Default)]'):linked.index('fn transition(')])
    shutil.copyfile(root/'oracle/adapter/pages.rs',work/'pages.rs')
    shutil.copyfile(root/'oracle/adapter/storage.rs',work/'storage.rs')
    shutil.copyfile(root/'oracle/routes.rs',work/'routes.rs')
    subprocess.run(['rustc','--edition=2021','-O','--extern','design=libdesign.rlib','--extern','design_storage=libdesign_storage.rlib','routes.rs','-o','routes'],cwd=work,check=True)
    samples=subprocess.check_output(['./routes'],cwd=work,text=True)
    pairs=list(map(json.loads,samples.splitlines()))
    assert len(pairs)==13
    def peak(k):
        proc=subprocess.Popen(['./routes',str(k)],cwd=work)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        return usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    rng=random.Random(294)
    def estimate(a,b):
        delta=[100*(r[a]/r[b]-1) for r in pairs]
        bs=sorted(statistics.median(rng.choices(delta,k=len(delta))) for _ in range(4000))
        return [round(v,2) for v in (statistics.median(delta),bs[100],bs[3899])]
    report=dict(workload='200 installations and matching comparisons, 16 routes, five 72-byte parts per route',
                columns=['Rust packed','K packed','Rust shipping','K streaming adapter','Rust shipping repeat','K native owner'],
                ns=pairs,peak_rss_bytes=[peak(i) for i in range(6)],
                percent_median_bootstrap95=dict(batch=estimate(1,0),stream=estimate(3,2),noise=estimate(4,2),owner=estimate(5,2)))
    (root/'routes.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['percent_median_bootstrap95'],report['peak_rss_bytes'])
    import scaling
    scaling.measure()

if __name__=='__main__': measure()
