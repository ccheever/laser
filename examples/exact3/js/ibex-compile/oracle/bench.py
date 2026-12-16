import json
import os
from pathlib import Path
import sys

def benchmark(work):
    def sample(arm):
        with (work/'sample.txt').open('wb') as f:
            pid=os.posix_spawn('./measure',['./measure',arm],os.environ,
                               file_actions=[(os.POSIX_SPAWN_DUP2,f.fileno(),1)])
            _,status,usage=os.wait4(pid,0)
        assert status==0
        ns,n=map(int,(work/'sample.txt').read_text().split())
        return dict(ns=ns,completed=n,peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    os.chdir(work)
    pairs=[]
    for i in range(7):
        order=['rust','k'] if i%2==0 else ['k','rust']
        pair={arm:sample(arm) for arm in order}
        pair['rust_repeat']=sample('rust')
        assert len(set(v['completed'] for v in pair.values()))==1
        print(json.dumps(pair),flush=True)
        pairs.append(pair)
    (work/'bench.json').write_text(json.dumps(dict(workload='bundle_admission',pairs=pairs),indent=2)+'\n')
