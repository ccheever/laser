"""Alternate same-input process pairs and repeat Rust as noise control."""
import json,os,sys,subprocess,tempfile
from pathlib import Path

def pairs(exe):
    print('Mach-O arm64 device acceptance, 500000 calls, elapsed ns and process peak RSS bytes')
    def sample(which):
        with tempfile.TemporaryFile() as output:
            pid=os.fork()
            if not pid:
                os.dup2(output.fileno(),1)
                os.execv(exe,[str(exe),which])
            _,status,usage=os.wait4(pid,0)
            assert status==0
            output.seek(0)
            return [int(output.read()),usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)]
    for i in range(7):
        order=['rust','k','control'] if i%2==0 else ['k','rust','control']
        print(json.dumps({name:sample('rust' if name=='control' else name) for name in order}))
