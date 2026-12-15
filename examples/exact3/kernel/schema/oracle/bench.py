"""Capture one child's peak RSS at a time. Darwin reports bytes, Linux KiB."""
from pathlib import Path
import os, sys, tempfile

print("alert decisions, 4096 seeded triples x 512. arm ns checksum peak_RSS_bytes")
exe=str(Path(os.environ['S'])/'bench')
checks=[]
for arm in ['control','rust','k','k','rust']:
    with tempfile.TemporaryFile() as output:
        pid=os.posix_spawn(exe,[exe,arm],os.environ,
                           file_actions=[(os.POSIX_SPAWN_DUP2,output.fileno(),1)])
        _,status,usage=os.wait4(pid,0)
        if status: raise RuntimeError((arm,status))
        output.seek(0)
        line=output.read().decode().strip()
    rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    print(line,rss)
    if arm!='control': checks.append(int(line.split()[-1]))
assert checks[0]>0 and len(set(checks))==1
