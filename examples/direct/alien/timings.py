"""Reproduce the checked cells in LLP 0046.045.007 and .008 on Darwin arm64."""
from pathlib import Path
import csv
import random
import statistics as stats
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Run with assertions enabled')

APPS = ('mini-react-runtime','sloppy-react-dashboard')
ORDERS = ('normal','reverse')
CASES = {
    'edge': ('rows_noise rows_boundary rows_ordinary rows_extraction rows_rust_call '
             'rows_unchanged rows_plain rows_carry rows_portable live_noise live_boundary analysis_boundary '
             'live_direct_kportable live_tuned_kportable live_kportable analysis_direct_kportable '
             'analysis_tuned_kportable analysis_kportable emit_direct_kportable '
             'emit_tuned_kportable emit_kportable analysis_noise emit_noise').split(),
    'decode': ('copied-copied graph-copied direct-copied matched-copied tuned-copied '
               'tuned-direct shipping-copied ready-copied').split()
}


def run(work):
    def capture(exe, arg, path):
        d=exe.parent
        with path.open('w') as log:
            sp.run([exe,str(arg),*(d/(a+'.ibc') for a in APPS)],cwd=d,stdout=log,check=True)

    edge=work/'edge'
    capture(edge/'memory','memory',edge/'memory.log')
    for p in range(9):
        for order in ORDERS[::1 if p%2==0 else -1]:
            capture(edge/order,p,edge/f'{order}.{p}.log')
            d=work/'decode'/order
            capture(d/'timed',p,d/f'{p}.log')
            print(order,p,flush=True)


def selected(path,app,case,kind):
    for line in path.read_text().splitlines():
        if line.startswith(f'{kind} {app} {case} '):
            yield line.split()[3:]


def save(work,path):
    with path.open('w') as out:
        writer=csv.writer(out,lineterminator='\n')
        writer.writerow(['app','case','order','process','calls_l','bytes_l','calls_r','bytes_r',
                         *(f'{side}{n}' for n in range(12) for side in 'LR')])
        for suite,cases in CASES.items():
            for app in APPS:
                for case in cases:
                    for order in ORDERS:
                        d=work/suite
                        if suite=='decode':
                            d=d/order
                        (l,*a),(r,*b)=selected(d/'memory.log',app,case,'memory')
                        # The shared printer names the two positions Rust/K even for self pairs.
                        assert (l,r)==('Rust','K')
                        for p in range(9):
                            file=f'{order}.{p}.log' if suite=='edge' else f'{p}.log'
                            rows=list(selected(d/file,app,case,'ns'))
                            assert [(int(n),int(i)) for n,i,x,y in rows]==[(p,i) for i in range(12)]
                            writer.writerow([app,case,order,p,*a,*b,*(v for row in rows for v in row[2:])])


def summary(path):
    print('case app | normal: L_ns R_ns paired_R/L [95%] | reverse: L_ns R_ns paired_R/L [95%]')
    print('L and R are marginal medians. R/L summarizes individual pairs within process first.')
    rng=random.Random(46100)
    with path.open() as f:
        rows=list(csv.DictReader(f))
    assert len(rows)==sum(map(len,CASES.values()))*2*2*9
    for suite,cases in CASES.items():
        for case in cases:
            for app in APPS:
                out=[case,app.split('-')[0]]
                for order in ORDERS:
                    group=[r for r in rows if (r['app'],r['case'],r['order'])==(app,case,order)]
                    assert [int(r['process']) for r in group]==list(range(9))
                    pairs=[[(int(r[f'L{i}']),int(r[f'R{i}'])) for i in range(12)] for r in group]
                    ratios=[stats.median(y/x for x,y in process) for process in pairs]
                    sample=sorted(stats.median(rng.choices(ratios,k=9)) for _ in range(5000))
                    rounds=1 if suite=='decode' else 12 if case.startswith('rows_') else 2
                    for side in (0,1):
                        out.append(round(stats.median(t[side] for ps in pairs for t in ps)/rounds))
                    out.append(f'{stats.median(ratios):.3f} [{sample[125]:.3f},{sample[4874]:.3f}]')
                print(*out)


if __name__=='__main__':
    path=Path(sys.argv[-1])
    if len(sys.argv)==3:
        work=Path(sys.argv[1]).resolve()
        run(work)
        save(work,path)
    summary(path)
