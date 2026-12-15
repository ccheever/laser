import os
import subprocess
import tempfile

print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,rust_repeat_ns,k_repeat_ns")
for i in range(7):
    results = {}
    for arm in (['rust','k'] if i%2==0 else ['k','rust']):
        with tempfile.TemporaryFile() as output:
            pid = os.fork()
            if pid==0:
                os.dup2(output.fileno(),1)
                os.execl('./bench','bench',arm)
            _,status,usage = os.wait4(pid,0)
            assert status==0
            output.seek(0)
            first,repeat = map(int,output.read().split())
            results[arm] = first,usage.ru_maxrss,repeat
    print(i, *(results[arm][j] for j in range(3) for arm in ['rust','k']),sep=',')
