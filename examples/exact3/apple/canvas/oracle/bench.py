import json, os, platform, re, subprocess
from pathlib import Path
import unit

work = Path(os.environ['TMPDIR'])
rust = unit.base(Path(os.environ['RUST_TREE'])/'apple')
(work/'bench.rs').write_text(rust + Path('oracle/bench.rs').read_text())
subprocess.run(['rustc','--edition=2021','-Awarnings','-O','bench.rs','-Lnative=.',
                '-lstatic=apple_canvas','-o','bench'],cwd=work,check=True)

def sample(which):
    darwin = platform.system() == 'Darwin'
    timed = ['/usr/bin/time','-l' if darwin else '-v','./bench',which]
    p = subprocess.run(timed,cwd=work,check=True,capture_output=True,text=True)
    elapsed, checksum = map(int,p.stdout.split())
    key = r'(\d+)\s+maximum resident' if darwin else r'Maximum resident set size \(kbytes\): (\d+)'
    rss = int(re.search(key,p.stderr)[1]) * (1 if darwin else 1024)
    return dict(ns=elapsed, peak_bytes=rss, checksum=checksum)

pairs=[]
for i in range(8):
    pair = {name:sample(name) for name in (['rust','k'] if i%2==0 else ['k','rust'])}
    assert pair['rust']['checksum'] == pair['k']['checksum']
    if i:
        pairs.append(pair)
        print(pair)
Path('bench.json').write_text(json.dumps(dict(workload="bitmap admission",calls=1000000,
    host=platform.platform(),uptime=subprocess.check_output(['uptime'],text=True).strip(),
    pairs=pairs),indent=2)+'\n')
