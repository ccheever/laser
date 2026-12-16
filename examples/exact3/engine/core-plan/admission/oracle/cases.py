"""Harvest the crate's test fixtures with the unmodified Rust rlibs."""
from pathlib import Path
import os,re,shutil,subprocess

def cases(work,rust,run,libs,compare,evidence):
    crate=rust/'engine/core-plan'
    tests=crate/'tests'
    for name in ('fixed','container_link','census'):
        text=(tests/(name+'.rs')).read_text()
        text=re.sub(r'(#\[path = "|include_str!\(")',lambda m:m[0]+str(tests)+'/',text)
        if name=='census':
            text=text.replace('use exact_core_link::{admit, boot};','use exact_core_link::boot; use crate::census_observed as admit;')
        else:
            text=text.replace('contract::compile(',f'crate::compile_observed("{name}",')
        (work/(name+'.rs')).write_text(text)
    shutil.copy('oracle/cases.rs',work)
    args=[]
    for parent in sorted({p.parent for p in libs.values()}):
        args+=['-L','dependency='+str(parent)]
    for name in ('contract','exact_plan','exact_core','exact_core_layout','exact_core_link','exact_core_plan','serde_json'):
        args+=['--extern',name+'='+str(libs[name])]
    run(2,'rustc','--test','--edition=2021','cases.rs','-L','abi','-lstatic=cpadm',*args,
        label='rustc --test --edition=2021 cases.rs -L abi -lstatic=cpadm $TEST_LIBS',
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(crate)))
    target=work/'test-inputs.tsv'
    target.unlink(missing_ok=True)
    cmd=['./cases','--test-threads=1']
    job=subprocess.run(cmd,cwd=work,env=dict(os.environ,ADMISSION_CASES=str(target),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/'observed.tsv')),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/'cases.log').write_text(job.stdout)
    failures=re.findall(r'^test (\S+) \.\.\. FAILED$',job.stdout,re.M)
    if job.returncode and (failures!=['census::app_and_declared_fixture_plans'] or 'census differs at line 1;' not in job.stdout):
        raise RuntimeError(job.stdout[-2000:])
    inputs=target.read_text().splitlines()
    groups={n:sum(line.startswith(n+'\t') for line in inputs) for n in ('fixed','container_link','census')}
    assert all(groups.values())
    compare('cases.tsv','\n'.join(sorted(inputs))+'\n')
    row=dict(command=' '.join(cmd),exit=job.returncode,failures=failures,plans=groups,
             direct_calls=sum(int(line.split('\t')[5]) for line in inputs))
    evidence['rungs']['2'].append(row)
    print(row,flush=True)
