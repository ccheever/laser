"""A bad inherited index must fail before the byte read."""
import json
from shared import contract_errors


def check_index(folder,c):
    entry=folder/'contract.lsrk'
    wasm=folder/'contract.wasm'
    def check():
        return json.loads(c.run(c.laser,'test',entry,'--json',rejected=True))
    names=contract_errors(check(),c.arms)
    c.run(c.laser,'build',entry,'--release','--lean','--target=wasm32','-o',wasm,'--json')
    exported=json.loads(c.run('node','shared/oracle/contracts.mjs',wasm))
    assert exported==['laser_'+name for name in names]
    source=folder/'inherit.lsrk'
    original=source.read_text()
    assert original.count('requires i<63')==1
    try:
        source.write_text(original.replace('requires i<63','requires i<=63'))
        bad=check()
        assert bad['failed']==1 and bad['arms']==c.arms
        failure,=bad['failures']
        assert 'Trap(Bounds' in failure['pilot']
        for arm in c.arms[:2]:
            assert failure[arm]==names[0]+' 1 0'
    finally:
        source.write_text(original)
    return dict(rejected=names,wasm=exported,mutant={arm:failure[arm] for arm in c.arms})
