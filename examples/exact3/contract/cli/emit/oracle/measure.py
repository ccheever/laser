import csv, os, random, resource, statistics, subprocess, sys
from pathlib import Path
def bench(work,root,rustc):
    os.environ['EMIT_BINDINGS']=str(work/'abi/emit.rs')
    rustc(root/'oracle/bench.rs','bench',['-Awarnings','-L','.','-lstatic=emit'])
    samples={}
    for case in ['rust','module','typescript']:
        path=work/(case+'.csv')
        with path.open('w') as stream:
            job=subprocess.Popen(['./bench',case],cwd=work,stdout=stream)
            _,status,usage=os.wait4(job.pid,0)
            job.returncode=os.waitstatus_to_exitcode(status)
            if job.returncode: raise ValueError(case)
        print(case,path.read_text())
        data=list(csv.DictReader(path.open()))
        assert len(data)>10
        ratios=[int(r['k_integrated_ns'])/int(r['rust_ns']) for r in data]
        rng=random.Random(191)
        meds=sorted(statistics.median(rng.choices(ratios,k=len(data))) for _ in range(5000))
        result=dict(median_ratio=statistics.median(ratios),bootstrap95=[meds[125],meds[4874]],
                    peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),
                    pairs=data)
        print({k:v for k,v in result.items() if k!='pairs'})
        samples[case]=result
    return samples
