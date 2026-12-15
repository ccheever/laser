import os, sys
from vectors import S

print('pair,language,bytes,ns_per_1000,peak_KiB',flush=True)
for pair in range(1,4):
    for lang in (['Rust','K'] if pair%2 else ['K','Rust']):
        with (S/'sample').open('w+') as out:
            pid=os.posix_spawn(str(S/'bench'),['bench',lang],os.environ,
                               file_actions=[(os.POSIX_SPAWN_DUP2,out.fileno(),1)])
            _,status,usage=os.wait4(pid,0)
            assert status==0
            out.seek(0)
            peak=usage.ru_maxrss//(1024 if sys.platform=='darwin' else 1)
            print(pair,lang,out.read().strip(),peak,sep=',',flush=True)
