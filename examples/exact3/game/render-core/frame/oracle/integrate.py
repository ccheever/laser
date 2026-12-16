"""Use the lead's production join and overlay without publishing other groups."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path.cwd().parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay

target = Path(os.environ['CARGO_TARGET_DIR']).absolute()
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
work = join.work = Path(tempfile.mkdtemp(prefix='frame-join.', dir=target))
print('Integration logs in', work, flush=True)
os.environ.update(TMPDIR=str(work), CARGO_PROFILE_TEST_DEBUG='0')
commands = []


def run(*cmd, cwd=work, label=None, suite=False, env=None):
    cmd = list(map(str, cmd))
    p = subprocess.run(cmd, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT)
    (work/(label or f'log{len(commands)}')).write_text(p.stdout)
    short = ' '.join(cmd)
    for path, key in [(work,'work'), (target,'CARGO_TARGET_DIR'), (rust,'RUST_TREE'),
                      (root,'root'), (laser,'LASER')]:
        short = short.replace(str(path), '$'+key)
    commands.append(dict(command=short, exit=p.returncode, log=label))
    if p.returncode and not (suite and 'test result: FAILED' in p.stdout):
        raise SystemExit(short+'\n'+p.stdout[-4000:])
    return p.stdout


def programs(log):
    results = {}
    owner = None
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            owner = next(p for p in ['exact_game_render_core','exact_game_2d'] if p in line)
        counts = re.match(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if counts:
            rows = results.setdefault(owner,dict(programs=0,passed=0,failed=0,ignored=0))
            rows['programs'] += 1
            for key, n in zip(('passed','failed','ignored'), counts.groups()):
                rows[key] += int(n)
    assert len(results)==2 and all(r['passed'] for r in results.values())
    assert 'Doc-tests exact_game_render_core' in log and 'Doc-tests exact_game_2d' in log
    return results


def failures(log):
    return sorted(re.findall(r'^test (.+?) \.\.\. FAILED$',log,re.M))


def diagnostics(log):
    messages = dict(re.findall(r"^thread '(.+?)' [^\n]*panicked at [^\n]*\n([^\n]+)",log,re.M))
    return {case:messages[case] for case in failures(log)}


def cases(log, program):
    part = log.split('Running tests/'+program+'.rs (',1)[1].split('test result:',1)[0]
    return re.findall(r'^test (.+?)(?: - should panic)? \.\.\. ok$',part,re.M)


def check():
    # Validate our assignment against the actual source tree. Root inventory
    # and two siblings currently disagree on counting the terminal newline.
    groups = []
    for row in csv.DictReader((root/'GROUPS.tsv').open(),delimiter='\t'):
        if row['needs']!='-':
            assert set(row['needs'].split(','))<=set(groups)
        groups.append(row['group'])
        if row['group']=='frame':
            expected=set(row['paths'].split(','))
    ledger=list(csv.DictReader(Path('coverage.csv').open()))
    assert len(ledger)==len(expected)==18 and {r['rust_path'] for r in ledger}==expected
    for row in ledger:
        assert int(row['rust_lines'])==len((rust/row['rust_path']).read_bytes().splitlines())
    graph = join.join(groups)
    base = os.environ.copy()
    exports = {name for unit in join.sources(Path.cwd())
               for name in re.findall(r'@export_abi\npub fn (\w+)',unit.read_text())}
    from faults import inject
    inject(exports,work/'joined-abi/joined.rs')
    tree, digest = overlay.prepare(run,work,rust,target,laser,trace=True)
    os.environ['CARGO_TARGET_DIR'] = str(target/'frame-integrated')
    cmd = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
           '-p','exact-game-2d','--','--test-threads=2','--show-output']
    log = run(*cmd, cwd=tree/'game', label='adapter.log', suite=True)
    counts = programs(log)
    assert sum(v['failed'] for v in counts.values()) == len(failures(log))
    assert len(set(failures(log))) == len(failures(log))
    print('Combined suite',counts,flush=True)
    summary = dict(commands=commands,source_sha256=graph['sha256'],archive_sha256=digest,
                   packages=counts,failures=failures(log),
                   lean={t:{k:v for k,v in graph[t].items() if k!='residuals_by_function'}
                         for t in ['native64','wasm32']})
    contracts, = work.glob('contract.*')
    summary['contracts'] = dict(
        controls=json.loads((contracts/"controls.json").read_text()),
        archive_sha256=hashlib.sha256((contracts/'libborrowed.a').read_bytes()).hexdigest(),
        source_sha256=hashlib.sha256((contracts/'borrowed.lsrk').read_bytes()).hexdigest(),
        build=(contracts/'laser.log').read_text().splitlines()[0],
        command='$LASER build borrowed.lsrk --release --lean --emit-abi abi --static-lib libborrowed.a')
    if failures(log) or 'NOT RUN:' in log:
        base['CARGO_TARGET_DIR'] = str(target/'frame-adapter')
        base['RUSTFLAGS'] = os.environ['RUSTFLAGS']
        stock = run(*cmd, cwd=rust/'game', label='stock.log', suite=True, env=base)
        summary.update(stock=programs(stock), stock_failures=failures(stock))
        skipped_names = lambda text: sorted(re.findall(r'^NOT RUN: (.+?): this machine',text,re.M))
        assert skipped_names(stock)==skipped_names(log)
        assert diagnostics(stock)==diagnostics(log), (diagnostics(stock),diagnostics(log))
        summary['matching_panic_messages']=len(diagnostics(log))
        assert summary['stock']==counts and failures(stock)==failures(log), summary
    dependent = run('cargo','test','--offline','--locked','-p','exact-game-scenario',
                    '--','--show-output','--test-threads=2', cwd=tree/'game',
                    env=dict(os.environ,RC_CHECK_CALL='trace'),label='scenario.log')
    assert 'ENTERED rc_report_next' in dependent and 'NOT RUN:' not in dependent
    summary['scenario'] = sum(int(n) for n in re.findall(r'test result: ok. (\d+) passed',dependent))
    assert summary['scenario']>0
    suite = cases(log,'suite')
    tested = {key:[c for c in suite if c.startswith(key+'::')]
              for key in ('arena','defects','hostless','mesh','round2_mesh')}
    tested['suite'] = [c for c in suite if '::' not in c]
    for key in ('steady_alloc','steady_alloc_all'):
        tested[key]=cases(log,key)
    skipped = [case for case,body in re.findall(
        r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|\Z)',log,re.M|re.S)
        if 'NOT RUN:' in body and case.startswith(('mesh::','round2_mesh::'))]
    summary.update(cases=tested,skipped_readbacks=skipped)
    assert [len(tested[key]) for key in ('arena','defects','hostless','steady_alloc','steady_alloc_all')]==[3,21,13,16,2]
    assert {'draw_builder_example','scheduled_pass_builder_example','every_test_file_is_registered'}<=set(tested['suite'])
    exe = re.search(r'Running tests/suite.rs \((.+)\)',log)[1]
    trace = run(exe,'--test-threads=1','--show-output','hostless::','arena::','defects::',
                'passes::','producer_time::','draw_builder_example','mips::','lazy_pipelines::',
                'scopes3::','schedule2::an_empty_colour_reopen','frame_buffers::reports_and_',
                'frame_buffers::synthetic','frame_buffers::scheduled_ranges','schedule2::retiring_a',
                cwd=tree/'game/render-core',
                env=dict(os.environ,RC_CHECK_CALL='trace'),label='trace.log',suite=True)
    positive = set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
    entered = {}
    partial=set()
    for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|\Z)',trace,re.M|re.S):
        if case not in positive: continue
        if 'NOT RUN:' in body: partial.add(case)
        for name in re.findall('ENTERED (rc_\\w+)',body):
            entered.setdefault(name,[]).append(case)
    consumers=set(summary['contracts']['controls']['entries'])
    summary['contracts']['trace']={name:entered[name][0] for name in sorted(consumers) if name in entered}
    def witnesses(prefix, marker):
        seen={}
        for name in sorted(exports|consumers):
            cases_for_call=list(dict.fromkeys(entered.get(name,[])))
            if name in ('rc_frame_geometry','rc_plan_emits'):
                cases_for_call.sort(key=lambda c:not c.startswith('scopes3::a_view_settled'))
            preferred={'rc_frame_plan_draws':'schedule2::an_empty_colour_reopen',
                       'rc_frame_blend':'frame_buffers::scheduled_ranges',
                       'rc_retire_action':'schedule2::retiring_a',
                       'rc_renderer_report':'frame_buffers::reports_and_',
                       'rc_placed_new':'hostless::a_camera_is_drawn'}
            if name in preferred:
                cases_for_call.sort(key=lambda c:not c.startswith(preferred[name]))
            # Prefer cases that ran to completion. Record pre-device
            # witnesses separately, with no credit for a skipped readback.
            cases_for_call.sort(key=lambda c:c in partial)
            for case in cases_for_call:
                fault = run(exe,'--exact',case,cwd=tree/'game/render-core',
                            env=dict(os.environ,RC_CHECK_CALL=prefix+name),
                            label=('change-' if prefix else 'skip-')+name+'.log',suite=True)
                if marker+name in fault and 'test result: FAILED' in fault:
                    seen[name]=case
                    break
        return seen
    bypassed=witnesses('', 'BYPASSED ')
    assert (exports|consumers)==bypassed.keys(), sorted((exports|consumers)-bypassed.keys())
    summary['refused_bypasses']=bypassed
    summary['unwitnessed_bypasses']=sorted((exports|consumers)-bypassed.keys())
    replacements=witnesses('replace_', 'REPLACED ')
    summary['pre_device_only']={
        key:[n for n,case in calls.items() if case in partial]
        for key,calls in [('bypass',bypassed),('replace',replacements)]}
    summary['refused_replacements']=replacements
    summary['unwitnessed_replacements']=sorted((exports|consumers)-replacements.keys())
    print(len(replacements),'successful replies changed and refused, gaps',summary['unwitnessed_replacements'],flush=True)
    assert not summary['unwitnessed_replacements'], summary['unwitnessed_replacements']
    summary['not_run_messages'] = dict(stock=stock.count('NOT RUN:'),adapter=log.count('NOT RUN:')) if 'stock' in summary else {}
    summary['failure_output'] = [line for line in log.splitlines() if line.startswith('test result: FAILED')]
    print(len(bypassed),'K bypasses refused',flush=True)
    measure = run('cargo','test','--offline','--locked','--release','-p','exact-game-render-core',
                  '--test','measure','--','--ignored','--show-output','--test-threads=1',
                  cwd=tree/'game',label='measure.log')
    tested['measure'] = cases(measure,'measure')
    assert len(tested['measure'])==2 and 'cell=all,' in measure and 'cell=y/y' in measure
    summary['readback_credit'] = not skipped and 'ADAPTER:' in log
    summary['full_suite_passed'] = not failures(log) and 'NOT RUN:' not in log
    summary['measurements'] = [s for s in measure.splitlines() if s.startswith(('verdict ','cell='))]
    path = Path('evidence.json')
    report = json.loads(path.read_text())
    report['rungs']['3'] = summary
    path.write_text(json.dumps(report,indent=2)+'\n')
    print('Release measurements',len(tested['measure']),'skipped mesh readbacks',len(skipped))


if __name__ == '__main__':
    check()
