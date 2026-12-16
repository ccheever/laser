from pathlib import Path
import subprocess, re, os, json
from install import install


def run_cases(folder,work,target,args,**env):
    p=subprocess.run(args,cwd=folder,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                     env=dict(os.environ,CARGO_TARGET_DIR=str(work/(target+'-target')),**env))
    log=p.stdout
    path=work/(target+env.get('REPLAY_DISABLE','')+'.log')
    path.write_text(log)
    passed=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',log,re.M)
    failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    if not passed and not failed:
        print(log[-3000:])
        raise RuntimeError(path)
    return dict(command=' '.join(args),exit=p.returncode,passed=len(passed),failures=failed),log


def compare(folder,work,stage,cargo,cases,stock):
    names=install(folder,stage)
    args=cargo+cases+['--test-threads=2']
    adapted,log=run_cases(folder,work,'adapter',args)
    print('adapter',adapted,flush=True)
    assert (stock['passed'],stock['failures'])==(adapted['passed'],adapted['failures']), log[-3000:]
    denied={}
    contract='lo_replay_boundary_contract'
    test,log=run_cases(folder,work,'adapter',cargo+[contract])
    assert test['passed']==1 and test['exit']==0,log[-2000:]
    model='a_model_only_edit_replays_with_the_changed_worker_cap'
    keys={'resolve':'a_configured_replay_refuses_a_missing_index',
          'simulate':'replay_admission_bounds_candidate_visits',
          'identity':'changed_hourly_commands_need_readings',
          'prefix':'a_candidate_cannot_edit_a_measured_line',
          'lookup':'replay_timing_index_bounds_work',
          'parse':'replay_timing_index_bounds_work',
          'paths':'a_linux_assignment_needs_its_own_timing',
          'layout':model,'jobs':model,'project_rows':model,'durations':model,'overrun':model,
          'priority':contract,'decode':contract,'targets':contract,'early_target':contract,
          'directory':contract}
    assert set(names)==set(keys)
    for name in names:
        case=keys[name]
        row,log=run_cases(folder,work,'adapter',cargo+[case],REPLAY_DISABLE=name)
        assert row['exit'] and row['failures'] and 'disabled replay binding '+name in log,log[-1500:]
        denied[name]=case
    return dict(claimed=False,adapter=adapted,disabled=denied)
