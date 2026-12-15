import subprocess
from pathlib import Path
import os
import sys
print('pixel_width,pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum')
for i in range(7):
    results={}
    for name in (['rust','k'] if i%2==0 else ['k','rust']):
        with open(name+'.txt','w') as stream:
            child=subprocess.Popen(['./bench',name],stdout=stream)
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
            assert child.returncode==0
        ns,check=Path(name+'.txt').read_text().split()
        peak = usage.ru_maxrss // 1024 if sys.platform == 'darwin' else usage.ru_maxrss
        results[name]=(ns,check,peak)
    r,k=results['rust'],results['k']
    assert r[1]==k[1]
    print('pixel_width',i,r[0],k[0],r[2],k[2],r[1],sep=',')
