"""Process RSS includes the host, parser, formatter, code and buffers."""
import json, os, platform, subprocess
from pathlib import Path

def sample(name):
    child=subprocess.Popen(['./compare',name],stdout=subprocess.PIPE)
    stdout=child.stdout.read()
    _,status,r=os.wait4(child.pid,0)
    child.returncode=os.waitstatus_to_exitcode(status)
    assert child.returncode==0
    n,t=map(int,stdout.split())
    return dict(calls=n,ns=t,peak_rss_bytes=r.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))

pairs=[]
for i in range(7):
    pair={name:sample(name) for name in (('stock','port') if i%2==0 else ('port','stock'))}
    assert pair['stock']['calls']==pair['port']['calls']
    print(json.dumps(pair),flush=True)
    pairs.append(pair)
Path("bench.json").write_text(json.dumps(dict(workload="ten full passes through migration calls",pairs=pairs),indent=2)+'\n')
