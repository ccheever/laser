"""Run both positive and negative contract probes for the property snapshot."""
import json, os, subprocess, sys
sys.path.insert(0,'oracle')
from shared import contract_errors

def test(name):
    return subprocess.run([os.environ['LASER'],'test','shared/props_'+name+'.lsrk','--json'],
                          text=True,capture_output=True)

arms=['native-o3','native-asan-ubsan','pilot']
passed=test('tests')
assert passed.returncode==0,passed.stderr
raw=json.loads(passed.stdout)
assert raw['arms']==arms and raw['ok'] and raw['passed']==2
negative=test('contracts')
assert negative.returncode!=0
assert len(contract_errors(json.loads(negative.stdout),arms))==7
