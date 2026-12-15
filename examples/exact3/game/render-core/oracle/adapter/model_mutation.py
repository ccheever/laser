"""Prove the seeded negative is sensitive to the K switch even though it catches panics."""
from pathlib import Path
import hashlib
import json
import os
import runpy
import sys
import tempfile

work = Path(sys.argv[1]).resolve()
trial = Path(tempfile.mkdtemp(prefix='model-switch.',dir=work))
os.environ['TMPDIR'] = str(trial)
(trial/'target').mkdir()
os.environ['CARGO_TARGET_DIR'] = str(trial/'target')
os.environ.setdefault('RUST_TREE', str(Path(os.environ.get('LANE_ROOT','.'))/'rust'))
sys.argv[1] = str(trial)
driver = runpy.run_path('oracle/schedule/check.py')
run = driver['run']
laser = driver['laser']
original = (work/'joined.lsrk').read_text()
guard = 'if count<65536 or (faults&16)!=0: return 0'
assert original.count(guard)==1
(trial/'joined.lsrk').write_text(original.replace(guard, 'if count<65536: return 0'))
run(laser,'build','joined.lsrk','--release','--lean','--emit-abi','joined-abi','--static-lib','libjoined.a')
overlay, digest = driver['prepare'](run,trial,driver['rust'],driver['target'],laser)
log = run('cargo','test','--offline','--locked','-p','exact-game-render-core','--test','suite',
          'model_limit::','--','--test-threads=1','--show-output',cwd=overlay/'game',
          fail=True,label='model-limit.log')
negative = 'model_limit::seeded_missing_model_limit_is_refused'
positive = 'model_limit::the_last_model_draws_and_the_next_is_refused_before_mutation'
assert f'test {negative} ... FAILED' in log
assert f'test {positive} ... ok' in log
assert 'ADAPTER:' in log and 'NOT RUN:' not in log
assert 'assertion failed: catch_unwind(|| limit_check(true)).is_err()' in log
print(json.dumps(dict(source=hashlib.sha256(original.encode()).hexdigest(),
    mutant_archive=digest,removed='or (faults&16)!=0',refused_by=negative,
    unchanged=positive,commands=driver['evidence']['commands']),indent=2))
