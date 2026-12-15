"""Actually bypass each observed K entry in a separate process."""
from collections import defaultdict
import json, os, re, subprocess
from pathlib import Path

bins = {}
for log in ['integrated','measurements']:
    for line in Path(log+'.log').read_text().splitlines():
        m = re.search(r'Running (?:unittests|tests/).*? \((.*)\)$',line)
        if m:
            binary = Path(m[1])
            bins[log,binary.name.split('-')[0]] = binary
runs = defaultdict(list)
for trace, log in [('calls','integrated'),('measurements','measurements'),('catalogue',None)]:
    for row in Path(trace+'.tsv').read_text().splitlines():
        target, case, symbol = row.split('\t')
        if log is None:
            runs[symbol].append((2,'catalogue',['./catalogue']))
        elif case!='main':
            binary = bins[log,target]
            cost = {'judge':7,'cost':9,'fast_path':4,'audit_s0':6}.get(target,1)
            args = [str(binary),'--exact',case,'--nocapture']
            if log=='measurements': args.append('--ignored')
            runs[symbol].append((cost,target+'/'+case,args))
required=set((Path(os.environ['src'])/'oracle/required.txt').read_text().split())
tests = []
trace = Path('bypass.tsv')
for symbol in sorted(runs):
    _, name, cmd = min(runs[symbol])
    trace.write_text('')
    result=subprocess.run(cmd,env=dict(os.environ,CT_DROP_K=symbol,CT_TRACE=str(trace.resolve())),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
    skipped=('CT_DROP_K='+symbol+'\n').encode() in result.stdout
    called=any(line.split('\t')[-1]==symbol for line in trace.read_text().splitlines())
    refused=result.returncode!=0 and skipped and not called
    if not refused:
        print(symbol, name, result.returncode, result.stdout[-650:],flush=True)
    tests.append(dict(entry=symbol,case=name,refused=refused))
missing=sorted(required-runs.keys())
ok=not missing and bool(tests) and all(t['refused'] for t in tests)
print('K bypass controls',len(tests),'refused',sum(t['refused'] for t in tests),'missing',missing)
Path('bypass.json').write_text(json.dumps(dict(passed=ok,missing=missing,cases=tests)))
raise SystemExit(int(not ok))
