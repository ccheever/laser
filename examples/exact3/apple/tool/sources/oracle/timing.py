from pathlib import Path
import json, os, random, statistics, resource, subprocess, sys

def measure(folder,run):
    exe=folder/'bench'
    # Measure in a fresh child so build tools do not contribute to peak RSS.
    report=json.loads(run([sys.executable,'-B',str(Path(__file__).resolve()),exe],folder))
    rows={}
    print(report['stdout'],end='')
    for line in report.pop('stdout').splitlines():
        key,*v=line.split()
        rows.setdefault(key,[]).append(list(map(int,v)))
    rng=random.Random(402)
    for name,pairs in rows.items():
        assert len(pairs)==21
        relative=[100*(k/r-1) for r,k,_ in pairs]
        draws=sorted(statistics.median(rng.choices(relative,k=len(pairs))) for _ in range(5000))
        report[name]=dict(pairs_ns=pairs,median_pct=statistics.median(relative),
                          bootstrap95_pct=[draws[125],draws[4874]],
                          rust_control_pct=statistics.median(100*(c/r-1) for r,k,c in pairs))
    Path('benchmark.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    output=subprocess.check_output([sys.argv[1]],text=True)
    peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print(json.dumps(dict(stdout=output,combined_peak_bytes=peak if sys.platform=='darwin' else peak*1024)))
