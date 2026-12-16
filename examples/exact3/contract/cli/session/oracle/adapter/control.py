"""Compare every suite with the stock pin. Preserve both raw Cargo results."""
from collections import Counter
import json
import os
import re
import subprocess
from build import copy_sdk, work, here
from outcomes import write_failures


def outcomes(log):
    # Suite headings disambiguate equal test names across binaries.
    tests=Counter()
    suites=[]
    for block in re.split(r'^\s*(?:Running |Doc-tests )',log,flags=re.M)[1:]:
        heading=block.splitlines()[0]
        package='mcp' if 'exact-agent-mcp/' in heading or 'exact_agent_mcp' in heading else 'contract'
        suite=package+' '+heading.split(' (')[0]
        result=re.search(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',block,re.M)
        assert result,heading
        suites.append(suite)
        cases=re.findall(r'^test (.*?) \.\.\. (FAILED|ok|ignored)(?:, .*)?$',block,re.M)
        counts=Counter(status for name,status in cases)
        assert [counts[k] for k in ('ok','FAILED','ignored')]==list(map(int,result.groups())),suite
        tests.update((suite,name,status) for name,status in cases)
        for name,signal in re.findall(r'^Aborted test (.*?) signal (\d+)',block,re.M):
            tests[suite,name,'signal '+signal]+=1
    assert suites and tests
    return sorted(suites),tests


candidate=(work/'integrated.log').read_text()
reference=work/'ref'
copy_sdk(reference)
args=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp']
env=dict(os.environ,CARGO_TARGET_DIR=str(work/'control'),TMPDIR=str(work),
         CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2',CARGO_NET_OFFLINE='true')
host=re.search(r'^host: (.*)$',subprocess.check_output(['rustc','-vV'],text=True),re.M)[1]
env['CARGO_TARGET_'+host.upper().replace('-','_')+'_RUNNER']=str(here/'runner.py')
with (work/'control.log').open('w') as out:
    code=subprocess.call(args,cwd=reference,env=env,stdout=out,stderr=subprocess.STDOUT)
log=(work/'control.log').read_text()
write_failures(work)
groups,actual=outcomes(candidate)
stock_groups,stock=outcomes(log)
common=stock & actual
failed=sorted(n for (_,n,status) in common.elements() if status=='FAILED' or status.startswith('signal '))
assigned={n:s for (g,n,s) in actual if g.endswith('tests/incremental_session.rs')}
panics=lambda text:dict(re.findall(r"^thread '([^']+)' \(\d+\) panicked at ([^\n]+)",text,re.M))
summary=dict(command=' '.join(args),exit=code,suites=len(groups),compared=sum(common.values()),
             matched_failures=failed,adapter_only=sorted((actual-stock).elements()),
             missing=sorted((stock-actual).elements()),assigned=assigned,
             same_panic_locations=panics(candidate)==panics(log))
print(json.dumps(summary,indent=2))
(work/'control.json').write_text(json.dumps(summary,indent=2)+'\n')
assert len(assigned)==8 and set(assigned.values())=={'ok'}
assert any(g.endswith('tests/dev_preflight.rs') for g in groups)
assert groups==stock_groups and actual==stock and summary['same_panic_locations']
assert code==(101 if failed else 0)
