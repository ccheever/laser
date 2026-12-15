"""One child per sample so each has an independent high-water mark."""
import os,subprocess,sys
def sample(mode):
    p=subprocess.Popen(['./compare',mode],stdout=subprocess.PIPE)
    line=p.stdout.read().decode()
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert not p.returncode
    ns,total=map(int,line.split())
    assert total==50000
    return ns,usage.ru_maxrss//(1024 if sys.platform=='darwin' else 1)
print('five steps x 10000, elapsed ns and peak process KiB')
print('first rust_ns rust_KiB k_ns k_KiB')
for i in range(7):
    order=['rust','k'][::1 if i%2==0 else -1]
    result={mode:sample(mode) for mode in order}
    print(order[0],*result['rust'],*result['k'])
