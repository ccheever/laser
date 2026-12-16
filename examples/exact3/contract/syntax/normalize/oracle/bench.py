import os,sys,resource,subprocess
subprocess.run(['./bench'],check=True)
for name in ['rust','k']:
    pid=os.fork()
    if pid==0:os.execl('./bench','bench',name)
    _,status,usage=os.wait4(pid,0)
    assert status==0
    size=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
    print(name,'peak process RSS bytes',size)
