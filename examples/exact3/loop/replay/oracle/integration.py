from pathlib import Path
import subprocess, re, os, json
from install import install


def run_cases(folder,work,target,args,**env):
    p=subprocess.run(args,cwd=folder,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                     env=dict(os.environ,CARGO_TARGET_DIR=str(work/(target+'-target')),**env))
    log=p.stdout
    label=env.get('REPLAY_DISABLE','contract' if 'lo_replay_boundary_contract' in args else '')
    if 'REPLAY_POISON' in env: label='poison-'+env['REPLAY_POISON']
    path=work/(target+label+'.log')
    path.write_text(log)
    passed=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',log,re.M)
    failed=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. FAILED$',log,re.M)
    summary=re.search(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed',log)
    if not summary or not passed and not failed:
        print(log[-3000:])
        raise RuntimeError(path)
    assert (int(summary[1]),int(summary[2]))==(len(passed),len(failed))
    assert bool(p.returncode)==bool(failed)
    return dict(command=' '.join(args),exit=p.returncode,passed=int(summary[1]),failures=sorted(failed)),log


def compare(folder,work,stage,cargo,cases,stock):
    names=install(folder,stage)
    args=cargo+cases+['--test-threads=2']
    witness=work/'witness.txt'
    witness.unlink(missing_ok=True)
    adapted,log=run_cases(folder,work,'adapter',args,REPLAY_WITNESS=str(witness))
    print('adapter',adapted,flush=True)
    assert (stock['passed'],stock['failures'])==(adapted['passed'],adapted['failures']), log[-3000:]
    binary=re.search(r'Running unittests .*? \((.+)\)',log)[1]
    import evidence,check
    r=controls(folder,work,names,binary,adapted)
    r['witness']=evidence.witness(check,log)
    return r


def controls(folder,work,names,binary,adapted):
    cargo=[binary]
    denied={}
    contract='lo_replay_boundary_contract'
    test,log=run_cases(folder,work,'adapter',cargo+[contract])
    assert test['passed']==1 and test['exit']==0,log[-2000:]
    model='a_model_only_edit_replays_with_the_changed_worker_cap'
    keys={'resolve':contract,'host':model,'audit':model,'provisional':'changed_hourly_commands_need_readings','first':model,
          'simulate':'replay_admission_bounds_candidate_visits',
          'identity':'changed_hourly_commands_need_readings',
          'conflicts':'an_appended_line_reads_an_identity_again_once','prefix':'a_candidate_cannot_edit_a_measured_line',
          'lookup':'replay_timing_index_bounds_work',
          'parse':'replay_timing_index_bounds_work',
          'paths':'a_linux_assignment_needs_its_own_timing',
          'step':'timing_paths_replay_names_the_relocated_input_on_parse_errors','layout':'replay_holds_early_rows_to_the_target_pool','jobs':model,'project_rows':contract,'views':model,'durations':'replay_holds_early_rows_to_the_target_pool','overrun':contract,'ceiling':model,'report':model,
          'priority':contract,'decode':contract,'targets':contract,'early_target':contract,
          'directory':contract,'members':model,'compilation':model,
          'directories':'replay_holds_early_rows_to_the_target_pool','compact':'replay_timing_index_bounds_work','assign':model,
          'diagnostic':'a_candidate_cannot_edit_a_measured_line',
          'writer_error':'replay_counts_only_real_shared_writers'}
    assert set(names)==set(keys)
    for name in names:
        case=keys[name]
        row,log=run_cases(folder,work,'adapter',cargo+[case],REPLAY_DISABLE=name)
        assert row['exit'] and row['failures'] and 'disabled replay binding '+name in log,log[-1500:]
        row,log=run_cases(folder,work,'adapter',cargo+[case],REPLAY_POISON=name)
        assert row['exit'] and row['failures'] and 'poisoned replay binding '+name in log,(name,log[-1500:])
        denied[name]=case
    return dict(claimed=False,reason='no real dependent at the pin',adapter=adapted,contract=test['passed'],disabled=denied,poisoned=sorted(denied))
