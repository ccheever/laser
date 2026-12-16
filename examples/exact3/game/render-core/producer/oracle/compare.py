"""Compare entire stock and overlay runs, including infrastructure failures."""
from collections import Counter
import os
from pathlib import Path
import re
import subprocess

MISSING = 'run the registration check with the workspace\'s Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }'
REGISTRATION = 'every_test_file_is_registered'

def check_status(status, log):
    failed = re.findall(r'^test (.+) \.\.\. FAILED$',log,re.M)
    if status==0:
        assert not failed
        return []
    if failed==[REGISTRATION] and MISSING in log and '1 failed;' in log:
        return failed
    raise RuntimeError(log[-4000:])

def outcomes(text):
    # Overlay methods can shift doctest source lines.
    return Counter((re.sub(r'\(line \d+\)', '(line)', name), status)
                   for name,status in re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)\b',text,re.M))

def trace(work, tree, log, post, failures, bypass):
    # Trace all original programs used by the lead, plus the post witness.
    trials = {}
    traces = []
    for path in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)',log+post):
        exe = Path(path)
        if not exe.name.startswith(('exact_game_render_core-', 'suite-', 'screen_hud-')):
            continue
        package = 'post' if path in post else ('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        cwd = tree/'game'/package
        args = ['--exact','cinematic_post::depth_steps_and_bloom_coexist_with_time_and_validate_in_naga'] if package=='post' else []
        result = probe(exe,cwd,'trace',args)
        unmatched = check_status(result.returncode,result.stdout)
        assert unmatched==(failures if package=='render-core' and exe.name.startswith('suite-') else [])
        traces.append(result.stdout)
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',result.stdout,re.M))
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|\Z)',result.stdout,re.M|re.S):
            if case not in passed: continue
            for name in set(re.findall(r'ENTERED ((?:rc_|gmsh_)\w+)',body)):
                trials.setdefault(name,[]).append(('ADAPTER:' in body,case,exe,cwd))
    (work/'witness.log').write_text('\n'.join(traces))
    witnesses = {}
    for name,entries in sorted(trials.items()):
        for _,case,exe,cwd in sorted(entries):
            p=probe(exe,cwd,name,['--exact',case])
            if p.returncode and 'BYPASSED '+name in p.stdout and 'test result: FAILED' in p.stdout:
                witnesses[name]=case
                (work/('skip-'+name+'.log')).write_text(p.stdout)
                break
    required = {line.split()[0] for line in Path(bypass.__file__).with_name('required.tsv').read_text().splitlines()}
    assert not (required | set(trials))-witnesses.keys(), sorted((required | set(trials))-witnesses.keys())
    for name in bypass.replacements:
        if name.startswith(('rc_payload_', 'rc_slot_')):
            case='records::payload_run_tests::payload_runs_use_the_lowest_contiguous_space_and_free_whole'
        elif name=='rc_device_retarget':
            case='passes::the_first_pipeline_fixes_the_default_format'
        elif name.startswith('rc_deadline_') or name=='rc_hook_install':
            case='producer_time::ticks_and_deadlines_reach_the_producer_and_report'
        else:
            case='displayed_tick::displayed_tick_reaches_the_uniform_once_and_survives_rebuild'
        _,_,exe,cwd=next(t for t in trials[name] if t[1]==case)
        p=probe(exe,cwd,'replace_'+name,['--exact',case])
        (work/('replace-'+name+'.log')).write_text(p.stdout)
        assert p.returncode and 'REPLACED '+name in p.stdout and 'test result: FAILED' in p.stdout,name
    # The direct probe covers every producer substitution. Require a
    # second rejection in an original test wherever the workload calls it.
    import producer_audit
    pairs=Path(__file__).with_name('suite-replacements.tsv').read_text().splitlines()
    cases=dict(line.split('\t') for line in pairs)
    assert len(cases)==len(pairs)
    assert set(cases)==set(producer_audit.FAULTS)-{'rc_adding_capabilities'}
    for name,case in cases.items():
        _,_,exe,cwd=next(t for t in trials[name] if t[1]==case)
        p=probe(exe,cwd,'replace_'+name,['--exact',case])
        (work/('suite-replace-'+name+'.log')).write_text(p.stdout)
        assert p.returncode and 'REPLACED '+name in p.stdout and 'test result: FAILED' in p.stdout,name
    print('Producer suite substitutions refused',len(cases),flush=True)
    print('Refused',len(witnesses),'early returns and',len(bypass.replacements),'wrong results',flush=True)
    return witnesses

def probe(exe,cwd,tag,args):
    return subprocess.run([exe,*args,'--test-threads=1','--show-output'],cwd=cwd,
        env=dict(os.environ,RC_CHECK_CALL=tag),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
