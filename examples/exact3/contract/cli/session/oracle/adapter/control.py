"""Rerun the failing names and all incremental cases on the unmodified pin."""
import json
import os
import re
import subprocess
from build import copy_sdk, work, here
from outcomes import write_failures

candidate=(work/'integrated.log').read_text()
assert 'tests/incremental_session.rs' in candidate and 'tests/dev_preflight.rs' in candidate
reference=work/'ref'
copy_sdk(reference)
failures=set(re.findall(r'^test (.*?)(?: - should panic)? \.\.\. FAILED$',candidate,re.M))
aborted=set(re.findall(r'^Aborted test (.*?) signal ',candidate,re.M))
failures.update(aborted)
suite=candidate.split('Running tests/incremental_session.rs')[1].split('test result:')[0]
assigned=set(re.findall(r'^test (.*?) \.\.\. ',suite,re.M))
assert len(assigned)==8
tests=sorted(failures | assigned)
args=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--exact',*tests]
env=dict(os.environ,CARGO_TARGET_DIR=str(work/'control'),TMPDIR=str(work),
         CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='1',CARGO_NET_OFFLINE='true')
host=re.search(r'^host: (.*)$',subprocess.check_output(['rustc','-vV'],text=True),re.M)[1]
env['CARGO_TARGET_'+host.upper().replace('-','_')+'_RUNNER']=str(here/'runner.py')
with (work/'control.log').open('w') as out:
    code=subprocess.call(args,cwd=reference,env=env,stdout=out,stderr=subprocess.STDOUT)
log=(work/'control.log').read_text()
write_failures(work)
result=dict(re.findall(r'^test (.*?)(?: - should panic)? \.\.\. (FAILED|ok)$',log,re.M))
for name in re.findall(r'^Aborted test (.*?) signal ',log,re.M):
    result[name]='FAILED'
summary=dict(command=' '.join(args[:11])+' [all failed names and incremental_session]',exit=code,
             matched_failures=sorted(n for n in failures if result.get(n)=='FAILED'),
             adapter_only=sorted(n for n in failures if result.get(n)=='ok'),
             missing=sorted(set(tests)-result.keys()),
             assigned={n:result.get(n) for n in sorted(assigned)})
print(json.dumps(summary,indent=2))
(work/'control.json').write_text(json.dumps(summary,indent=2)+'\n')
# The control is diagnostic. A reproduced failure still fails the check.
raise SystemExit(code or bool(summary['missing']))
