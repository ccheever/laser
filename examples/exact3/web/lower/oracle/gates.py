"""Negative controls for the mutation cache and recorded integration results."""
import os,json,copy
from pathlib import Path
from unittest.mock import patch
import mutate,parity
for target in ['expr_helpers','expr_calls']:
    orig=mutate.fingerprint(target)
    old=Path.read_bytes
    for name in ['vendor/plan/code/bytecode.lsrk','vendor/base/006/text.lsrk','../types.lsrk','../shared/file_map.lsrk','oracle/stage.py','oracle/mutate.py','oracle/replay.py','oracle/extra.py']:
        with patch.object(Path,'read_bytes',lambda p:old(p)+(b' ' if str(p)==name else b'')):
            assert mutate.fingerprint(target)!=orig,name
    with patch.dict(os.environ,K_PIN='probe'):
        assert mutate.fingerprint(target)!=orig
    print(target,'rejected 8 dependency changes and a different compiler pin')
d=json.loads(Path('evidence.json').read_text())
assert all(not (x['added'] or x['missing']) for x in parity.compare(d).values())
for group,key in [('dependent','stock'),('web','stock_web')]:
    mod=copy.deepcopy(d)
    mod[key]['failures'].append('fabricated missing test')
    assert parity.compare(mod)[group]['missing']==['fabricated missing test']
    mod=copy.deepcopy(d)
    tag='dependent' if group=='dependent' else 'unit'
    before=parity.failures
    out=mod['rung3'][tag]['output']
    with patch.object(parity,'failures',lambda p:before(p)|({'fabricated extra failure'} if p==out else set())):
        assert parity.compare(mod)[group]['added']==['fabricated extra failure']
    mod['rung3'][tag]['exit']=0
    try: parity.compare(mod)
    except AssertionError: pass
    else: raise AssertionError('inconsistent exit code accepted')
    print(group,'detected a removed failure, an added failure and inconsistent exit status')
