"""Explicitly distinguish a baseline failure from a compile error or renamed failure."""
from parity import parity
from copy import deepcopy

fail='test stock ... FAILED\ntest healthy ... ok\n'
runs={k:dict(counts=dict(failed=1,passed=1,ignored=0),exit=101,failures=['stock'])
      for k in ('reference','adapter','reference-ignored','adapter-ignored')}
runs['dependent']=dict(counts=dict(passed=1),exit=0,failures=[])
assert all(parity(runs,lambda _:fail).values())
for key,gate in [('adapter.log','ordinary'),('adapter-ignored.log','ignored')]:
    for fault in [fail.replace('stock','extra'),'',fail+'error: could not compile\n',fail.replace('healthy','other')]:
        assert not parity(runs,lambda n:fault if n==key else fail)[gate]
broken=deepcopy(runs)
broken['dependent']['exit']=101
assert not parity(broken,lambda _:fail)['dependent']
print('Stock parity accepts matched failures and rejects changed names, incomplete runs and build failures')
