import subprocess,sys
from pathlib import Path as P
import run,vectors
name=sys.argv[1]
if name=='sample':
    tests=run.sample_tests()
elif name in ('resize','owner'):
    replay=vectors.traces()
    tests=P(f'oracle/{name}_test.lsrk').read_text()+P('oracle/replay.lsrk').read_text()
    tests+=replay[replay.index('@export_abi\npub fn test_ce_viewport_trace_0'):]
else:
    tests=P(f'oracle/{name}_test.lsrk').read_text()+vectors.observations(name)
    if name=='host': tests+=P('oracle/effects_test.lsrk').read_text()
assert tests
p=P("mutant.lsrk")
p.write_text(run.production()+tests)
sys.exit(subprocess.run([run.laser,'test',p],env=run.test_env()).returncode)
