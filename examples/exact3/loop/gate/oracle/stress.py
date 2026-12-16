"""After the adapter build, exercise two opt-in resource-heavy fixtures."""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

from check import cargo, tree, work, source

assert source()==(work/'gate.lsrk').read_text()
names=['tests::budgets::real_processor_overrun_is_retried_after_the_other_units',
       'tests::build_directory::unread_dependency_files_leave_a_doctest_verdict_unchanged']
args=cargo+['--lib','--','--ignored','--test-threads=1','--exact',*names]
evidence=dict(command=' '.join(args),compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
              source=hashlib.sha256(source().encode()).hexdigest())
for kind, folder in [('control',tree),('adapter',work/'adapter')]:
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/('target-'+kind)),CARGO_PROFILE_TEST_DEBUG='0',
             CARGO_NET_OFFLINE='true',TMPDIR=str(work/'tmp'))
    p=subprocess.run(args,cwd=folder,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(kind+'-stress.log')).write_text(p.stdout)
    statuses=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',p.stdout,re.M))
    print(kind,statuses,flush=True)
    assert set(statuses)==set(names) and (p.returncode==0)==all(v=='ok' for v in statuses.values())
    evidence[kind]=statuses
Path('oracle/stress-result.txt').write_text(json.dumps(evidence,indent=2)+'\n')
assert evidence['control']==evidence['adapter']
