"""Run after check.sh bench. Each child measures only one arm of the same binary."""
import os, sys, tempfile
from pathlib import Path

binary=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'release'/'bench'
def sample(arm):
    with tempfile.TemporaryFile() as out:
        pid=os.posix_spawn(binary,[str(binary),arm],os.environ,
                           file_actions=[(os.POSIX_SPAWN_DUP2,out.fileno(),1)])
        _,result,usage=os.wait4(pid,0)
        assert result==0
        out.seek(0)
        sums=out.read().splitlines()
    assert len(sums)==9 and len(set(sums))==1
    scale=1 if sys.platform=='darwin' else 1024
    return usage.ru_maxrss*scale, int(sums[0])

print('event_time process peak resident bytes by arm, including executable and runtime')
print('pair rust_bytes k_bytes checksum')
for i in range(5):
    values={arm:sample(arm) for arm in (['rust','k'] if i%2==0 else ['k','rust'])}
    r,k=values['rust'],values['k']
    assert r[1]==k[1]
    print(i,r[0],k[0],r[1])
