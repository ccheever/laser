"""Measure the actual workspace projection and its framed digest after check.sh."""
import hashlib, json, os, statistics, subprocess, sys
from pathlib import Path
import manifest

work=Path(os.environ['W'])
tree=Path(os.environ['RUST_TREE'])
source=(tree/'apple/tool/src/build/catalogue_inputs.rs').read_text()
a=source.index('pub(super) fn frame(')
(work/'manifest_stock.rs').write_text(manifest.original()+'\n'+source[a:source.index('\n}',a)+2])
args=['cargo','build','--release','--offline','--locked','-p','toml','-p','sha2@0.10','--message-format=json']
build=subprocess.run(args,cwd=tree,check=True,stdout=subprocess.PIPE,text=True,
                     env=dict(os.environ,CARGO_TARGET_DIR=str(work/'manifest-bench-opt'),CARGO_PROFILE_RELEASE_LTO='false'))
artifacts=[Path(f) for obj in map(json.loads,build.stdout.splitlines())
           if obj['reason']=='compiler-artifact' for f in obj['filenames']]
exe=work/'manifest_bench'
command=['rustc','--edition=2021','-O','-Cpanic=abort','oracle/manifest_bench.rs',
         '-L',work,'-lstatic=catalogue','-o',exe]
for lib in ('sha2','toml'):
    path,=[p for p in artifacts if p.name.split('-')[0].split('.')[0]=='lib'+lib and p.suffix=='.rlib']
    command.extend(['--extern',f'{lib}={path}'])
for directory in sorted(set(p.parent for p in artifacts)):
    command.extend(['-L',directory])
subprocess.run(command,check=True)
sizes=list(map(int,subprocess.check_output([exe,'verify','1']).split()))
def measure(arm,n):
    mac=sys.platform=='darwin'
    cmd=['/usr/bin/time']+(['-l'] if mac else ['-f','%M'])
    p=subprocess.run([*cmd,exe,arm,str(n)],check=True,text=True,capture_output=True)
    peak=next(int(l.split()[0]) for l in p.stderr.splitlines() if not mac or 'maximum resident set size' in l)
    return [int(p.stdout),peak if mac else peak*1024]

n=200
report=dict(command='python3 -B oracle/manifest_bench.py',cargo=' '.join(args),units=['ns','rss_bytes'],
            cycles=n,input_bytes=sizes[0],rendered_bytes=sizes[1],
            input_sha256=hashlib.sha256((tree/'Cargo.toml').read_bytes()).hexdigest(),
            k_sha256=hashlib.sha256((work/'catalogue.lsrk').read_bytes()).hexdigest())
for suffix in ('','_hash'):
    pairs=[]
    arms=['stock','linked']
    for i in range(9):
        pairs.append({arm:measure(arm+suffix,n) for arm in arms})
        arms.reverse()
    ratios=[p['linked'][0]/p['stock'][0] for p in pairs]
    result=dict(pairs=pairs,median=statistics.median(ratios),range=[min(ratios),max(ratios)])
    report['manifest'+suffix]=result
    print(suffix,result['median'],result['range'],flush=True)
Path('oracle/manifest-pairs.json').write_text(json.dumps(report,indent=2)+'\n')
