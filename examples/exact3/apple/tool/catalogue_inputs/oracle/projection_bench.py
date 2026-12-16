"""After ./check.sh, use the same workspace lock and its optimized TOML library."""
from pathlib import Path
import os,subprocess,json,statistics,sys
w=Path(os.environ['W'])
build=w/'projection-opt'
subprocess.run(['cargo','build','--offline','--locked','--release','-p','toml'],check=True,
               cwd=w/'exact3',env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO='false',CARGO_TARGET_DIR=str(build)))
release=build/'release'
command=['rustc','--edition=2021','-O','-Cpanic=abort','oracle/projection_bench.rs','--extern',f'toml={release}/libtoml.rlib',
         '-L',w,'-lstatic=catalogue','-o',w/'projection_bench']
for path in [release/'deps',*(release/'build').glob('*/*/out')]:
    if path.exists(): command.extend(['-L',path])
subprocess.run(command,check=True)
exe=w/'projection_bench'
count=int(subprocess.check_output([exe,'verify']))
def measure(arm):
    mac=sys.platform=='darwin'
    cmd=['/usr/bin/time']+(['-l'] if mac else ['-f','%M'])
    p=subprocess.run([*cmd,exe,arm],check=True,text=True,capture_output=True)
    peak=next(int(l.split()[0]) for l in p.stderr.splitlines() if not mac or 'maximum resident set size' in l)
    return [int(p.stdout),peak if mac else peak*1024]
arms=['rust','linked','shipping']
pairs=[]
for i in range(9):
    pairs.append({a:measure(a) for a in arms})
    arms=arms[1:]+arms[:1]
ratios={}
for arm in ('rust','shipping'):
    data=[r['linked'][0]/r[arm][0] for r in pairs]
    ratios[arm]=[min(data),statistics.median(data),max(data)]
print(count,ratios)
report=dict(records=count,iterations=20,pairs=pairs,units=['ns','rss_bytes'],ratio_min_median_max=ratios)
Path('oracle/projection-pairs.json').write_text(json.dumps(report,indent=2)+'\n')
