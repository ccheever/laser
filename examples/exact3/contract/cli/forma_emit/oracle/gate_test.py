"""A red stock suite can still distinguish a regression from a matching run."""
from copy import deepcopy
from parity import compare
from results import suite

def check():
    parsed=suite("test theme::unbound - should panic ... FAILED\ntest checked - should panic ... ok\n")
    assert parsed['failures']==['theme::unbound'] and parsed['tests']['ok']==1
    base=dict(suite='stock',exit=101,errors=['it'],aborts=['SIGABRT'],
              recovery={'aborted':['depth']},dependent={'ok':1,'FAILED':0},
              groups={x:{'ok':1,'FAILED':0} for x in ['forma_gen','forma_cli','forma_export','forma_import']},
              failures_by_target=['it icon'],inventory_sha256='a',ignored_by_target=[])
    assert not compare(base,base)
    for change in [dict(exit=1),dict(errors=['it','another']),dict(inventory_sha256='b'),
                   dict(ignored_by_target=['it lost']),dict(failures_by_target=['it new']),
                   dict(recovery={'aborted':['other']}),dict(dependent={'ok':0,'FAILED':1})]:
        assert compare(base,dict(base,**change))
    bad=deepcopy(base)
    bad['groups']['forma_cli']['FAILED']=1
    assert compare(base,bad)
    print('suite comparison controls passed')

if __name__=='__main__': check()
