"""Separate infrastructure-only checks from successful native renderer calls."""
import os
import re
import subprocess


def check(work):
    report = {}
    # The trace covers the render-core unit and suite binaries and one
    # dependent binary. Keep should-panic cases in these counts, but do
    # not rely on a panic as an early-return witness.
    traces = (work/'witness.log').read_text()
    for program in traces.split('\nrunning ')[1:]:
        passed = set(re.findall(r'^test ([\w:]+)(?: - should panic)? \.\.\. ok$',program,re.M))
        if 'draw_builder_example' in passed:
            name = 'suite'
        elif 'frame::single_sample_pipelines_keep_only_the_binding_handles' in passed:
            name = 'unit'
        else:
            continue
        routes = {}
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',program,re.M|re.S):
            calls = set(re.findall(r'ENTERED ((?:rc_|gmsh_)\w+)',body))
            if case in passed and calls:
                routes[case] = calls
        missing = passed - routes.keys()
        host = {'every_test_file_is_registered','frame::single_sample_pipelines_keep_only_the_binding_handles',
                'track_text::a_constant_expression_has_one_value_in_both_halves',
                'track_text::every_literal_in_the_track_text_is_typed',
                'track_text::seeded_an_untyped_constant_expression_is_refused'}
        assert missing <= host, sorted(missing-host)
        report[name] = dict(passed=len(passed),called=len(routes),host_only=sorted(missing))
        if name=='suite':
            for case in passed:
                if case.startswith('model_limit::'):
                    assert 'gmsh_limit' in routes[case],case
            assert {'rc_draw_new','rc_draw_words'} <= routes['draw_builder_example']
    assert report.keys() == {'suite','unit'}
    binary = re.search(r'Running tests/suite.rs \((.*)\)',(work/'adapter.log').read_text())[1]
    case = 'model_limit::the_last_model_draws_and_the_next_is_refused_before_mutation'
    p = subprocess.run([binary,'--exact',case,'--test-threads=1','--show-output'],
        cwd=work/'overlay/game/render-core',env=dict(os.environ,RC_CHECK_CALL='gmsh_limit'),
        text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'mesh-positive.log').write_text(p.stdout)
    assert p.returncode and 'BYPASSED gmsh_limit' in p.stdout and 'test result: FAILED' in p.stdout
    report['mesh_positive_witness'] = case
    return report


def direct(work, positive):
    from pathlib import Path
    probe = Path(__file__).with_name('direct.rs')
    exe = work/'direct'
    cwd = work/'overlay/game'
    subprocess.run(['rustc','--edition=2021','-O',probe,'-Lnative='+str(work),'-lstatic=joined',
                    '-o',exe],cwd=cwd,env=dict(os.environ,OUT_DIR=str(work)),check=True)

    def exercise(mode):
        result = subprocess.run([exe],cwd=cwd,env=dict(os.environ,RC_CHECK_CALL=mode),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('direct-'+mode+'.log')).write_text(result.stdout)
        return result

    trace = exercise('trace')
    assert trace.returncode==0,trace.stdout
    names = sorted(set(re.findall(r'ENTERED (rc_\w+)',trace.stdout)))
    assert names
    for name in names:
        fault = exercise(name)
        assert fault.returncode and 'BYPASSED '+name in fault.stdout, name
    # Require a rejection for every runtime entry the overlay references.
    used = set()
    for crate in ['render-core','mesh','data']:
        for path in (cwd/Path(crate)/'src').rglob('*.rs'):
            used.update(re.findall(r'::((?:rc_|gmsh_)\w+)\(',path.read_text()))
    missing = used - set(names) - set(positive)
    assert not missing, sorted(missing)
    return dict(command='rustc --edition=2021 -O oracle/adapter/direct.rs -Lnative=$work -lstatic=joined',
                refused=names,referenced=len(used))
